/**
 * AJ-E3402 vitest — find in a conversation: ⌘F and the Find button open
 * a bar; the backend's hits (the whole conversation, newest first) are
 * numbered, the newest gone to first; a match in an older turn pages
 * earlier turns in until it is shown; a match inside a closed fold opens
 * it; hits agree with the words on screen (the page's own match rule);
 * the terminal's ⌘F stays the terminal's; Esc closes; nothing to search,
 * no Find.
 */
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as ipc from "../../lib/ipc/conversations";
import type { ConversationSnapshotInfo, FindHitInfo, FindPageInfo, TurnBlockInfo, TurnInfo } from "../../lib/ipc/conversations";
import { resetConversationStore } from "../../lib/conversation-store";
import { blockOf } from "../../preview/conversation-feed";
import { LastMessages } from "./LastMessages";
import { Markdown } from "./Markdown";
import { matchesIn, needleOf } from "./find-text";
import { findWords, occurrencesOf } from "./useConversationFind";
import type { SessionModel } from "./model";

afterEach(() => {
  cleanup();
  resetConversationStore();
  vi.restoreAllMocks();
});

const model: SessionModel = {
  tool: "claude-code",
  profileId: "work",
  profileLabel: "Work",
  conversationId: "c1",
  sessionId: null,
  switchSource: "conversation:work:c1",
  live: false,
  state: { words: "Idle", tone: "neutral", asks: false, working: false, since: 0 },
  places: [],
  viewedMs: null,
  cwd: "/w/app",
  model: null,
};

const block = (kind: string, extra: Partial<TurnBlockInfo> = {}): TurnBlockInfo => blockOf({ kind, ...extra });
const turn = (offset: number, speaker: string, blocks: TurnBlockInfo[]): TurnInfo => ({ id: `7:${offset}`, revision: 1, offset, open: false, speaker, blocks, blocks_hidden: 0, at_ms: null, model: null, redacted: 0 });
const said = (offset: number, speaker: string, text: string) => turn(offset, speaker, [block("text", { text })]);

const snapshot = (turns: TurnInfo[], earlier: number | null = null): ConversationSnapshotInfo => ({
  state: "shown",
  subscription: 1,
  generation: 7,
  revision: 1,
  layout: "stretches",
  turns,
  earlier,
  status: null,
  skipped: 0,
});

const page = (hits: FindHitInfo[], further: number | null = null): FindPageInfo => ({ state: "shown", generation: 7, hits, further, read: 1000, from_index: false });

function follow(first: ConversationSnapshotInfo) {
  vi.spyOn(ipc, "conversationsFollow").mockResolvedValue(first);
  vi.spyOn(ipc, "conversationsUnfollow").mockResolvedValue(undefined);
}

async function openAndType(query: string) {
  fireEvent.click(await screen.findByTestId("conversation-find"));
  const input = await screen.findByTestId("conversation-find-input");
  expect(document.activeElement).toBe(input);
  fireEvent.change(input, { target: { value: query } });
  return input;
}

describe("AJ-E3402 the page's match rule", () => {
  it("finds what is shown: marks off, case and whitespace folded, never a button's words", () => {
    render(<Markdown text={"Some **Bold**   words\nand more\n\n```ts\ncode words\n```"} />);
    const root = screen.getByTestId("md");
    expect(matchesIn(root, needleOf("bold words")!)).toHaveLength(1);
    // A new line is a space; a code block's lines are words too.
    expect(matchesIn(root, needleOf("words and")!)).toHaveLength(1);
    expect(matchesIn(root, needleOf("words")!)).toHaveLength(2);
    // The code block's label and Copy are not the conversation's words.
    expect(matchesIn(root, needleOf("copy")!)).toHaveLength(0);
    expect(matchesIn(root, needleOf("ts")!)).toHaveLength(0);
  });

  it("numbers matches newest first and says how many", () => {
    const hits = [
      { offset: 300, count: 2, snippet: "" },
      { offset: 100, count: 1, snippet: "" },
    ];
    expect(occurrencesOf(hits)).toEqual([
      { offset: 300, k: 1 },
      { offset: 300, k: 0 },
      { offset: 100, k: 0 },
    ]);
    expect(findWords("cart", "done", 0, 3)).toBe("1 of 3");
    expect(findWords("cart", "finding", 1, 3)).toBe("2 of 3 so far");
    expect(findWords("cart", "finding", -1, 0)).toBe("Finding…");
    expect(findWords("cart", "done", -1, 0)).toBe("No matches");
    expect(findWords("cart", "failed", -1, 0)).toBe("Couldn't search just now.");
    expect(findWords(" ", "idle", -1, 0)).toBe("");
  });
});

describe("AJ-E3402 find in the conversation", () => {
  it("searches the whole conversation and goes to the newest match", async () => {
    follow(snapshot([said(100, "you", "Fix the cart"), said(200, "assistant", "The cart total is fixed."), said(300, "you", "Thanks")]));
    const find = vi.spyOn(ipc, "conversationsFind").mockResolvedValue(page([{ offset: 200, count: 1, snippet: "The cart total is fixed." }, { offset: 100, count: 1, snippet: "Fix the cart" }]));
    render(<LastMessages model={model} visible />);
    await openAndType("Cart");
    await waitFor(() => expect(screen.getByTestId("conversation-find-count").textContent).toBe("1 of 2"));
    expect(find).toHaveBeenCalledWith({ subscription: 1, generation: 7 }, "Cart", null);
    await waitFor(() => expect(document.querySelector("[data-find-current]")?.getAttribute("data-turn-id")).toBe("7:200"));
    // Enter: the next older one; Shift+Enter back.
    fireEvent.keyDown(screen.getByTestId("conversation-find-input"), { key: "Enter" });
    await waitFor(() => expect(document.querySelector("[data-find-current]")?.getAttribute("data-turn-id")).toBe("7:100"));
    expect(screen.getByTestId("conversation-find-count").textContent).toBe("2 of 2");
    fireEvent.keyDown(screen.getByTestId("conversation-find-input"), { key: "Enter", shiftKey: true });
    await waitFor(() => expect(screen.getByTestId("conversation-find-count").textContent).toBe("1 of 2"));
    // Esc closes and takes the marks away.
    fireEvent.keyDown(screen.getByTestId("conversation-find-input"), { key: "Escape" });
    expect(screen.queryByTestId("conversation-find-bar")).toBeNull();
    expect(document.querySelector("[data-find-current]")).toBeNull();
  });

  it("pages earlier turns in to reach an older match", async () => {
    follow(snapshot([said(500, "you", "latest"), said(600, "assistant", "nothing here")], 500));
    vi.spyOn(ipc, "conversationsFind").mockResolvedValue(page([{ offset: 120, count: 1, snippet: "the webhook" }]));
    const earlier = vi
      .spyOn(ipc, "conversationsEarlier")
      .mockResolvedValueOnce({ state: "shown", generation: 7, turns: [said(300, "assistant", "middle")], earlier: 300 })
      .mockResolvedValueOnce({ state: "shown", generation: 7, turns: [said(100, "you", "about the webhook"), said(200, "assistant", "ok")], earlier: null });
    render(<LastMessages model={model} visible />);
    await openAndType("webhook");
    await waitFor(() => expect(document.querySelector("[data-find-current]")?.getAttribute("data-turn-id")).toBe("7:100"));
    expect(earlier).toHaveBeenCalledTimes(2);
    // J20: a match far back is reached 60 turns a read (the backend's
    // most), the pages furthest from it let go as it goes.
    expect(earlier).toHaveBeenNthCalledWith(1, 1, 500, 60);
    expect(earlier).toHaveBeenNthCalledWith(2, 1, 300, 60);
    expect(screen.getByTestId("conversation-find-count").textContent).toBe("1 of 1");
  });

  it("opens the closed run of work that holds the match", async () => {
    const work = block("steps", { steps: ['ran "cargo test webhook"'], title: "Ran a command", calls: [] });
    follow(snapshot([said(100, "you", "test it"), turn(200, "assistant", [work, block("text", { text: "Done." })])]));
    vi.spyOn(ipc, "conversationsFind").mockResolvedValue(page([{ offset: 230, count: 1, snippet: 'ran "cargo test webhook"' }]));
    render(<LastMessages model={model} visible />);
    expect(screen.queryByTestId("last-turn-step-lines")).toBeNull();
    await openAndType("cargo test");
    await waitFor(() => expect(screen.getByTestId("last-turn-step-lines")).toBeTruthy());
    expect(screen.getByTestId("last-turn-fold-toggle").getAttribute("aria-expanded")).toBe("true");
    // What the backend counted is on screen.
    await waitFor(() => expect(document.querySelector("[data-find-current]")?.getAttribute("data-turn-id")).toBe("7:200"));
    const current = document.querySelector("[data-find-current]")!;
    expect(matchesIn(current, needleOf("cargo test")!)).toHaveLength(1);
  });

  it("goes on reading back while it hasn't reached the start, then says it found nothing", async () => {
    follow(snapshot([said(100, "you", "hello")]));
    const find = vi
      .spyOn(ipc, "conversationsFind")
      .mockResolvedValueOnce(page([], 50))
      .mockResolvedValueOnce(page([], null));
    render(<LastMessages model={model} visible />);
    await openAndType("absent");
    await waitFor(() => expect(screen.getByTestId("conversation-find-count").textContent).toBe("No matches"));
    expect(find).toHaveBeenCalledTimes(2);
    expect(find).toHaveBeenLastCalledWith({ subscription: 1, generation: 7 }, "absent", 50);
  });

  it("⌘F opens it, but not from the terminal", async () => {
    follow(snapshot([said(100, "you", "hello")]));
    vi.spyOn(ipc, "conversationsFind").mockResolvedValue(page([]));
    const terminal = document.createElement("div");
    terminal.className = "xterm";
    const field = document.createElement("textarea");
    terminal.append(field);
    document.body.append(terminal);
    render(<LastMessages model={model} visible />);
    await screen.findByTestId("conversation-find");
    field.focus();
    fireEvent.keyDown(window, { key: "f", metaKey: true });
    expect(screen.queryByTestId("conversation-find-bar")).toBeNull();
    field.blur();
    await act(async () => {
      fireEvent.keyDown(window, { key: "f", metaKey: true });
    });
    expect(screen.getByTestId("conversation-find-bar")).toBeTruthy();
    terminal.remove();
  });

  it("has no Find when there is nothing to search", async () => {
    follow({ ...snapshot([]), state: "off", subscription: null });
    render(<LastMessages model={model} visible />);
    await screen.findByTestId("last-messages-off");
    expect(screen.queryByTestId("conversation-find")).toBeNull();
  });
});
