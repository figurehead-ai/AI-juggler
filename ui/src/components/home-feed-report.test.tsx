/**
 * ADR-0042 §10.1 vitest — a Bot report in Home's feed: J23's three rows
 * (the needs lines in code's words and Bot's cited sentences; one status
 * line that opens how it was made; the reactions), every cite opening its
 * record, This is wrong per sentence, and the gap line in place of a
 * report that couldn't be checked (code's words, no AI label). A
 * briefing (0.5.9, bot-briefings.md §2): its window, its groups in
 * code's rank with their headings' links, verdicts, a measured figure
 * only when one was measured and their needs links, code's rest line
 * last; a report kept before groups unchanged.
 */
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HomeFeedReport } from "./HomeFeedReport";
import { ownPost } from "./HomeFeedOwnPost";
import { OPEN_APP } from "../lib/apps";
import type { CardActions } from "./HomeFeedCard";
import { feedItem } from "../preview/feed";
import { REPORT, needWords, noteWords, reportTitle, windowWords } from "../lib/report-words";
import type { BotReportInfo } from "../types/generated/BotReportInfo";

afterEach(cleanup);
beforeEach(() => Reflect.set(window, "__AIJ_REPORT_ACTS__", []));

const AT = new Date(2026, 11, 3, 13, 0).getTime();

const report = (over: Partial<BotReportInfo> = {}): BotReportInfo => ({
  id: "r1",
  trigger: "scheduled",
  window_start_ms: AT - 4 * 3_600_000,
  window_end_ms: AT,
  state: "posted",
  needs: [{ key: "asks", session_id: "s-web", name: "web-app", at_ms: AT - 600_000 }],
  sentences: [
    { text: "api and docs finished their test fixes.", cites: [0, 1] },
    { text: "web-app is still on the login form.", cites: [2] },
  ],
  cites: [
    { kind: "session", id: "s-api", name: "api" },
    { kind: "session", id: "s-docs", name: "docs" },
    { kind: "session", id: "s-web", name: "web-app" },
  ],
  records_checked: 3,
  model: "Apple on-device",
  pinned: false,
  reaction: null,
  ...over,
});

function draw(r: BotReportInfo, onOpen = vi.fn(), onAll = vi.fn()) {
  const item = feedItem({ id: `r:${r.id}`, at_ms: AT, kind: "bot_report", category: "reports", level: 1, report: r });
  render(<HomeFeedReport item={item} report={r} when="1:00 PM" now={AT + 60_000} onOpen={onOpen} onAll={onAll} />);
  return { onOpen, onAll };
}

/** Briefings §2's evening (the fixture world): shop-api waits on you,
 * docs-site is measured at 12 of 14 tasks, Codex's sessions with no
 * project moved, mobile-app was quiet; two more quiet projects folded. */
const EVENING = new Date(2026, 11, 3, 20, 0).getTime();
const briefing = (over: Partial<BotReportInfo> = {}): BotReportInfo => report({
  window_start_ms: EVENING - 5 * 3_600_000,
  window_end_ms: EVENING,
  needs: [
    { key: "asks", session_id: "s-pay", name: "Drop the payments table", at_ms: EVENING - 170 * 60_000, why: "Drop the old payments table?" },
    { key: "working", session_id: "", name: "", at_ms: EVENING, count: 2 },
  ],
  sentences: [
    { text: "shop-api looks stuck: its agent has asked you since 5:10 PM.", cites: [0] },
    { text: "docs-site is nearly done: the search page is finished.", cites: [1] },
    { text: "Its agent says the changelog and a link check are left.", cites: [1] },
    { text: "Codex finished the import script.", cites: [2] },
  ],
  cites: [
    { kind: "session", id: "s-pay", name: "Drop the payments table" },
    { kind: "session", id: "s-search", name: "Search page" },
    { kind: "session", id: "s-import", name: "Import script" },
  ],
  groups: [
    { kind: "project", id: "proj-shop", title: "shop-api", verdict: "waiting_on_you", sentences: [0], needs: [{ key: "asks", session_id: "s-pay", name: "Drop the payments table", at_ms: EVENING - 170 * 60_000, why: "Drop the old payments table?" }] },
    { kind: "project", id: "proj-docs", title: "docs-site", verdict: "moving", sentences: [1, 2], needs: [], progress: { done: 12, total: 14, source: "tasks" } },
    { kind: "app", id: "app-codex", title: "Codex, no project", verdict: "done", sentences: [3], needs: [] },
    { kind: "project", id: null, title: "mobile-app", verdict: "quiet", sentences: [], needs: [] },
  ],
  rest: "2 other projects were quiet.",
  ...over,
});

describe("a Bot report", () => {
  it("row 1: the needs lines in code's words, then Bot's sentences with their cites", () => {
    const { onOpen } = draw(report());
    const words = screen.getByTestId("report-words");
    expect(within(words).getByTestId("report-need").textContent).toBe(`web-app ${needWords({ key: "asks" })}`);
    expect(within(words).getAllByTestId("report-sentence")).toHaveLength(2);
    fireEvent.click(within(words).getByRole("button", { name: REPORT.cite(2, "docs") }));
    expect(onOpen).toHaveBeenLastCalledWith({ kind: "session", id: "s-docs", name: "docs" });
    fireEvent.click(within(words).getByRole("button", { name: "web-app" }));
    expect(onOpen).toHaveBeenLastCalledWith({ kind: "session", id: "s-web" });
    expect(screen.getByText(/Afternoon report/)).toBeTruthy();
    expect(reportTitle({ trigger: "important", window_end_ms: AT })).toBe("Report");
  });

  it("a need says why in the agent's own words; what only went on working is one quiet line after the sentences", () => {
    draw(report({
      needs: [
        { key: "asks", session_id: "s-web", name: "web-app", at_ms: AT - 600_000, why: "Keep the old path?" },
        { key: "working", session_id: "", name: "", at_ms: AT, count: 3 },
      ],
    }));
    const words = screen.getByTestId("report-words");
    expect(within(words).getByTestId("report-need").textContent).toBe(`web-app ${needWords({ key: "asks" })}: “Keep the old path?”`);
    expect(within(words).getByTestId("report-working").textContent).toBe(REPORT.stillWorking(3));
    expect(words.lastElementChild?.getAttribute("data-testid")).toBe("report-working");
  });

  it("0.5.10: sessions still working get no note now, and the line says plainly when it comes", () => {
    draw(report({ needs: [{ key: "working", session_id: "", name: "", at_ms: AT, count: 3, notes_next: 3 }] }));
    expect(screen.getByTestId("report-working").textContent).toBe("3 sessions still working; their notes come in the next report");
    expect(REPORT.stillWorking(1, 1)).toBe("1 session still working; its note comes in the next report");
    expect(REPORT.stillWorking(3, 2)).toBe("3 sessions still working; 2 notes come in the next report");
    expect(REPORT.stillWorking(3, 0)).toBe("3 sessions still working");
    expect(REPORT.stillWorking(2, null)).toBe("2 sessions still working");
  });

  it("row 2: one status line, no AI label (D-172); open, the model as plain information, the records checked and This is wrong per sentence", () => {
    draw(report());
    const status = screen.getByTestId("report-status");
    expect(status.getAttribute("aria-expanded")).toBe("false");
    expect(status.textContent).toContain(REPORT.records(3));
    expect(screen.queryByTestId("report-made")).toBeNull();
    fireEvent.click(status);
    const made = screen.getByTestId("report-made");
    expect(status.textContent).not.toMatch(/\bAI\b/);
    expect(screen.getByTestId("report-model").textContent).toBe("Apple on-device");
    expect(made.textContent).not.toContain("Written by AI");
    expect(made.textContent).toContain(REPORT.checkedAgainst(3));
    const wrong = within(made).getAllByTestId("report-wrong");
    expect(wrong).toHaveLength(2);
    fireEvent.click(wrong[1]!);
    expect(window.__AIJ_REPORT_ACTS__).toContain("wrong:r1:1:true");
    expect(wrong[1]!.getAttribute("aria-pressed")).toBe("true");
  });

  it("row 3: Useful, Not useful, Less like this and Pin", () => {
    draw(report());
    const actions = screen.getByTestId("report-actions");
    fireEvent.click(within(actions).getByRole("button", { name: REPORT.useful }));
    fireEvent.click(within(actions).getByRole("button", { name: REPORT.pin }));
    expect(window.__AIJ_REPORT_ACTS__).toEqual(["react:r1:useful", "pin:r1:true"]);
    expect(within(actions).getByRole("button", { name: REPORT.useful }).getAttribute("aria-pressed")).toBe("true");
    fireEvent.click(within(actions).getByRole("button", { name: REPORT.useful }));
    expect(window.__AIJ_REPORT_ACTS__).toContain("react:r1:none");
  });

  it("a report that couldn't be checked is its gap line: code's words, no AI label, a link to All", () => {
    const { onAll } = draw(report({ state: "refused", needs: [], sentences: [], cites: [] }));
    const gap = screen.getByTestId("feed-report-gap");
    expect(gap.textContent).toBe(`${REPORT.gap(AT)} · ${REPORT.gapAll}`);
    expect(gap.textContent).not.toMatch(/\bAI\b/);
    expect(screen.queryByTestId("report-status")).toBeNull();
    fireEvent.click(within(gap).getByRole("button", { name: REPORT.gapAll }));
    expect(onAll).toHaveBeenCalledOnce();
  });
});

describe("a briefing (0.5.9)", () => {
  it("says its window, then one group a project in code's rank: heading, verdict, sentences, needs", () => {
    draw(briefing());
    const words = screen.getByTestId("report-words");
    expect(within(words).getByTestId("report-window").textContent).toBe(`${windowWords(briefing(), AT + 60_000)}:`);
    expect(windowWords(briefing(), EVENING + 60_000)).toMatch(/^From 3\sPM to 8\sPM today$/u);
    const groups = within(words).getAllByTestId("report-group");
    expect(groups.map((g) => within(g).getByTestId("report-group-head").textContent)).toEqual([
      "shop-api· waiting on you",
      "docs-site· moving· 12 of 14 tasks",
      "Codex, no project· done",
      "mobile-app· quiet",
    ]);
    expect(groups.map((g) => g.getAttribute("data-verdict"))).toEqual(["waiting_on_you", "moving", "done", "quiet"]);
    expect(within(groups[1]!).getAllByTestId("report-sentence").map((p) => p.textContent)).toEqual([
      "docs-site is nearly done: the search page is finished.2",
      "Its agent says the changelog and a link check are left.2",
    ]);
    // Its sentence cites the waiting session, so it is the telling: the
    // row under it is the session's link and its question, not "asks you"
    // again (NA1, 10:51).
    expect(within(groups[0]!).getByTestId("report-need").textContent).toBe("Drop the payments table: “Drop the old payments table?”");
    expect(within(groups[0]!).getByTestId("report-need").dataset.told).toBe("above");
    // The need is said once, in its group, never again on top.
    expect(within(words).getAllByTestId("report-need")).toHaveLength(1);
    expect(within(groups[3]!).queryAllByTestId("report-sentence")).toHaveLength(0);
  });

  it("NA1 10:51: a need under a decision line that cites it is its link, its state not said again; uncited, it keeps its state", () => {
    const need = { key: "asks", session_id: "s-inv", name: "invoice-cli · started 1:11 AM", at_ms: EVENING - 60_000 } as const;
    const told = briefing({
      needs: [need],
      sentences: [{ text: "“invoice-cli · started 1:11 AM” is waiting on your answer.", cites: [0] }],
      cites: [{ kind: "session", id: "s-inv", name: "invoice-cli · started 1:11 AM" }],
      groups: [{ kind: "project", id: "proj-inv", title: "invoice-cli", verdict: "waiting_on_you", sentences: [0], needs: [need] }],
      rest: null,
    });
    draw(told);
    const row = screen.getByTestId("report-need");
    expect(row.textContent).toBe("invoice-cli · started 1:11 AM");
    expect(row.textContent).not.toContain(needWords(need));
    expect(within(row).getByRole("button", { name: "invoice-cli · started 1:11 AM" })).toBeTruthy();
    cleanup();
    // The same words citing another record (a task of the same name): the
    // match is by the cite's kind and id, so the row keeps its state.
    draw({ ...told, cites: [{ kind: "task", id: "s-inv", name: "invoice-cli · started 1:11 AM" }] });
    expect(screen.getByTestId("report-need").textContent).toBe(`invoice-cli · started 1:11 AM ${needWords(need)}`);
  });

  it("a measured figure only where one was measured", () => {
    draw(briefing());
    const progress = screen.getAllByTestId("report-progress");
    expect(progress).toHaveLength(1);
    expect(progress[0]!.textContent).toBe("· 12 of 14 tasks");
    expect(screen.getByTestId("report-words").textContent).not.toMatch(/%/u);
  });

  it("each heading opens its project or App, each need its session; a heading the record didn't know opens nothing", () => {
    const { onOpen } = draw(briefing());
    const words = screen.getByTestId("report-words");
    fireEvent.click(within(words).getByRole("button", { name: "shop-api" }));
    expect(onOpen).toHaveBeenLastCalledWith({ kind: "project", id: "proj-shop" });
    fireEvent.click(within(words).getByRole("button", { name: "Codex, no project" }));
    expect(onOpen).toHaveBeenLastCalledWith({ kind: "app", id: "app-codex" });
    fireEvent.click(within(words).getByRole("button", { name: "Drop the payments table" }));
    expect(onOpen).toHaveBeenLastCalledWith({ kind: "session", id: "s-pay" });
    fireEvent.click(within(words).getByRole("button", { name: REPORT.cite(3, "Import script") }));
    expect(onOpen).toHaveBeenLastCalledWith({ kind: "session", id: "s-import", name: "Import script" });
    expect(within(words).queryByRole("button", { name: "mobile-app" })).toBeNull();
    expect(window.__AIJ_REPORT_ACTS__).toContain("opened:r1:project:proj-shop");
  });

  it("the still-working line, then code's rest line last", () => {
    draw(briefing());
    const words = screen.getByTestId("report-words");
    expect(within(words).getByTestId("report-rest").textContent).toBe("2 other projects were quiet.");
    expect(words.lastElementChild?.getAttribute("data-testid")).toBe("report-rest");
    expect(within(words).getByTestId("report-working").textContent).toBe(REPORT.stillWorking(2));
  });

  it("This is wrong still counts every sentence, in the report's order", () => {
    draw(briefing());
    fireEvent.click(screen.getByTestId("report-status"));
    expect(within(screen.getByTestId("report-made")).getAllByTestId("report-wrong")).toHaveLength(4);
  });

  it("a report kept before groups shows as it always did: no window line, no groups", () => {
    draw(report({ groups: null, rest: null }));
    const words = screen.getByTestId("report-words");
    expect(within(words).queryByTestId("report-window")).toBeNull();
    expect(within(words).queryByTestId("report-group")).toBeNull();
    expect(within(words).getAllByTestId("report-sentence")).toHaveLength(2);
    expect(words.firstElementChild?.getAttribute("data-testid")).toBe("report-need");
    cleanup();
    draw(report({ groups: [], rest: null }));
    expect(screen.queryByTestId("report-window")).toBeNull();
  });

  it("on Home, a project's heading opens the project's page by its id, an App's heading the App's page", () => {
    const opened: unknown[] = [];
    const actions: CardActions = { open: (item) => (opened.push(item.target), true), review: vi.fn(), railOf: () => null };
    const item = feedItem({ id: "r:r1", at_ms: AT, kind: "bot_report", category: "reports", level: 1, report: briefing() });
    const apps: string[] = [];
    const onApp = (event: Event) => {
      const detail: unknown = event instanceof CustomEvent ? event.detail : null;
      if (detail && typeof detail === "object" && "id" in detail) apps.push(String(detail.id));
    };
    window.addEventListener(OPEN_APP, onApp);
    render(<>{ownPost(item, actions, EVENING + 60_000)}</>);
    fireEvent.click(screen.getByRole("button", { name: "docs-site" }));
    expect(opened.at(-1)).toMatchObject({ session_id: null, project_id: "proj-docs" });
    fireEvent.click(screen.getByRole("button", { name: "Codex, no project" }));
    expect(apps).toEqual(["app-codex"]);
    fireEvent.click(screen.getByRole("button", { name: "Drop the payments table" }));
    expect(opened.at(-1)).toMatchObject({ session_id: "s-pay" });
    window.removeEventListener(OPEN_APP, onApp);
  });
});

describe("a briefing's progress notes (D-196)", () => {
  it("lists who was asked and when, and the skips worth saying, under How this report was made", () => {
    const asked = EVENING - 62 * 60_000;
    const r = briefing({
      groups: [
        { kind: "project", id: "proj-shop", title: "shop-api", verdict: "waiting_on_you", sentences: [0], needs: [], notes: [{ session_id: "s-pay", outcome: "answered", at_ms: asked }] },
        { kind: "project", id: "proj-docs", title: "docs-site", verdict: "moving", sentences: [1, 2], needs: [], notes: [{ session_id: "s-search", outcome: "late", at_ms: asked }] },
        { kind: "app", id: "app-codex", title: "Codex, no project", verdict: "done", sentences: [3], needs: [], notes: [{ session_id: "s-import", outcome: "skipped", why: "I can't ask the Codex app's agents yet; this uses their turns and tasks" }] },
      ],
    });
    draw(r);
    expect(screen.queryByTestId("report-notes")).toBeNull();
    fireEvent.click(screen.getByTestId("report-status"));
    const notes = within(screen.getByTestId("report-notes")).getAllByRole("listitem").map((li) => li.textContent);
    expect(notes).toEqual([
      noteWords({ outcome: "answered", at_ms: asked }, "shop-api"),
      noteWords({ outcome: "late", at_ms: asked }, "docs-site"),
      "Didn't ask Codex, no project's agent: I can't ask the Codex app's agents yet; this uses their turns and tasks",
    ]);
    expect(notes[0]).toMatch(/^Asked shop-api's agent at \d{1,2}:\d{2}/);
    expect(notes[1]).toContain("its answer comes in the next report");
  });

  it("says nothing of notes when none were asked", () => {
    draw(briefing());
    fireEvent.click(screen.getByTestId("report-status"));
    expect(screen.queryByTestId("report-notes")).toBeNull();
  });

  it("names the session where a project's several agents were asked", () => {
    const r = briefing({
      groups: [
        { kind: "project", id: "proj-docs", title: "docs-site", verdict: "moving", sentences: [1], needs: [], notes: [
          { session_id: "s-search", outcome: "worked", at_ms: EVENING },
          { session_id: "s-pay", outcome: "skipped", why: "its account is near its limit" },
        ] },
      ],
    });
    draw(r);
    fireEvent.click(screen.getByTestId("report-status"));
    const notes = within(screen.getByTestId("report-notes")).getAllByRole("listitem").map((li) => li.textContent);
    expect(notes[0]).toContain("Asked docs-site (Search page)'s agent at");
    expect(notes[0]).toContain("it started working instead of answering");
    expect(notes[1]).toBe("Didn't ask docs-site (Drop the payments table)'s agent: its account is near its limit");
  });
});

