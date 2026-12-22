// AI Juggler's Apple helper (ADR-0033 §4.1, ADR-0034 §2, AJ-E3802): the system's on-device model, out of AI Juggler's process.
// Built outside cargo by scripts/build_apple_ai_helper.sh (swiftc, the system compiler only). The app never needs it to start:
// without it, the engine says "helper missing" and every AI job keeps its plain path.
//
// Rules this file keeps (a source test in features/ai/engines/apple checks them):
// - imports Foundation, FoundationModels, NaturalLanguage and Network only; no network traffic, no files, no other process.
//   NaturalLanguage is for `embed` and `language` alone: the sentence and word embeddings that ship with macOS, and its
//   built-in language recognizer. One that isn't on this Mac is unavailable: the helper never asks for an asset (no
//   requestAssets, no contextual embedding, nothing fetched);
//   Network is for NWPathMonitor alone: reading whether the link is expensive or constrained opens no
//   connection, so the App Sandbox with no network entitlement is enough (checked by hand, AJ-E3813);
// - SystemLanguageModel.default only (the on-device model), never the cloud model;
// - guided output through DynamicGenerationSchema (the Command Line Tools ship no @Generable macro plugin);
// - temperature 0, greedy; one retry with the permissive guardrails on a refusal (ADR-0033 §4.1); a job's retry after a
//   failed check may send "sampling" {temperature_milli, seed}: a seeded sample, top-k 40 (D-149, harness v6's values);
// - utility quality of service; exits when stdin closes, and after 60 s with nothing to do.
//
// Protocol 5 (0.5.7: `language`; 4 added `embed`; protocol 3's requests and answers unchanged; 3 added native tools,
// ADR-0040 §4.2): one JSON
// object per line each way.
//   out first: {"hello":true,"protocol":3,"available":<state>,"context_size":<int>}
//     state: available | device_not_eligible | apple_intelligence_not_enabled | model_not_ready | not_this_os | unknown
//   in:  {"id":<int>,"op":"respond","instructions":<text>,"prompt":<text>,"max_tokens":<int>,"schema":<shape>?,
//         "tools":[{"name":<text>,"description":<text>,"schema":<object shape>}]?}
//   out: {"id":<int>,"text":<text>,"finish":"stop"|"length"|"calls","calls":[{"name","arguments":<object>}]?,
//         "error":null|"refused"|"too_long"|"unavailable"|"busy"|"failed"}
//     With "tools" (protocol 3) the framework's own tool selection and argument decoding choose the calls, and the step
//     ends at them: each offered tool's `call` records its call and throws a step-end marker, so the session's own loop
//     is cut there ("finish":"calls", every call recorded before the marker surfaced). The helper never runs a tool: the
//     app runs them and asks the next step as a new request. A model that answers in text instead ends "stop".
//     "stop" only when the answer is known whole: counted under the limit, or guided output that decoded. Where tokens
//     can't be counted (FoundationModels 1.x, macOS 26), a plain request runs as guided output with one field, `text`.
//   in:  {"id":<int>,"op":"network"}   (any macOS: the network path, for the model download's pause, AJ-E3813)
//   out: {"id":<int>,"satisfied":<bool>,"expensive":<bool>,"constrained":<bool>,"error":null|"unknown"}
//   in:  {"id":<int>,"op":"embed","language":<BCP 47, "en">,"texts":[<text>]}   (any macOS: smart context's ranking, 0.5.7)
//   out: {"id":<int>,"vectors":[{"sentence":<base64>?,"words":<base64>?}],"error":null|"unavailable"}
//     each vector as base64 of its little-endian 32-bit floats (an answer line stays under 64 KB: ask a few texts at a time);
//     sentence: NLEmbedding.sentenceEmbedding; words: the mean of NLEmbedding.wordEmbedding over the text's nouns, verbs,
//     adjectives and adverbs (NLTagger's lexical class). "unavailable": no sentence embedding for the language on this Mac.
//     Nothing is kept: each text's vectors go back in the answer and nowhere else.
//   in:  {"id":<int>,"op":"language","texts":[<text>]}   (any macOS: the reply's and the question's language, 0.5.7)
//   out: {"id":<int>,"languages":[{"dominant":<BCP 47>?,"hypotheses":{<BCP 47>:<probability>}}],"error":null|"failed"}
//     NLLanguageRecognizer, built into macOS (no asset): the dominant language and the three likeliest. Nothing is kept.
//   in:  {"op":"quit"}
// shape: {"type":"object","name","description"?,"properties":[{"name","description"?,"schema":<shape>}]}, or "string",
//   "bool", {"type":"integer","min","max"}, {"type":"enum","name","values"}, {"type":"array","items","min"?,"max"?}.
import Foundation
import FoundationModels
import NaturalLanguage
import Network

let protocolVersion = 5
let idleSeconds = 60.0

func emit(_ object: [String: Any]) {
    guard let data = try? JSONSerialization.data(withJSONObject: object),
          let line = String(data: data, encoding: .utf8) else { return }
    print(line)
    fflush(stdout)
}

/// Exits after `idleSeconds` with no request; each request moves it on.
final class IdleExit: @unchecked Sendable {
    private let queue = DispatchQueue(label: "idle")
    private var item: DispatchWorkItem?
    func arm() {
        queue.sync {
            item?.cancel()
            let next = DispatchWorkItem { exit(0) }
            item = next
            queue.asyncAfter(deadline: .now() + idleSeconds, execute: next)
        }
    }
    func hold() { queue.sync { item?.cancel(); item = nil } }
}

@available(macOS 26.0, *)
func state(_ availability: SystemLanguageModel.Availability) -> String {
    switch availability {
    case .available: return "available"
    case .unavailable(.deviceNotEligible): return "device_not_eligible"
    case .unavailable(.appleIntelligenceNotEnabled): return "apple_intelligence_not_enabled"
    case .unavailable(.modelNotReady): return "model_not_ready"
    default: return "unknown"
    }
}

/// A shape as the protocol allows it: an object (`{"type":"integer",…}`) or a bare word (`"string"`, `"bool"`). A bare
/// "bool" read as an object fell back to a string field, so the model wrote "False" (AJ-E3829).
func shapeOf(_ any: Any?) -> [String: Any] {
    if let object = any as? [String: Any] { return object }
    if let word = any as? String { return ["type": word] }
    return ["type": "string"]
}

@available(macOS 26.0, *)
func shape(_ json: [String: Any], _ name: String) -> DynamicGenerationSchema {
    switch json["type"] as? String ?? "string" {
    case "enum":
        return DynamicGenerationSchema(name: json["name"] as? String ?? name, description: json["description"] as? String,
                                       anyOf: (json["values"] as? [String]) ?? [])
    case "bool":
        return DynamicGenerationSchema(type: Bool.self)
    case "integer":
        let low = json["min"] as? Int ?? 0, high = json["max"] as? Int ?? 1000
        return DynamicGenerationSchema(type: Int.self, guides: [.range(low...max(low, high))])
    case "array":
        // The framework refuses a list with `minimumElements: 0`, and one with at most 1 element and no minimum
        // (every "zero or one call" list of the agent's step shape failed on the real model, AJ-E3836): a minimum
        // of 0 is no minimum, and "at most 1" with none is sent as at most 2 (the app reads only the first; a
        // second call of the same tool in one step is dropped there).
        let items = shapeOf(json["items"])
        let least = (json["min"] as? Int).flatMap { $0 > 0 ? $0 : nil }
        let most = (json["max"] as? Int).map { least == nil && $0 < 2 ? 2 : $0 }
        return DynamicGenerationSchema(arrayOf: shape(items, name + "Item"), minimumElements: least,
                                       maximumElements: most)
    case "object":
        let properties = (json["properties"] as? [[String: Any]] ?? []).map { property -> DynamicGenerationSchema.Property in
            let field = property["name"] as? String ?? "field"
            return DynamicGenerationSchema.Property(name: field, description: property["description"] as? String,
                                                    schema: shape(shapeOf(property["schema"]),
                                                                  name + "_" + field))
        }
        return DynamicGenerationSchema(name: json["name"] as? String ?? name, description: json["description"] as? String,
                                       properties: properties)
    default:
        return DynamicGenerationSchema(type: String.self)
    }
}

/// Guided output's `jsonString` writes some typed fields as strings (a Bool as "False", an Int as "3"): each field is
/// given back the type its shape asked for, so the app reads `false`, not "False" (the 0.5.1 Nightly's Bot read every
/// guided reply as unreadable, AJ-E3829). Anything that isn't that type stays as written.
func typed(_ value: Any, _ json: [String: Any]) -> Any {
    switch json["type"] as? String ?? "string" {
    case "bool":
        if let text = value as? String {
            switch text.lowercased() {
            case "true": return true
            case "false": return false
            default: return value
            }
        }
        return value
    case "integer":
        if let text = value as? String, let number = Int(text.trimmingCharacters(in: .whitespaces)) { return number }
        return value
    case "array":
        let items = shapeOf(json["items"])
        return (value as? [Any])?.map { typed($0, items) } ?? value
    case "object":
        guard var object = value as? [String: Any] else { return value }
        for property in json["properties"] as? [[String: Any]] ?? [] {
            if let field = property["name"] as? String, let inner = object[field] {
                object[field] = typed(inner, shapeOf(property["schema"]))
            }
        }
        return object
    default:
        return value
    }
}

/// `text` (guided output's JSON) with every field in the type its shape asked for.
func typedJSON(_ text: String, _ root: [String: Any]) -> String {
    guard let data = text.data(using: .utf8), let parsed = try? JSONSerialization.jsonObject(with: data),
          let out = try? JSONSerialization.data(withJSONObject: typed(parsed, root), options: [.sortedKeys]),
          let string = String(data: out, encoding: .utf8) else { return text }
    return string
}

/// The calls one step made (the framework may call several tools concurrently).
final class CallBox: @unchecked Sendable {
    private let lock = NSLock()
    private var calls: [[String: Any]] = []
    func add(_ call: [String: Any]) { lock.lock(); calls.append(call); lock.unlock() }
    func all() -> [[String: Any]] { lock.lock(); defer { lock.unlock() }; return calls }
}

/// Thrown by every offered tool once its call is recorded: the step ends at the call (ADR-0040 §4.2).
struct StepEnd: Error {}

/// One offered tool: its arguments decoded by the framework against the app's shape, recorded, never run here.
@available(macOS 26.0, *)
struct OfferedTool: Tool {
    typealias Arguments = GeneratedContent
    typealias Output = String
    let name: String
    let description: String
    let parameters: GenerationSchema
    /// The arguments' shape as JSON text, to give each field back its type.
    let root: String
    let box: CallBox
    func call(arguments: GeneratedContent) async throws -> String {
        let shape = (try? JSONSerialization.jsonObject(with: Data(root.utf8))) as? [String: Any] ?? [:]
        let text = typedJSON(arguments.jsonString, shape)
        let decoded = (try? JSONSerialization.jsonObject(with: Data(text.utf8))) as? [String: Any] ?? [:]
        box.add(["name": name, "arguments": decoded])
        throw StepEnd()
    }
}

/// The request's offered tools, each over `box`; none when it offers none.
@available(macOS 26.0, *)
func offeredTools(_ request: [String: Any], _ box: CallBox) throws -> [OfferedTool] {
    try (request["tools"] as? [[String: Any]] ?? []).map { offered in
        let name = offered["name"] as? String ?? "tool"
        let root = shapeOf(offered["schema"])
        let text = (try? JSONSerialization.data(withJSONObject: root)).flatMap { String(data: $0, encoding: .utf8) } ?? "{}"
        return OfferedTool(name: name, description: offered["description"] as? String ?? "",
                           parameters: try GenerationSchema(root: shape(root, name), dependencies: []),
                           root: text, box: box)
    }
}

@available(macOS 26.0, *)
func generate(_ request: [String: Any], permissive: Bool, resample: Bool = false) async throws -> (String, String, [[String: Any]]) {
    let model = permissive ? SystemLanguageModel(guardrails: .permissiveContentTransformations) : SystemLanguageModel.default
    let box = CallBox()
    let tools = try offeredTools(request, box)
    let session = LanguageModelSession(model: model, tools: tools, instructions: request["instructions"] as? String ?? "")
    let limit = max(1, request["max_tokens"] as? Int ?? 60)
    // Built against both SDKs: FoundationModels 2.x (macOS 27's SDK) calls it `samplingMode:`, 1.x (macOS 26's, which
    // CI's runners build with) `sampling:`. The same greedy sampling either way, and either build runs on macOS 26.
    // D-149: a job's retry samples, seeded, so a rejected draft isn't written again word for word.
    // 0.5.6: a greedy step whose output can't be completed into JSON is asked once more sampled (seeded), so the
    // same dead end isn't decoded again.
    let sampled = request["sampling"] as? [String: Any] ?? (resample ? ["temperature_milli": 700, "seed": 7] as [String: Any] : nil)
    let heat = Double(min(max(sampled?["temperature_milli"] as? Int ?? 0, 0), 2000)) / 1000
    let seed = UInt64(max(sampled?["seed"] as? Int ?? 0, 0))
    #if canImport(FoundationModels, _version: 2.0)
    let options = sampled == nil
        ? GenerationOptions(samplingMode: .greedy, temperature: 0, maximumResponseTokens: limit)
        : GenerationOptions(samplingMode: .random(top: 40, seed: seed), temperature: heat, maximumResponseTokens: limit)
    #else
    let options = sampled == nil
        ? GenerationOptions(sampling: .greedy, temperature: 0, maximumResponseTokens: limit)
        : GenerationOptions(sampling: .random(top: 40, seed: seed), temperature: heat, maximumResponseTokens: limit)
    #endif
    let prompt = request["prompt"] as? String ?? ""
    if !tools.isEmpty {
        // Native tools: the step ends at the calls (each tool throws StepEnd once recorded), or in text.
        do {
            let response = try await session.respond(to: prompt, options: options)
            // 0.5.11 (#312, recorded on the gate's rows 9, 3 and 43: replies cut mid-sentence were sent as "stop"):
            // counted where the framework counts (macOS 27), "length" at the token limit, as the plain path says.
            #if canImport(FoundationModels, _version: 2.0)
            if #available(macOS 27.0, *) {
                return (response.content, response.usage.output.totalTokenCount >= limit ? "length" : "stop", [])
            }
            #endif
            return (response.content, "stop", [])
        } catch {
            let calls = box.all()
            if !calls.isEmpty { return ("", "calls", calls) }
            throw error
        }
    }
    if let root = request["schema"] as? [String: Any] {
        let schema = try GenerationSchema(root: shape(root, root["name"] as? String ?? "Answer"), dependencies: [])
        let response = try await session.respond(to: prompt, schema: schema, includeSchemaInPrompt: true, options: options)
        // Guided output that decoded is whole: a cut one fails to decode (decodingFailure, sent as "length").
        return (typedJSON(response.content.jsonString, root), "stop", [])
    }
    #if canImport(FoundationModels, _version: 2.0)
    if #available(macOS 27.0, *) {
        // Counted: "length" at the token limit, "stop" before it.
        let response = try await session.respond(to: prompt, options: options)
        return (response.content, response.usage.output.totalTokenCount >= limit ? "length" : "stop", [])
    }
    #endif
    // No token count here (FoundationModels 1.x, macOS 26): the plain request runs as guided output with one field,
    // whose decoded answer is whole, so "stop" is still known, never assumed.
    let text = DynamicGenerationSchema.Property(name: "text", description: nil, schema: DynamicGenerationSchema(type: String.self))
    let plain = try GenerationSchema(root: DynamicGenerationSchema(name: "Answer", description: nil, properties: [text]),
                                     dependencies: [])
    let response = try await session.respond(to: prompt, schema: plain, includeSchemaInPrompt: true, options: options)
    return (try response.content.value(String.self, forProperty: "text"), "stop", [])
}

/// The protocol's error word for `error`, and whether a permissive retry may help.
@available(macOS 26.0, *)
func word(_ error: Error) -> (String, Bool) {
    if let generation = error as? LanguageModelSession.GenerationError {
        switch generation {
        case .guardrailViolation, .refusal: return ("refused", true)
        case .exceededContextWindowSize: return ("too_long", false)
        case .decodingFailure: return ("length", false)
        case .assetsUnavailable: return ("unavailable", false)
        // 0.5.6: the framework's rate limit (a run of quick steps) is a
        // wait, not a failure: one retry after a pause, then "busy".
        case .rateLimited, .concurrentRequests: return ("busy", true)
        default: return ("failed", false)
        }
    }
    // 0.5.10 (AJ-E3888, memory V4 on the real model: "Has Grok ever hit its limit?" failed every time with
    // "FoundationModels.LanguageModelError: Response may contain sensitive or unsafe content"): macOS 27's
    // framework throws its own error type, so a guardrail hit fell through as "failed" and never got the
    // permissive retry. Its cases map as the older type's do.
    #if canImport(FoundationModels, _version: 2.0)
    if #available(macOS 27.0, *), let model = error as? LanguageModelError {
        switch model {
        case .guardrailViolation, .refusal: return ("refused", true)
        case .contextSizeExceeded: return ("too_long", false)
        case .rateLimited: return ("busy", true)
        case .timeout: return ("busy", false)
        default: return ("failed", false)
        }
    }
    #endif
    return ("failed", false)
}

@available(macOS 26.0, *)
func answer(_ request: [String: Any]) async -> [String: Any] {
    var reply: [String: Any] = ["id": request["id"] ?? NSNull(), "text": "", "finish": "stop", "error": NSNull()]
    var attempts: [(Bool, Bool)] = [(false, false), (true, false)]
    var resampled = false
    while !attempts.isEmpty {
        let (permissive, resample) = attempts.removeFirst()
        do {
            let (text, ended, calls) = try await generate(request, permissive: permissive, resample: resample)
            reply["text"] = text
            reply["finish"] = ended
            if !calls.isEmpty { reply["calls"] = calls }
            reply["error"] = NSNull()
            return reply
        } catch {
            let (what, retry) = word(error)
            if what == "length" {
                reply["finish"] = "length"
                reply["error"] = NSNull()
                return reply
            }
            reply["error"] = what
            // 0.5.6: the framework's own words for an unmapped error, for the app's log only (never shown).
            if what == "failed" { reply["detail"] = String((String(reflecting: type(of: error)) + ": " + String(describing: error)).prefix(300)) }
            // 0.5.6: a greedy step that failed (its output couldn't be completed into JSON) is asked once more,
            // sampled; then it fails as before.
            if what == "failed" && !resampled && request["sampling"] == nil {
                resampled = true
                attempts.insert((permissive, true), at: 0)
                continue
            }
            if !retry { return reply }
            if what == "busy" { try? await Task.sleep(nanoseconds: 2_000_000_000) }
        }
    }
    return reply
}

/// The network path as the system sees it now: one reading, then the monitor stops.
final class PathBox: @unchecked Sendable {
    private let lock = NSLock()
    private var path: NWPath?
    func set(_ next: NWPath) { lock.lock(); if path == nil { path = next }; lock.unlock() }
    func get() -> NWPath? { lock.lock(); defer { lock.unlock() }; return path }
}

func network(_ request: [String: Any]) -> [String: Any] {
    var reply: [String: Any] = ["id": request["id"] ?? NSNull(), "satisfied": false, "expensive": false,
                                "constrained": false, "error": "unknown"]
    let monitor = NWPathMonitor()
    let box = PathBox()
    let seen = DispatchSemaphore(value: 0)
    monitor.pathUpdateHandler = { path in
        box.set(path)
        seen.signal()
    }
    monitor.start(queue: DispatchQueue(label: "path"))
    let answered = seen.wait(timeout: .now() + 2) == .success
    monitor.cancel()
    if answered, let path = box.get() {
        reply["satisfied"] = path.status == .satisfied
        reply["expensive"] = path.isExpensive
        reply["constrained"] = path.isConstrained
        reply["error"] = NSNull()
    }
    return reply
}

/// A vector as base64 of its little-endian 32-bit floats.
func packed(_ vector: [Double]) -> String {
    var bytes: [UInt8] = []
    bytes.reserveCapacity(vector.count * 4)
    for x in vector {
        let bits = Float(x).bitPattern
        for shift in stride(from: 0, to: 32, by: 8) { bytes.append(UInt8(truncatingIfNeeded: bits >> UInt32(shift))) }
    }
    return Data(bytes).base64EncodedString()
}

/// The mean word vector of `text`'s nouns, verbs, adjectives and adverbs; nil when none has one.
func contentWords(_ text: String, _ words: NLEmbedding, _ language: NLLanguage) -> [Double]? {
    let tagger = NLTagger(tagSchemes: [.lexicalClass])
    tagger.string = text
    tagger.setLanguage(language, range: text.startIndex..<text.endIndex)
    var sum = [Double](repeating: 0, count: words.dimension)
    var count = 0
    let kept: Set<NLTag> = [.noun, .verb, .adjective, .adverb]
    tagger.enumerateTags(in: text.startIndex..<text.endIndex, unit: .word, scheme: .lexicalClass,
                         options: [.omitPunctuation, .omitWhitespace]) { tag, range in
        if let tag = tag, kept.contains(tag), let vector = words.vector(for: text[range].lowercased()) {
            for i in 0..<min(vector.count, sum.count) { sum[i] += vector[i] }
            count += 1
        }
        return true
    }
    return count == 0 ? nil : sum.map { $0 / Double(count) }
}

/// 0.5.7: the texts' embeddings, from the ones macOS ships; never an asset request.
func embed(_ request: [String: Any]) -> [String: Any] {
    let id = request["id"] ?? NSNull()
    let language = NLLanguage(rawValue: (request["language"] as? String) ?? "en")
    guard let texts = request["texts"] as? [String],
          let sentence = NLEmbedding.sentenceEmbedding(for: language) else {
        return ["id": id, "vectors": [], "error": "unavailable"]
    }
    let words = NLEmbedding.wordEmbedding(for: language)
    let vectors: [[String: Any]] = texts.map { text in
        var item: [String: Any] = [:]
        if let vector = sentence.vector(for: text) { item["sentence"] = packed(vector) }
        if let words = words, let vector = contentWords(text, words, language) { item["words"] = packed(vector) }
        return item
    }
    return ["id": id, "vectors": vectors, "error": NSNull()]
}

/// 0.5.7: each text's language, by the recognizer built into macOS; never an asset request.
func languages(_ request: [String: Any]) -> [String: Any] {
    let id = request["id"] ?? NSNull()
    guard let texts = request["texts"] as? [String] else {
        return ["id": id, "languages": [], "error": "failed"]
    }
    let found: [[String: Any]] = texts.map { text in
        let recognizer = NLLanguageRecognizer()
        recognizer.processString(text)
        var item: [String: Any] = [:]
        if let dominant = recognizer.dominantLanguage { item["dominant"] = dominant.rawValue }
        var hypotheses: [String: Double] = [:]
        for (language, probability) in recognizer.languageHypotheses(withMaximum: 3) {
            hypotheses[language.rawValue] = probability
        }
        item["hypotheses"] = hypotheses
        return item
    }
    return ["id": id, "languages": found, "error": NSNull()]
}

func serve() async {
    var available = "not_this_os"
    var contextSize = 0
    if #available(macOS 26.0, *) {
        let model = SystemLanguageModel.default
        available = state(model.availability)
        contextSize = model.contextSize
    }
    emit(["hello": true, "protocol": protocolVersion, "available": available, "context_size": contextSize])
    let idle = IdleExit()
    idle.arm()
    while let line = readLine() {
        guard let data = line.data(using: .utf8),
              let request = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] else { continue }
        switch request["op"] as? String {
        case "quit":
            return
        case "network":
            idle.hold()
            emit(network(request))
            idle.arm()
        case "embed":
            idle.hold()
            emit(embed(request))
            idle.arm()
        case "language":
            idle.hold()
            emit(languages(request))
            idle.arm()
        case "respond":
            idle.hold()
            if #available(macOS 26.0, *) {
                emit(await answer(request))
            } else {
                emit(["id": request["id"] ?? NSNull(), "text": "", "finish": "stop", "error": "unavailable"])
            }
            idle.arm()
        default:
            emit(["id": request["id"] ?? NSNull(), "text": "", "finish": "stop", "error": "failed"])
        }
    }
}

@main
struct Helper {
    static func main() async {
        pthread_set_qos_class_self_np(QOS_CLASS_UTILITY, 0)
        await serve()
    }
}
