/**
 * AJ-E3611 (D-117, the session pages, calm): the head says the state once,
 * at its level (amber words and dot at L2, red words and ✕ at L3, calm ink
 * otherwise, a neutral tag never tinted); nothing in the head or the
 * conversation loops; the reply area's Go to it is the one fill while the
 * question waits; the turn marks are quiet; a subagent's state is a
 * neutral tag with its hue on the glyph.
 */
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { GoToButton, SessionChips } from "./SessionHead";
import { conversationLevel, instanceLevel, type HeadLevel } from "./head-level";
import { Turn } from "./ConversationTurn";
import { STATUS } from "../subagents/words";
import type { SessionModel } from "./model";
import type { InstanceInfo } from "../../types/generated/InstanceInfo";
import type { ConversationInfo } from "../../lib/ipc/conversations";
import { instance, served } from "../../test/fixtures";
import { seedTurn } from "../../preview/conversation-feed";

afterEach(cleanup);

const T0 = Date.now();
const LOUD = /text-(warning|danger|live|success|accent)|bg-(warning|danger|live|success|accent)-soft|animate-pulse|animate-ping/;

function model(over: Partial<SessionModel["state"]>, live = true): SessionModel {
  return {
    live,
    state: { words: "Working", tone: "live", since: T0 - 60_000, working: false, asks: false, ...over },
    places: [],
    tool: "claude-code",
    sessionId: "s1",
    switchSource: "s1",
    conversationId: "c-1",
    viewedMs: null,
    cwd: "/Users/you/Dev/web",
    model: null,
    profileId: "claude-work",
    profileLabel: "Work",
  };
}

function chip(m: SessionModel, head?: HeadLevel): HTMLElement {
  const view = render(<SessionChips model={m} account={undefined} now={T0} head={head} />);
  return view.getByTestId("session-state-chip");
}

const row = (status: InstanceInfo["status"], needs: InstanceInfo["needs_attention"] = null): InstanceInfo =>
  instance({ id: `s-${status}`, status, needs_attention: needs, conversation_id: "c-1", last_activity_ms: T0 - 60_000 });

// As the backend serves it: its `need` from its facts.
const asking: ConversationInfo = served({
  open: true,
  id: "c-1", tool: "claude-code", account_id: "claude-work", account_label: "Work", project_id: null, cwd: null, title: "Fix it", git_branch: null,
  started_ms: T0 - 60_000, last_activity_ms: T0 - 30_000, tokens: null, live: true, session_id: null, places: [], pid: 1, state: "asks_you", probably: false,
  viewed_ms: null, background: false, inactive: false, subtask_count: null,
});

describe("the head says its state once, at its level", () => {
  it("each session's level is its rail row's (attentionLevel)", () => {
    expect(instanceLevel(row("running"))).toEqual({ level: 0, probably: false });
    expect(instanceLevel(row("waiting_user", "waiting_user"))).toEqual({ level: 2, probably: false });
    expect(instanceLevel(row("stuck", "stuck"))).toEqual({ level: 2, probably: true });
    expect(instanceLevel(row("failed", "failed")).level).toBe(3);
    expect(instanceLevel(row("finished")).level).toBe(0);
    expect(conversationLevel(asking).level).toBe(2);
    expect(conversationLevel(served({ ...asking, state: "working", need: undefined })).level).toBe(0);
  });

  it("L2: amber words and the amber dot, on a neutral tag", () => {
    const el = chip(model({ words: "Asks you", tone: "warning", asks: true }), { level: 2, probably: false });
    expect(el.dataset.level).toBe("2");
    expect(el.className).toContain("text-warning");
    expect(el.className).toContain("bg-surface-2");
    expect(el.className).not.toMatch(/-soft/);
    expect(el.querySelector(".level-mark[data-level='2']")).not.toBeNull();
  });

  it("probably stuck: the hollow ring", () => {
    const el = chip(model({ words: "Probably stuck", tone: "warning", asks: true }), { level: 2, probably: true });
    expect(el.querySelector(".level-mark")?.getAttribute("data-probably")).toBe("true");
  });

  it("L3: red words and the ✕, never a red tint", () => {
    const el = chip(model({ words: "Stopped with an error", tone: "danger" }, false), { level: 3, probably: false });
    expect(el.className).toContain("text-danger");
    expect(el.className).not.toMatch(/bg-danger/);
    expect(el.querySelector(".level-mark[data-level='3']")).not.toBeNull();
  });

  it("working (L0): calm words, a still teal dot, nothing that loops", () => {
    const el = chip(model({ words: "Working", tone: "live", working: true }), { level: 0, probably: false });
    expect(el.className).toContain("text-ink-2");
    expect(el.outerHTML).not.toMatch(LOUD);
    const mark = el.querySelector("[data-testid='session-state-mark']")!;
    expect(mark.className).toContain("bg-live");
    expect(mark.className).not.toMatch(/animate|dot-live/);
  });

  it("ended (L0): calm words and no mark; review (L1): a quiet ✓", () => {
    const ended = chip(model({ words: "Finished", tone: "neutral" }, false), { level: 0, probably: false });
    expect(ended.querySelector("[data-testid='session-state-mark']")).toBeNull();
    expect(ended.outerHTML).not.toMatch(LOUD);
    cleanup();
    const review = chip(model({ words: "Done, review it", tone: "accent" }), { level: 1, probably: false });
    expect(review.className).toContain("text-ink-2");
    expect(review.querySelector("[data-testid='session-state-mark']")?.textContent).toBe("✓");
  });
});

describe("one filled button per view", () => {
  it("Go to it steps down while the question card carries the fill, Enter still goes", () => {
    let went = 0;
    const view = render(<GoToButton onGo={() => (went += 1)} why={null} quiet />);
    const button = view.getByTestId("session-go-to");
    expect(button.hasAttribute("data-primary")).toBe(false);
    fireEvent.keyDown(window, { key: "Enter" });
    expect(went).toBe(1);
    cleanup();
    expect(render(<GoToButton onGo={() => undefined} why={null} />).getByTestId("session-go-to").hasAttribute("data-primary")).toBe(true);
  });
});

describe("the conversation's marks are quiet", () => {
  it("a turn that asks says so in muted words: the reply area's card is the loud copy", () => {
    const turn = seedTurn({ speaker: "assistant", text: "Rebase first?", at_ms: null }, 1);
    const view = render(
      <ol>
        <Turn turn={turn} tool="claude-code" speaker="Claude" layout="stretches" asks startedMs={null} working={false} />
      </ol>,
    );
    const note = view.getByTestId("last-turn-asks");
    expect(note.textContent).toBe("asks you");
    expect(note.className).toContain("text-muted");
    expect(view.container.innerHTML).not.toMatch(LOUD);
  });
});

describe("a subagent's state", () => {
  it("is a word with its glyph; only the glyph carries a hue, and Stopped is calm", () => {
    for (const status of Object.values(STATUS)) {
      expect(status).not.toHaveProperty("tone");
      expect(status.mark).toMatch(/^text-(live|success|danger|muted)$/);
    }
    expect(STATUS.stopped!.mark).toBe("text-muted");
  });
});
