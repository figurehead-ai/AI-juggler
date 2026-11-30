/**
 * H48's guard: every setting a feature reads has a control on some screen,
 * or is listed below as deliberately without one, with its reason. Live
 * preview lost its only switch when a D-127 removal took the row from a
 * CLI App's Settings; this fails the day a removal strands a setting.
 *
 * What counts as a setting:
 * - every opt-in the window is sent (a `*_opt_in` field of a generated
 *   type), which must name the command that writes it (`OPT_IN_WRITERS`);
 * - every command that writes a stored choice (a registered Write command
 *   named `…set…`, `…_turn_on` or `…_keep_alive`).
 *
 * Reachable: the command is called from the window's code and that code
 * is used by a screen: either a component calls it, or the `lib/ipc`
 * wrapper that calls it is used outside `lib/ipc` and the preview data.
 */
import { describe, expect, it } from "vitest";

/** Each opt-in the window is sent, and the command that sets it. */
const OPT_IN_WRITERS: Record<string, string> = {
  // A desktop App's Settings, Live preview (H48).
  preview_opt_in: "account_set_preview_opt_in",
  // The account row mirrors Tier 1 for older readers; the tiers' own
  // command writes both (an App's Tidying up, Processes › Automatic cleanup).
  cleanup_opt_in: "cleanup_tiers_set",
  tier1_opt_in: "cleanup_tiers_set",
  tier2_opt_in: "cleanup_tiers_set",
};

/** Setting writers no screen offers, on purpose, each with its reason. */
const HIDDEN: Record<string, string> = {
  account_set_cleanup:
    "The E410 single switch, kept for older callers: cleanup_tiers_set writes the same column with both tiers, from an App's Tidying up and Processes › Automatic cleanup.",
  pools_set_skip_held:
    "Set by the pool's kind (a project's own pool skips sessions another pool names; a made pool doesn't); no screen offers changing it yet.",
  pricing_override_set:
    "The bundled, sourced price table applies (AJ-E609); a screen to override a price hasn't been designed, so none is offered.",
};

/** A Write command that stores a choice. */
const WRITER = /(?:^|_)set(?:_|$)|_turn_on$|_keep_alive$/;
/** One registered Write command in the generated command map. */
const WRITE_COMMAND = /\/\*\* Write \S+ \*\/\n\s+([a-z0-9_]+):/g;
/** A field `*_opt_in` in a generated type. */
const OPT_IN_FIELD = /^([a-z0-9_]+_opt_in)\??:/gm;
/** An exported function or const, to name the wrapper a call sits in. */
const EXPORTED = /export (?:async )?function (\w+)|export const (\w+)\s*=/g;

type Sources = Readonly<Record<string, string>>;

/** The window's own code: no tests, no generated types. */
function ownCode(all: Sources): Sources {
  return Object.fromEntries(Object.entries(all).filter(([path]) => !/\.(test|spec)\.tsx?$/.test(path) && !path.includes("/types/generated/")));
}

/** The wrapper (exported function) a call at `at` sits in, if any. */
function wrapperAt(text: string, at: number): string | null {
  let name: string | null = null;
  for (const match of text.matchAll(EXPORTED)) {
    if ((match.index ?? 0) > at) break;
    name = match[1] ?? match[2] ?? null;
  }
  return name;
}

/** Whether a screen can reach `command`. */
function reachable(command: string, code: Sources): boolean {
  const literal = `"${command}"`;
  for (const [path, text] of Object.entries(code)) {
    const at = text.indexOf(literal);
    if (at < 0) continue;
    const inIpc = path.includes("/lib/ipc/");
    if (!inIpc) return true;
    const wrapper = wrapperAt(text, at);
    if (!wrapper) continue;
    const used = new RegExp(`\\b${wrapper}\\b`);
    if (Object.entries(code).some(([other, body]) => other !== path && !other.includes("/lib/ipc/") && !other.includes("/preview/") && used.test(body))) return true;
  }
  return false;
}

/** Every setting writer: the stored-choice commands and the opt-ins' writers. */
function writers(commandMap: string): string[] {
  const registered = [...commandMap.matchAll(WRITE_COMMAND)].map((match) => match[1]!);
  return [...new Set([...registered.filter((name) => WRITER.test(name)), ...Object.values(OPT_IN_WRITERS)])].sort();
}

// Root-relative, so every key reads `/src/<path>` (a relative glob keys
// this folder's own files `./…`, which would hide `lib/ipc`).
const sources = import.meta.glob<string>("/src/**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true });
const commandMap = sources["/src/types/generated/commands.ts"] ?? "";
const generated = Object.entries(sources).filter(([path]) => path.startsWith("/src/types/generated/"));

describe("H48 every setting has a control, or a reason it hasn't", () => {
  it("reads the registry (the guard isn't vacuous)", () => {
    expect(commandMap.length).toBeGreaterThan(0);
    expect(writers(commandMap).length).toBeGreaterThan(40);
    expect(writers(commandMap)).toContain("account_set_preview_opt_in");
  });

  it("each opt-in the window is sent names the command that sets it", () => {
    const fields = new Set(generated.flatMap(([, text]) => [...text.matchAll(OPT_IN_FIELD)].map((match) => match[1]!)));
    expect(fields.has("preview_opt_in")).toBe(true);
    const unnamed = [...fields].filter((field) => !(field in OPT_IN_WRITERS));
    expect(unnamed, "an opt-in with no writer named in OPT_IN_WRITERS").toEqual([]);
    const registered = new Set([...commandMap.matchAll(WRITE_COMMAND)].map((match) => match[1]!));
    expect(Object.values(OPT_IN_WRITERS).filter((command) => !registered.has(command))).toEqual([]);
  });

  it("each setting writer is reachable from a screen, or listed as hidden with its reason", () => {
    const code = ownCode(sources);
    const stranded = writers(commandMap).filter((command) => !reachable(command, code) && !(command in HIDDEN));
    expect(stranded, "a setting no screen can change: give it a control, or list it in HIDDEN with why").toEqual([]);
  });

  it("the hidden list is true: each is a real writer, still without a control, with a reason", () => {
    const code = ownCode(sources);
    const all = new Set(writers(commandMap));
    for (const [command, why] of Object.entries(HIDDEN)) {
      expect(all.has(command), `${command} is no setting writer`).toBe(true);
      expect(reachable(command, code), `${command} has a control now: take it off HIDDEN`).toBe(false);
      expect(why.length).toBeGreaterThan(30);
    }
  });

  it("H48's own case: without a desktop App's Live preview row, live preview is stranded", () => {
    const code = ownCode(sources);
    expect(reachable("account_set_preview_opt_in", code)).toBe(true);
    const without = Object.fromEntries(Object.entries(code).filter(([path]) => !path.endsWith("/pages/app/AppPreview.tsx")));
    expect(reachable("account_set_preview_opt_in", without)).toBe(false);
  });

  it("catches a writer whose wrapper no screen uses, and passes one a screen calls", () => {
    const wrapper = 'export async function setThing(on: boolean) {\n  return call("thing_set", { on });\n}\n';
    expect(reachable("thing_set", { "../lib/ipc/thing.ts": wrapper })).toBe(false);
    // The preview's data and tests don't count as a screen.
    expect(reachable("thing_set", { "../lib/ipc/thing.ts": wrapper, "../preview/thing.ts": "setThing(true)" })).toBe(false);
    expect(reachable("thing_set", { "../lib/ipc/thing.ts": wrapper, "../pages/Thing.tsx": "void bridge.setThing(true)" })).toBe(true);
    expect(reachable("thing_set", { "../screens/Thing.tsx": 'call("thing_set", {})' })).toBe(true);
  });
});
