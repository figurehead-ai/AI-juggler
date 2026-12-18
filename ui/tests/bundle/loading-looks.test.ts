// @vitest-environment node
/**
 * The standing loading rule (maintainer, 2026-12-18: "current loader is
 * very poor … This should be a standing rule on every single panel that
 * can take time to load"). Every panel, card, chart, list or tile that
 * waits on data shows a skeleton shaped like its real content, drawn with
 * the skeleton kit (components/skeleton: the shared shimmer, still under
 * reduced motion), never a bare "—" or a lone "Loading…" / "Reading…".
 * docs/design/DESIGN-SYSTEM.md §4.13 states it.
 *
 * Two checks on the source, kept simple:
 *
 * 1. The skeleton tone and motion live in the kit. `bg-skeleton` and
 *    `animate-pulse` appear nowhere else (a skeleton drawn by hand
 *    pulsed on its own, out of step and out of shape).
 * 2. No lone loading line. A string or JSX text that is only a loading
 *    phrase ("Loading…", "Reading usage…", "Checking…") is allowed only
 *    where it isn't a panel's loading state: a button's or a row's own
 *    busy label while the list stays shown, a tooltip, a reader-only
 *    label of a skeleton, an action's own progress the user just started.
 *    Each such place is listed below with its reason and its count; a new
 *    one fails until it is a skeleton or listed with why.
 *
 * The rendered check is `expectDesignedSkeleton` (src/test/loading-kit):
 * every skeleton site's loading test runs it (busy, kit bones, no bare
 * "—" or lone loading line on screen), and Usage's own test
 * (components/usage/usage-loading.test.tsx) walks every card.
 */
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const SRC = fileURLToPath(new URL("../../src", import.meta.url));

/** Where the bone's tone and motion may be named. */
const TONE_ALLOWED: Record<string, string> = {
  "components/skeleton/Bones.tsx": "the kit's bone",
  "components/AppIcon.tsx": "an app icon off screen waits in the still skeleton tone (no shimmer) until it is read (AJ-E805); in view it is a kit bone",
  "components/TurnReview.tsx": "the live dot of a turn under review: a status, not a skeleton",
};

const LOADING_PHRASE = String.raw`(?:Loading|Reading|Fetching|Looking|Checking|Getting|Drawing)\b(?:[^"'\x60<>{}\n]|\$\{[^}\n]*\})*?(?:…|\.\.\.)`;
/** A string literal or JSX text that is only a loading phrase. */
const LONE = new RegExp(String.raw`(?:["'\x60]|>)\s*(${LOADING_PHRASE})\s*(?:["'\x60]|<|\{)`, "g");

const BUSY_LABEL = "a control's own busy label while its list or card stays shown (Load more → Loading…)";
const SR_ONLY = "said to readers only, as the label of a skeleton drawn in its place";

/** Each file's lone loading phrases that aren't a panel's loading state:
 * how many, and why. A count may only fall. */
const ALLOWED: Record<string, { count: number; why: string }> = {
  "components/BackupRestoreCard.tsx": { count: 1, why: "the restore the user started, checking every file: an action's progress" },
  "components/HomeFeed.tsx": { count: 1, why: BUSY_LABEL },
  "components/HomeFeedList.tsx": { count: 1, why: BUSY_LABEL },
  "components/HomeFeedShipped.tsx": { count: 1, why: BUSY_LABEL },
  "components/ReplayDialog.tsx": { count: 1, why: BUSY_LABEL },
  "components/SwitchSetupTurnOn.tsx": { count: 1, why: BUSY_LABEL },
  "components/UpdatesCard.tsx": { count: 1, why: BUSY_LABEL },
  "components/WindowedList.tsx": { count: 2, why: BUSY_LABEL },
  "components/WindowedRows.tsx": { count: 1, why: BUSY_LABEL },
  "components/ai/engine-setup-words.ts": { count: 3, why: "the setup's check the user started (said beside its skeleton, data-progress) and its Check again button's busy label" },
  "components/bot/BotConversation.tsx": { count: 2, why: BUSY_LABEL },
  "components/bot/BotReports.tsx": { count: 1, why: SR_ONLY },
  "components/switch/MoveScreen.tsx": { count: 1, why: "why Move is disabled while its offer is checked, beside the choice (D-127: a disabled option says why)" },
  "components/switch/SecretSteps.tsx": { count: 1, why: BUSY_LABEL },
  "lib/bot-status-words.ts": { count: 1, why: SR_ONLY },
  "lib/history-reading.ts": { count: 1, why: "the backend's first read of the history (minutes, not a load): a gauge says it, under the page's line saying how far" },
  "lib/home-needs.ts": { count: 1, why: SR_ONLY + " (Home's heading is its bone until the needs are known)" },
  "pages/messages/ThreadView.tsx": { count: 2, why: BUSY_LABEL },
  "pages/pool/InspectPool.tsx": { count: 1, why: "a disabled switch's reason while its setting is read (D-127)" },
  "pages/project/ProjectPool.tsx": { count: 1, why: "a disabled button's tooltip while the pool is read" },
  "pages/session/FindBar.tsx": { count: 1, why: BUSY_LABEL },
  "pages/session/LastMessages.tsx": { count: 2, why: BUSY_LABEL },
  "pages/session/LaterTurns.tsx": { count: 1, why: BUSY_LABEL },
  "pages/tasks/PoolTasks.tsx": { count: 2, why: BUSY_LABEL },
  "pages/tasks/StartSession.tsx": { count: 1, why: "a picker's placeholder while its options are read" },
  "pages/tasks/TaskTree.tsx": { count: 1, why: BUSY_LABEL },
  "screens/FirstRun.tsx": { count: 2, why: "the first run's scan step itself, the user's own (data-progress), over its found apps' skeleton rows" },
  "screens/PairingWizard.tsx": { count: 1, why: "the network search the user started (data-progress), over its machines' skeleton rows" },
  "screens/processes/GroupCleanupSheet.tsx": { count: 1, why: "one row's live check, in the row the user is acting on" },
  "screens/settings/ExactWindowRow.tsx": { count: 1, why: "a setting row's chip while its check runs, beside its switch" },
  "screens/settings/ai/models-words.ts": { count: 2, why: SR_ONLY + "; and a download's verify step, the user's own action" },
  "screens/tasks/TaskBoard.tsx": { count: 2, why: BUSY_LABEL },
};

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return name === "preview" || name === "test" ? [] : sources(path);
    return /\.tsx?$/.test(path) && !/\.test\.tsx?$/.test(path) ? [path] : [];
  });
}

/** The code without its comments' lines (a comment may quote the words). */
function code(text: string): string {
  return text
    .split("\n")
    .map((line) => (/^\s*(\*|\/\/|\/\*)/.test(line) ? "" : line))
    .join("\n");
}

const files = sources(SRC).map((path) => ({ file: relative(SRC, path).split("\\").join("/"), text: code(readFileSync(path, "utf8")) }));

describe("the standing loading rule (2026-12-18)", () => {
  it("the skeleton tone and its motion are the kit's alone", () => {
    const strays = files.filter(({ file, text }) => !TONE_ALLOWED[file] && !file.startsWith("components/skeleton/") && /\bbg-skeleton\b|animate-pulse/.test(text)).map(({ file }) => `${file}: draw it with the skeleton kit (components/skeleton) instead of bg-skeleton / animate-pulse`);
    expect(strays).toEqual([]);
  });

  it("no panel says only \"Loading…\": a lone loading line is a skeleton, or listed with why", () => {
    const problems: string[] = [];
    for (const { file, text } of files) {
      const found = [...text.matchAll(LONE)].map((match) => match[1]!);
      const allowed = ALLOWED[file]?.count ?? 0;
      if (found.length > allowed) problems.push(`${file}: ${found.map((words) => `"${words}"`).join(", ")}: draw the panel's skeleton with the kit (components/skeleton) in place of the words`);
    }
    expect(problems).toEqual([]);
  });

  it("the list only shrinks: a place that lost its line is lowered or taken off", () => {
    const now = new Map(files.map(({ file, text }) => [file, [...text.matchAll(LONE)].length]));
    const stale = Object.entries(ALLOWED).flatMap(([file, { count }]) => ((now.get(file) ?? 0) < count ? [`${file}: ${now.get(file) ?? 0} now, lower ALLOWED from ${count}`] : []));
    expect(stale).toEqual([]);
  });

  it("finds what it guards (a lone line, a bone tone by hand)", () => {
    expect([...'<p className="text-meta">Reading usage…</p>'.matchAll(LONE)].map((m) => m[1])).toEqual(["Reading usage…"]);
    expect([...'{data ? "No usage." : "Loading…"}'.matchAll(LONE)].map((m) => m[1])).toEqual(["Loading…"]);
    expect([...'emptyWords={`Reading ${n} apps…`}'.matchAll(LONE)].map((m) => m[1])).toEqual(["Reading ${n} apps…"]);
    expect([..."<p>Checking the switch to {target}…</p>".matchAll(LONE)]).toEqual([]);
    expect(/\bbg-skeleton\b|animate-pulse/.test('className="h-3 bg-skeleton motion-safe:animate-pulse"')).toBe(true);
  });
});
