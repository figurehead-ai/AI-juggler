/**
 * AJ-E1007, AJ-E1536 vitest — History: one search over project, Account, Provider,
 * model, branch, date and transcript text (snippet shown); Ended and
 * Archived lists; archive/unarchive in place; delete has no single-click
 * path (preview, then the typed word, then the token); replay is
 * labelled read-only with its history, lineage and process record;
 * retention shows a dry run before anything is removed.
 */
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { History, matchesFields } from "./History";
import { DeleteInstanceDialog } from "../components/DeleteInstanceDialog";
import { ReplayDialog } from "../components/ReplayDialog";
import { StorageRetentionCard } from "../components/StorageRetentionCard";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import type { ConversationInfo } from "../lib/ipc/conversations";
import { ConversationsProvider } from "../lib/conversations";
import { ActionHostProvider } from "../components/ItemMenu";
import type { ActionHost } from "../lib/actions";
import type { JSX, ReactNode } from "react";

import { served } from "../test/fixtures";

const w = () => window as unknown as Record<string, unknown>;
const calls = () => (w().__AIJ_HISTORY_CALLS__ as string[] | undefined) ?? [];
const DAY = 24 * 3_600_000;
const T = new Date(2026, 9, 1, 12).getTime();

const row = (id: string, status: string, over: Partial<InstanceInfo> = {}): InstanceInfo =>
  ({
    id,
    status,
    provider: "claude-code",
    account_id: "acc",
    account_label: "Work Max",
    model: "opus",
    git_branch: "feat/invoices",
    started_at_ms: T,
    last_activity_ms: T + 3_600_000,
    project_id: "p1",
    quota: null,
    tokens: null,
    cpu_pct: null,
    rss_bytes: null,
    child_count: 0,
    attention: null,
    needs_attention: null,
    machine_id: "this-mac",
    kind: "terminal",
    cwd: "/w",
    ...over,
  }) as InstanceInfo;

const projects = [{ id: "p1", name: "storefront" }] as ProjectInfo[];

function outsideOne(id: string, over: Partial<ConversationInfo> = {}): ConversationInfo {
  return served({
    id,
    tool: "codex",
    account_id: "acc2",
    account_label: "Personal",
    project_id: "p1",
    cwd: "/w",
    title: "Tidy the release notes",
    git_branch: "main",
    started_ms: T,
    last_activity_ms: T + 7_200_000,
    tokens: null,
    live: false,
    session_id: null,
    places: [],
    pid: null,
    state: null,
    viewed_ms: null, probably: false,
    background: false,
    inactive: false,
    subtask_count: null,
    ...over,
  });
}

/** History as the app has it: the conversations and the app's actions. */
function inApp(children: ReactNode, conversations: ConversationInfo[] = [], host: ActionHost = {}): JSX.Element {
  w().__AIJ_FIXTURE__ = { conversations };
  return (
    <ConversationsProvider>
      <ActionHostProvider host={host}>{children}</ActionHostProvider>
    </ConversationsProvider>
  );
}

const keys = (container: HTMLElement) =>
  Array.from(container.querySelectorAll<HTMLElement>("[data-testid='page-session-item']")).map((r) => r.dataset.key);

afterEach(() => {
  cleanup();
  delete w().__AIJ_FIXTURE__;
});
// History groups sessions by day from the real clock (History.tsx), and the
// fixtures sit at a fixed T: "now" is pinned beside them, so no day word
// changes as the calendar moves on. Only Date is faked.
beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(T + 2 * 3_600_000);
});
afterEach(() => {
  vi.useRealTimers();
});
beforeEach(() => {
  for (const key of ["__AIJ_HISTORY_CALLS__", "__AIJ_TRANSCRIPT_HITS__", "__AIJ_REPLAY__", "__AIJ_DELETE_PREVIEW__", "__AIJ_ACCOUNT_STORAGE__", "__AIJ_RETENTION_PREVIEW__"]) {
    delete w()[key];
  }
});

describe("AJ-E1007 search", () => {
  it("matches every field the task names", () => {
    const s = row("s1", "finished");
    for (const query of ["storefront", "work max", "claude", "opus", "invoices", "2026-10-01"]) {
      expect(matchesFields(s, "storefront", query)).toBe(true);
    }
    expect(matchesFields(s, "storefront", "storefront codex")).toBe(false);
  });

  it("finds transcript text with its snippet, and lists Ended and Archived apart", async () => {
    w().__AIJ_TRANSCRIPT_HITS__ = [{ session_id: "s2", snippet: "…traced the flaky Stripe webhook retry…" }];
    const sessions = [row("s1", "finished"), row("s2", "stopped", { git_branch: null }), row("s3", "finished", { lifecycle: "archived" }), row("s4", "running")];
    render(inApp(<History sessions={sessions} projects={projects} onChanged={() => {}} />));
    const ids = () => keys(document.body);
    expect(ids()).toEqual(["s/s1", "s/s2"]);
    fireEvent.change(document.body.querySelector("[data-testid='history-search']")!, { target: { value: "stripe" } });
    await waitFor(() => expect(ids()).toEqual(["s/s2"]));
    expect(document.body.querySelector("[data-testid='history-snippet']")!.textContent).toContain("Stripe webhook");
    fireEvent.change(document.body.querySelector("[data-testid='history-search']")!, { target: { value: "" } });
    fireEvent.click(document.body.querySelector("[data-testid='history-tab-archived']")!);
    expect(ids()).toEqual(["s/s3"]);
    // AJ-E1536: Unarchive is in the row's ⋯ menu.
    fireEvent.click(document.body.querySelector("[aria-label^='Actions for']")!);
    expect(document.querySelector("[data-testid='action-archive']")!.textContent).toContain("Unarchive");
    await act(async () => {
      fireEvent.click(document.querySelector("[data-testid='action-archive']")!);
    });
    expect(calls()).toContain("unarchive:s3");
  });
});

describe("AJ-E1536 History you can scan", () => {
  it("lists AI Juggler's ended sessions and the ones started outside it, each by what it was about, with its marks", async () => {
    const sessions = [row("s1", "finished", { title: "Fix the invoice export" }), row("s2", "running")];
    render(inApp(<History sessions={sessions} projects={projects} onChanged={() => {}} />, [outsideOne("c1")]));
    await waitFor(() => expect(keys(document.body)).toEqual(["c/acc2/c1", "s/s1"]));
    const [outside, mine] = Array.from(document.body.querySelectorAll<HTMLElement>("[data-testid='page-session-item']"));
    expect(outside!.textContent).toContain("Tidy the release notes");
    // E31 (AJ-E3103): its App, in the one row's place line (D-62's words).
    expect(outside!.querySelector("[data-testid='page-session-app']")!.textContent).toContain("Codex CLI · Personal");
    expect(mine!.textContent).toContain("Fix the invoice export");
    for (const item of [outside!, mine!]) {
      expect(item.querySelector("[data-testid='page-session-project']")!.textContent).toContain("storefront");
      expect(item.querySelector("[data-testid='mark-project']")).not.toBeNull();
    }
    // Searching by what it was about finds the outside one too.
    fireEvent.change(document.body.querySelector("[data-testid='history-search']")!, { target: { value: "release notes" } });
    await waitFor(() => expect(keys(document.body)).toEqual(["c/acc2/c1"]));
  });

  it("rc7 walk: one its app archived stays under Ended, marked so", async () => {
    render(inApp(<History sessions={[]} projects={projects} onChanged={() => {}} />, [outsideOne("c1", { app_archived: true }), outsideOne("c2", { title: "Plain" })]));
    await waitFor(() => expect(new Set(keys(document.body))).toEqual(new Set(["c/acc2/c1", "c/acc2/c2"])));
    expect(document.body.querySelectorAll("[data-testid='history-archived-in-app']")).toHaveLength(1);
    expect(document.body.querySelector("[data-testid='history-archived-in-app']")!.textContent).toBe("Archived in its app");
  });

  it("0.4.1: another app's session archived in AI Juggler is under Archived, still listed in its app; its menu unarchives it", async () => {
    const asked: [string, boolean][] = [];
    const host = { archiveConversation: (c: ConversationInfo, on: boolean) => void asked.push([c.id, on]) };
    render(inApp(<History sessions={[]} projects={projects} onChanged={() => {}} />, [outsideOne("c1", { archived_here: true }), outsideOne("c2", { title: "Plain" })], host));
    await waitFor(() => expect(keys(document.body)).toEqual(["c/acc2/c2"]));
    fireEvent.click(document.body.querySelector("[data-testid='history-tab-archived']")!);
    await waitFor(() => expect(keys(document.body)).toEqual(["c/acc2/c1"]));
    const chip = document.body.querySelector<HTMLElement>("[data-testid='history-archived-here']")!;
    expect(chip.textContent).toBe("Archived");
    expect(chip.title).toMatch(/^Archived in AI Juggler; still listed in .+$/);
    fireEvent.click(document.body.querySelector("[aria-label^='Actions for']")!);
    const action = document.querySelector<HTMLElement>("[data-testid='action-archive']")!;
    expect(action.textContent).toContain("Unarchive");
    await act(async () => {
      fireEvent.click(action);
    });
    expect(asked).toEqual([["c1", false]]);
  });

  it("a row opens its page; Delete is only in its ⋯ menu, last", async () => {
    const opened: string[] = [];
    render(
      inApp(<History sessions={[row("s1", "finished")]} projects={projects} onChanged={() => {}} />, [], {
        openSessionById: (id) => opened.push(id),
        openHistory: (s) => opened.push(s.id),
      }),
    );
    fireEvent.click(document.body.querySelector("[data-testid='page-session-row']")!);
    expect(opened).toEqual(["s1"]);
    expect(document.body.textContent).not.toContain("Delete…");
    fireEvent.click(document.body.querySelector("[aria-label^='Actions for']")!);
    const items = Array.from(document.querySelectorAll<HTMLElement>("[data-testid^='action-']")).map((item) => item.dataset.testid);
    expect(items.at(-1)).toBe("action-delete");
    // No single-click delete: the menu's Delete… only opens the confirm.
    fireEvent.click(document.body.querySelector("[data-testid='action-delete']")!);
    expect(calls().filter((call) => call.startsWith("delete:"))).toEqual([]);
    expect(items).toContain("action-replay");
  });
});

describe("AJ-E1007 delete", () => {
  it("has no single-click path: the row's menu, then the dialog's Delete permanently, with the preview's token; Cancel first, Return never deletes", async () => {
    let closed: boolean | null = null;
    render(<DeleteInstanceDialog sessionId="s1" name="storefront · Claude Code CLI · Work Max" onArchive={() => null} onClose={(deleted) => (closed = deleted)} />);
    await waitFor(() => expect(document.body.querySelector("[data-testid='delete-removes']")).not.toBeNull());
    // AJ-E3619 rank 25: the compact confirm; no typed word for one session.
    expect(document.body.textContent).toContain("Can't be undone");
    expect(document.body.querySelector("[data-testid='delete-confirm']")).toBeNull();
    expect(document.body.querySelector("[data-testid='delete-keeps']")!.textContent).toContain("tool's own transcript file");
    expect(document.body.querySelector("[data-testid='delete-archive']")).not.toBeNull();
    expect(document.activeElement).toBe(document.body.querySelector("[data-testid='delete-cancel']"));
    const go = () => document.body.querySelector<HTMLButtonElement>("[data-testid='delete-go']")!;
    // Return on Delete permanently is held back.
    const enter = new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true });
    go().dispatchEvent(enter);
    expect(enter.defaultPrevented).toBe(true);
    expect(calls()).toEqual(["delete-preview:s1"]);
    await act(async () => {
      fireEvent.click(go());
    });
    expect(calls()).toEqual(["delete-preview:s1", "delete:s1:mock-token"]);
    expect(closed).toBe(true);
  });

  it("a refused delete offers no delete button", async () => {
    w().__AIJ_DELETE_PREVIEW__ = {
      session_id: "s1", account_label: "Work Max", removes: [], keeps: [], token: null,
      refused: "It is part of a switch history — deleting it would break that lineage. Archive it instead.",
    };
    render(<DeleteInstanceDialog sessionId="s1" onClose={() => {}} />);
    await waitFor(() => expect(document.body.querySelector("[data-testid='delete-refused']")).not.toBeNull());
    expect(document.body.querySelector("[data-testid='delete-go']")).toBeNull();
  });
});

describe("AJ-E1007 replay", () => {
  it("is read-only, with what happened, its switches and its processes", async () => {
    w().__AIJ_REPLAY__ = {
      session_id: "s1", transcript_path: "/t/s1.jsonl", transcript: "{}", truncated: false, bytes: 2048,
      sha256: "ab12cd34ef56ab12cd34ef56", entries: [{ role: "user", text: "fix the invoice export" }],
      history: [{ kind: "status", what: "finished", at_ms: T }, { kind: "lifecycle", what: "archived", at_ms: T + DAY }],
      lineage: [{ direction: "in", other_account: "Personal", other_provider: "codex", state: "confirmed", fidelity: "F2" }],
      processes: [{ pid: 4242, role: "root", state: "exited", exit_kind: "clean", first_seen_ms: T, last_seen_ms: T + 60_000 }],
    };
    render(<ReplayDialog sessionId="s1" tool="claude-code" onClose={() => {}} />);
    await waitFor(() => expect(document.body.querySelector("[data-testid='replay-turns']")).not.toBeNull());
    expect(document.body.querySelector("#replay-title")!.textContent).toBe("Replay");
    expect(document.body.querySelector("[data-testid='replay-proof']")!.textContent).toBe("Read-only: the conversation as it was stored · 2 KB");
    expect(document.body.querySelector("[data-testid='replay-history-list']")!.textContent).toContain("Archived");
    expect(document.body.querySelector("[data-testid='replay-lineage-list']")!.textContent).toBe("Came from Codex CLI · Personal, as the same conversation in another app");
    expect(document.body.querySelector("[data-testid='replay-process-list']")!.textContent).toContain("The session's own process ended cleanly");
  });

  it("0.5.1 F79: draws the conversation with the session page's own turns, in plain words, no terminal or internal ids", async () => {
    w().__AIJ_REPLAY__ = {
      session_id: "s1", transcript_path: "/t/s1.jsonl", transcript: "{}", truncated: false, bytes: 48 * 1024,
      sha256: "9f2c1e7a4b3d9f2c1e7a4b3d",
      entries: [
        { role: "user", text: "The webhook retries twice. Find out why." },
        { role: "assistant", text: "The worker's clock is 40 s behind." },
        { role: "system", text: "compacted" },
        { role: "assistant", text: "Fixing the NTP config." },
        { role: "user", text: "Ship it." },
      ],
      history: [{ kind: "status", what: "running", at_ms: T }, { kind: "lifecycle", what: "reviewed", at_ms: T + 60_000 }],
      lineage: [{ direction: "in", other_account: "Personal", other_provider: "codex", state: "confirmed", fidelity: "F1" }],
      processes: [{ pid: 48230, role: "helper", state: "exited", exit_kind: "reaped", first_seen_ms: T, last_seen_ms: T }],
    };
    render(<ReplayDialog sessionId="s1" tool="claude-code" onClose={() => {}} />);
    // The turns themselves, not only their list: under load the list can
    // be there a moment before its turns are drawn.
    const drawn = () => [...document.body.querySelectorAll<HTMLElement>("[data-testid='replay-turns'] [data-testid='last-turn']")];
    await waitFor(() => expect(drawn().length).toBeGreaterThan(0));
    const turns = drawn();
    // Yours on the right, the agent's two messages as one turn; the
    // system line isn't part of the conversation.
    expect(turns.map((turn) => turn.dataset.speaker)).toEqual(["you", "assistant", "you"]);
    expect(turns[1]!.textContent).toContain("The worker's clock is 40 s behind.");
    expect(turns[1]!.textContent).toContain("Fixing the NTP config.");
    expect(turns[1]!.textContent).not.toContain("compacted");
    // Read-only: nothing to type into.
    expect(document.body.querySelector("[data-testid='replay-dialog'] textarea, [data-testid='replay-dialog'] input")).toBeNull();
    const text = document.body.querySelector("[data-testid='replay-dialog']")!.textContent;
    for (const raw of ["sha256", "9f2c1e7a", "48230", "reaped", "· reviewed", "confirmed", "F1", "user", "assistant"]) expect(text).not.toContain(raw);
    expect(text).toContain("Marked reviewed");
    expect(text).toContain("A process the session started was cleaned up by AI Juggler");
    expect(text).toContain("Came from Codex CLI · Personal, with the full story, fresh start");
    // Close is the kit's secondary, no outline.
    const close = document.body.querySelector<HTMLElement>("[data-testid='replay-close']")!;
    expect(close.className).not.toMatch(/border-hairline/);
  });
});

describe("AJ-E1007 retention", () => {
  it("keeps forever by default; cleanup is a dry run first", async () => {
    w().__AIJ_ACCOUNT_STORAGE__ = [
      { account_id: "acc", label: "Work Max", retention_days: null, instances: 12, history_events: 40, index_lines: 3200, transcript_bytes: 5 * 1024 * 1024 },
    ];
    w().__AIJ_RETENTION_PREVIEW__ = {
      account_id: "acc", retention_days: 90, token: "dry-1",
      deletes: [{ session_id: "s-old", project: "storefront", last_active_ms: T - 100 * DAY, kept_because: null }],
      kept: [{ session_id: "s-lineage", project: null, last_active_ms: T - 120 * DAY, kept_because: "It is part of a switch history" }],
      keeps: ["The tool's own transcript files"],
    };
    render(<StorageRetentionCard />);
    await waitFor(() => expect(document.body.querySelector("[data-testid='storage-row']")).not.toBeNull());
    expect(document.body.querySelector("[data-testid='storage-usage']")!.textContent).toContain("Your tool's transcripts: 5 MB, never removed");
    expect((document.body.querySelector("[data-testid='storage-review']") as HTMLButtonElement).disabled).toBe(true);
    fireEvent.click(document.body.querySelector("[data-testid='storage-retention']")!);
    await act(async () => {
      fireEvent.click(screen.getByTestId("storage-retention-90"));
    });
    expect(calls()).toContain("retention:acc:90");
    await waitFor(() => expect((document.body.querySelector("[data-testid='storage-review']") as HTMLButtonElement).disabled).toBe(false));
    await act(async () => {
      fireEvent.click(document.body.querySelector("[data-testid='storage-review']")!);
    });
    expect(document.body.querySelector("[data-testid='dry-run-deletes']")!.textContent).toContain("s-old");
    expect(document.body.querySelector("[data-testid='dry-run-kept']")!.textContent).toContain("switch history");
    expect(calls().some((call) => call.startsWith("retention-apply"))).toBe(false);
    await act(async () => {
      fireEvent.click(document.body.querySelector("[data-testid='dry-run-apply']")!);
    });
    expect(calls()).toContain("retention-apply:acc:dry-1");
  });
});

describe("AJ-E1538 History searches every session's words when that's on", () => {
  it("finds an outside session by what was said in it, with the words around it", async () => {
    w().__AIJ_TRANSCRIPT_HITS__ = [
      { session_id: null, account_id: "acc2", conversation_id: "c1", snippet: "…now the refund path for annual plans…" },
    ];
    const sessions = [row("s1", "finished", { title: "Fix the invoice export" })];
    render(inApp(<History sessions={sessions} projects={projects} onChanged={() => {}} />, [outsideOne("c1")]));
    await waitFor(() => expect(keys(document.body)).toEqual(["c/acc2/c1", "s/s1"]));
    fireEvent.change(document.body.querySelector("[data-testid='history-search']")!, { target: { value: "refund" } });
    await waitFor(() => expect(keys(document.body)).toEqual(["c/acc2/c1"]));
    expect(document.body.querySelector("[data-testid='history-snippet']")!.textContent).toContain("refund path");
  });

  it("0.5.5 J20: a long conversation comes a page at a time, never the whole transcript at once", async () => {
    w().__AIJ_REPLAY__ = {
      session_id: "s1", transcript_path: "/t/s1.jsonl", bytes: 9 * 1024 * 1024, sha256: "ab",
      entries: Array.from({ length: 2_000 }, (_, index) => ({ role: index % 2 ? "assistant" : "user", text: `message ${index}` })),
      history: [], lineage: [], processes: [],
    };
    render(<ReplayDialog sessionId="s1" tool="claude-code" onClose={() => {}} />);
    await waitFor(() => expect(document.body.querySelector("[data-testid='replay-turns']")?.getAttribute("data-turns-kept")).toBe("30"));
    expect(document.body.querySelectorAll("[data-testid='replay-turns'] [data-testid='last-turn']").length).toBeLessThanOrEqual(30);
    expect(document.body.querySelector("[data-testid='replay-earlier']")).not.toBeNull();
    expect(document.body.querySelector("[data-testid='replay-proof']")!.textContent).not.toContain("16 MB");
  });
});
