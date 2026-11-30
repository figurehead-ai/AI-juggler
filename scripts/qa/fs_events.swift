// AJ-E805 R3a: the file events AI Juggler hears from a folder, heard the
// way it hears them. AI Juggler's folder watch (`folder_wake`, the `notify`
// crate's FSEvents backend) asks the system for one event per file, with no
// delay, recursively under each Account's folder; this asks for the same
// and writes each event as a line, so a lab's stand-in sessions and real
// sessions can be compared by what reaches AI Juggler, not by guesses.
//
//   swiftc -O -o /tmp/aij-fs-events scripts/qa/fs_events.swift
//   /tmp/aij-fs-events SECONDS OUT.csv FOLDER [FOLDER…]
//
// Each line: epoch seconds, the event's flags (hex), the path. It reads
// only the names the system reports (no file is opened), and stops after
// SECONDS (a bounded lifetime) or on TERM/INT.
import CoreServices
import Foundation

let args = CommandLine.arguments
guard args.count >= 4, let seconds = Double(args[1]) else {
    FileHandle.standardError.write("usage: fs_events SECONDS OUT.csv FOLDER [FOLDER…]\n".data(using: .utf8)!)
    exit(2)
}
let outPath = args[2]
let folders = Array(args[3...])
FileManager.default.createFile(atPath: outPath, contents: nil)
enum Sink { nonisolated(unsafe) static var out: FileHandle? }
guard let handle = FileHandle(forWritingAtPath: outPath) else { exit(1) }
Sink.out = handle

let callback: FSEventStreamCallback = { _, _, count, pathsPointer, flagsPointer, _ in
    let paths = unsafeBitCast(pathsPointer, to: NSArray.self) as? [String] ?? []
    let now = Date().timeIntervalSince1970
    var text = ""
    for index in 0..<count {
        let path = index < paths.count ? paths[index].replacingOccurrences(of: "\n", with: " ") : "?"
        text += String(format: "%.3f,%08x,", now, flagsPointer[index]) + path + "\n"
    }
    Sink.out?.write(text.data(using: .utf8)!)
}

let flags = UInt32(kFSEventStreamCreateFlagFileEvents | kFSEventStreamCreateFlagNoDefer | kFSEventStreamCreateFlagWatchRoot
                    | kFSEventStreamCreateFlagUseCFTypes)
guard let stream = FSEventStreamCreate(nil, callback, nil, folders as CFArray,
                                       FSEventStreamEventId(kFSEventStreamEventIdSinceNow), 0.0, flags) else {
    exit(1)
}
let queue = DispatchQueue(label: "fs-events")
FSEventStreamSetDispatchQueue(stream, queue)
FSEventStreamStart(stream)

func finish() -> Never {
    FSEventStreamStop(stream)
    FSEventStreamInvalidate(stream)
    queue.sync {}
    try? Sink.out?.close()
    exit(0)
}
signal(SIGTERM, SIG_IGN)
signal(SIGINT, SIG_IGN)
let term = DispatchSource.makeSignalSource(signal: SIGTERM, queue: .main)
term.setEventHandler { finish() }
term.resume()
let int = DispatchSource.makeSignalSource(signal: SIGINT, queue: .main)
int.setEventHandler { finish() }
int.resume()
DispatchQueue.main.asyncAfter(deadline: .now() + seconds) { finish() }
dispatchMain()
