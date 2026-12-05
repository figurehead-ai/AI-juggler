// 0.5.3 H12: a count of sessions says "sessions", in the rail's words, never "open".
import { describe, expect, it } from "vitest";
import { sessionsCount, sessionsWords } from "./session-count-words";
import { BAND_WORDS, BANDS, STATE_WORDS } from "../components/related/order";
import { suggestedGroups } from "./suggested";
import type { RelationCountsInfo } from "./ipc/relations";
import { PICKER } from "../components/watches/watches-words";

/** A count written as "open": in a template (`${n} open`), in JSX
 * (`{open} open`, H40: This Mac's head escaped the template-only form as
 * "6 open"), or a literal; not a prop (`open={…}`) nor a boolean
 * attribute after one (`ref={…} open`). */
const COUNT_OPEN = /(\$\{[^}]+\}|(?<!=)\{[^}]+\}|\b\d+) open\b(?!\s*=)|[Nn]othing open|[Nn]one open|[Nn]o session open|(?:\$\{[^}]+\}|\b\d+) sessions are[`"'}\s]*open\b(?!\s+in\b)/g;

/** J37 (0.5.5): a session said to be "open" in a sentence ("None of its
 * sessions is open", "No session is open in these projects now",
 * "Everything on it is open now"): open means a running App, sessions
 * run. Open in an App is a place and stays ("1 session is open in it",
 * "sessions are open in Claude app"). */
const SESSION_OPEN = /\b(?:sessions? (?:is|are)|[Ee]verything (?:on it|here|there) is) open\b(?!\s+in (?:it\b|its app\b|the app\b|an? app\b|[A-Z]))/g;

/** J37 follow-up (0.5.5): a filter, group or chip of sessions named
 * "Open" or "Open now" (a label in a table, a picker group, a palette
 * group). "Open now" names running Apps and profiles only: the rail's
 * section (PlaceBoardParts) and its tour card, first run's found
 * profiles, the palette's App facts; a message thread is Open as a
 * thread (its own state, messages/words.ts). */
const OPEN_LABEL = /\blabel(?:: |\()"Open(?: now)?"|group\("[a-z]+", "Open(?: now)?"|^\s*(?:open|openNow): "Open(?: now)?",$|title="Open now"|section-label">Open now</g;
const OPEN_LABEL_ALLOWED = /\/(?:PlaceBoardParts\.tsx|tour\.ts|messages\/words\.ts|FirstRunMore\.tsx)$/;

const of = (...states: ("working" | "idle" | "asks_you" | "done_review" | "ended")[]) => states.map((state) => ({ state }));

describe("H12 session counts", () => {
  it("count sessions, one rule for every row", () => {
    expect(sessionsCount(1)).toBe("1 session");
    expect(sessionsCount(3)).toBe("3 sessions");
    expect(sessionsWords([])).toBe("No sessions");
    expect(sessionsWords(of("working"))).toBe("1 session working");
    expect(sessionsWords(of("working", "idle", "working"))).toBe("3 sessions · 2 working");
    expect(sessionsWords(of("idle", "idle"))).toBe("2 sessions · idle");
    // A session that asks you isn't idle; its row's mark says it.
    expect(sessionsWords(of("asks_you"))).toBe("1 session");
    expect(sessionsWords(of("asks_you", "working"), 1)).toBe("2 sessions · 1 needs you");
    expect(sessionsWords(of("asks_you", "asks_you"), 2)).toBe("2 sessions · 2 need you");
  });

  it("the guard catches every way a count is written, and no prop", () => {
    const hits = (line: string) => [...line.matchAll(COUNT_OPEN)].map((match) => match[0]);
    expect(hits("label: `${count} open`")).toEqual(["${count} open"]);
    expect(hits('open > 0 ? <span key="open">{open} open</span> : null,')).toEqual(["{open} open"]);
    expect(hits('<span className="font-normal">· {rows.length} open</span>')).toEqual(["{rows.length} open"]);
    expect(hits("3 open")).toEqual(["3 open"]);
    // 0.5.5: the remove sheet's "3 sessions are open" (live ones run).
    expect(hits("title={`${open.length === 1 ? \"A session is\" : `${open.length} sessions are`} open`}")).toHaveLength(1);
    expect(hits("2 sessions are open")).toEqual(["2 sessions are open"]);
    // Open in an app (the restart's "3 sessions are open in it") is a place.
    expect(hits("${open} sessions are`} open in it, none working.")).toEqual([]);
    expect(hits("<Chevron row={row} open={open} onToggle={onToggle} />")).toEqual([]);
    expect(hits('<dialog ref={dialogRef} open aria-modal="true">')).toEqual([]);
  });

  it("J37: the guard catches a session said to be open, and no place", () => {
    const hits = (line: string) => [...line.matchAll(SESSION_OPEN)].map((match) => match[0]);
    expect(hits('titleNoneOpen: "Your team is drawn. None of its sessions is open.",')).toEqual(["sessions is open"]);
    expect(hits("No session is open in these projects now.")).toEqual(["session is open"]);
    expect(hits('empty={"Everything on it is open now."}')).toEqual(["Everything on it is open"]);
    expect(hits("Everything here is open now.")).toEqual(["Everything here is open"]);
    expect(hits("2 sessions are open")).toEqual(["sessions are open"]);
    // Open in an App is a place.
    expect(hits("1 session is open in it, none working.")).toEqual([]);
    expect(hits("3 sessions are open in Claude app · Work")).toEqual([]);
    expect(hits("None of its sessions is running: they show here as they start.")).toEqual([]);
    expect(hits("No session is running in these projects now.")).toEqual([]);
  });

  it("J37 follow-up: a session filter or group is never \"Open\"", () => {
    expect(STATE_WORDS.open).toBe("Running");
    expect(BANDS.map((band) => BAND_WORDS[band])).toEqual(["Needs you", "Working", "Idle", "Last 7 days", "Earlier"]);
    expect(PICKER.openNow).toBe("Running");
    const running: RelationCountsInfo = { kind: "folder", id: "p", sessions: { all: 2, open: 1, ended: 1, archived: 0 }, projects: 0, folders: 0, apps: 0, subscriptions: 0, tools: 0, machines: 0, launch_settings: 0, pools: 0 };
    expect(suggestedGroups([running]).map((group) => group.label)).toEqual(["Running"]);
    const hits = (line: string) => [...line.matchAll(OPEN_LABEL)].map((match) => match[0]);
    expect(hits('  { id: "open", label: "Open now" },')).toHaveLength(1);
    expect(hits('{label("Open now")}')).toHaveLength(1);
    expect(hits('...group("open", "Open now", sessionRows(input))')).toHaveLength(1);
    expect(hits('  open: "Open",')).toHaveLength(1);
    expect(hits('  openNow: "Open now",')).toHaveLength(1);
    expect(hits('<Section title="Open now" icon={<IconPlay />} testId="app-open">')).toHaveLength(1);
    expect(hits('<span className="section-label">Open now</span>')).toHaveLength(1);
    // An action named Open opens a thing: not a state.
    expect(hits('return { open: "Open", goTo: null, continue: null };')).toEqual([]);
    expect(hits('actions={[{ label: "Open", onClick: open }]}')).toHaveLength(1);
  });

  it("no source names a session filter or group \"Open\"", () => {
    const sources = import.meta.glob<string>("../**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true });
    const offenders: string[] = [];
    for (const [path, text] of Object.entries(sources)) {
      if (/\.test\.tsx?$|\/generated\/|\/preview\//.test(path) || OPEN_LABEL_ALLOWED.test(path)) continue;
      const lines = text.split("\n").filter((line) => !/^\s*(\*|\/\/|\/\*|\{\/\*)/.test(line) && !/onClick|task/i.test(line));
      for (const line of lines) for (const match of line.matchAll(OPEN_LABEL)) offenders.push(`${path}: ${match[0]}`);
    }
    expect(offenders).toEqual([]);
  });

  it("no source writes a count as \"N open\", \"Nothing open\" or \"None open\"", () => {
    const sources = import.meta.glob<string>("../**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true });
    const offenders: string[] = [];
    for (const [path, text] of Object.entries(sources)) {
      if (/\.test\.tsx?$|\/generated\/|\/preview\//.test(path)) continue;
      // Code lines only (a comment may quote old words), and not a task's:
      // "open" is a task's own status ("3 open tasks").
      const lines = text.split("\n").filter((line) => !/^\s*(\*|\/\/|\/\*|\{\/\*)/.test(line) && !/task/i.test(line));
      for (const line of lines) {
        for (const match of line.matchAll(COUNT_OPEN)) offenders.push(`${path}: ${match[0]}`);
        for (const match of line.matchAll(SESSION_OPEN)) offenders.push(`${path}: ${match[0]}`);
      }
    }
    expect(offenders).toEqual([]);
  });
});
