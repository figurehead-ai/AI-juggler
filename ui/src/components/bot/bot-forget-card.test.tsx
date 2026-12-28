/**
 * 0.5.11 — a forget asks first: the card reads each memory from the store
 * by its key and shows it in its own words; Forget… opens the memory
 * screen's own sheet (the card deletes nothing itself); Keep it closes it.
 * While the read runs it shows a skeleton, a failed read says so with
 * Retry, and "Forgotten." shows only when the store says the key is gone
 * (point 4). More matches than it shows are counted, with the way to What
 * Bot remembers (point 5).
 */
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

const asked: string[] = [];
const texts: Record<string, string> = {
  "note:release": "the release goes out on fridays",
  "note:prs": "I review PRs in the morning",
};
let fail = false;
let hold: Promise<void> | null = null;

vi.mock("../../lib/bot-memory", () => ({
  MEMORY_CHANGED: "aij:bot-memory-changed",
  askForget: (memory: { key: string }) => asked.push(memory.key),
}));
vi.mock("../../lib/ipc/bot-memory-screen", () => ({
  memoryDetail: async (key: string) => {
    if (hold) await hold;
    if (fail) throw new Error("storage is busy");
    const text = texts[key];
    return text ? { item: { memory: { key, text } } } : null;
  },
}));

const { BotForgetCard, FORGET_CARD } = await import("./BotForgetCard");

afterEach(() => {
  cleanup();
  asked.length = 0;
  fail = false;
  hold = null;
});

describe("the forget card", () => {
  it("says Keep it with one memory shown", () => {
    render(<BotForgetCard keys={["note:release"]} more={0} onClose={async () => {}} />);
    expect(screen.getByTestId("bot-forget-keep").textContent).toBe("Keep it");
  });

  it("says Keep them all with several shown (it keeps every one)", () => {
    render(<BotForgetCard keys={["note:release", "note:prs"]} more={0} onClose={async () => {}} />);
    expect(screen.getByTestId("bot-forget-keep").textContent).toBe("Keep them all");
  });

  it("shows each memory in its own words, and Forget… only asks", async () => {
    render(<BotForgetCard keys={["note:release", "note:prs"]} more={0} onClose={async () => {}} />);
    expect(screen.getByText(FORGET_CARD.several)).toBeTruthy();
    expect(await screen.findByText("“the release goes out on fridays”")).toBeTruthy();
    const [first] = await screen.findAllByTestId("bot-forget-choice-forget");
    if (first) fireEvent.click(first);
    expect(asked).toEqual(["note:release"]);
    expect(screen.queryByTestId("bot-forget-more")).toBeNull();
  });

  it("shows a skeleton while reading, never Forgotten.", async () => {
    let release = () => {};
    hold = new Promise((done) => (release = done));
    render(<BotForgetCard keys={["note:release"]} more={0} onClose={async () => {}} />);
    expect(screen.getByRole("status", { name: FORGET_CARD.loading })).toBeTruthy();
    expect(screen.queryByText(FORGET_CARD.gone)).toBeNull();
    await act(async () => release());
    expect(await screen.findByText("“the release goes out on fridays”")).toBeTruthy();
  });

  it("says a failed read plainly, with Retry, never Forgotten.", async () => {
    fail = true;
    render(<BotForgetCard keys={["note:release"]} more={0} onClose={async () => {}} />);
    expect(await screen.findByTestId("bot-forget-failed")).toBeTruthy();
    expect(screen.queryByText(FORGET_CARD.gone)).toBeNull();
    fail = false;
    fireEvent.click(screen.getByText(FORGET_CARD.retry));
    expect(await screen.findByText("“the release goes out on fridays”")).toBeTruthy();
  });

  it("says Forgotten. only when the store says it is gone, and Keep it closes", async () => {
    const onClose = vi.fn(async () => {});
    render(<BotForgetCard keys={["note:gone"]} more={0} onClose={onClose} />);
    expect(await screen.findByText(FORGET_CARD.gone)).toBeTruthy();
    expect(screen.queryByTestId("bot-forget-choice-forget")).toBeNull();
    fireEvent.click(screen.getByTestId("bot-forget-keep"));
    expect(onClose).toHaveBeenCalledOnce();
  });

  it("counts the matches it doesn't show, with the way to What Bot remembers", async () => {
    render(<BotForgetCard keys={["note:release"]} more={2} onClose={async () => {}} />);
    expect((await screen.findByTestId("bot-forget-more")).textContent).toContain(FORGET_CARD.more(2));
    expect(screen.getByText(FORGET_CARD.open)).toBeTruthy();
  });
});
