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
  // The coordinator's reading of 2ac371cc9: forgotten by the card's own
  // Forget (or on What Bot remembers), the card says only "Forgotten.".
  it("says only Forgotten., with no question and no Keep it, once every memory on it is gone", async () => {
    render(<BotForgetCard keys={["note:gone", "note:also-gone"]} more={2} onClose={async () => {}} />);
    expect((await screen.findByTestId("bot-forget-done")).textContent).toBe(FORGET_CARD.gone);
    expect(screen.queryByText(FORGET_CARD.several)).toBeNull();
    expect(screen.queryByText(FORGET_CARD.one)).toBeNull();
    expect(screen.queryByTestId("bot-forget-keep")).toBeNull();
    expect(screen.queryByTestId("bot-forget-more")).toBeNull();
  });

  it("asks about the one left when the other is gone", async () => {
    render(<BotForgetCard keys={["note:gone", "note:release"]} more={0} onClose={async () => {}} />);
    expect(await screen.findByText(FORGET_CARD.one)).toBeTruthy();
    expect(screen.getByTestId("bot-forget-keep").textContent).toBe("Keep it");
    expect(screen.queryByTestId("bot-forget-done")).toBeNull();
  });

  it("a failed read is never taken as gone: the card still asks", async () => {
    fail = true;
    render(<BotForgetCard keys={["note:release"]} more={0} onClose={async () => {}} />);
    expect(await screen.findByTestId("bot-forget-failed")).toBeTruthy();
    expect(screen.getByText(FORGET_CARD.one)).toBeTruthy();
    expect(screen.queryByTestId("bot-forget-done")).toBeNull();
  });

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

  // 0.5.11 (the coordinator's ruling on 2ac371cc9): with every memory on
  // it gone there is nothing to keep, so no Keep it; the card's own close
  // button still closes it.
  it("says Forgotten. only when the store says it is gone, and its close button closes", async () => {
    const onClose = vi.fn(async () => {});
    render(<BotForgetCard keys={["note:gone"]} more={0} onClose={onClose} />);
    expect(await screen.findByText(FORGET_CARD.gone)).toBeTruthy();
    await screen.findByTestId("bot-forget-done");
    expect(screen.queryByTestId("bot-forget-choice-forget")).toBeNull();
    expect(screen.queryByTestId("bot-forget-keep")).toBeNull();
    // Nothing left to confirm: the header says only "Forget", and the ×
    // is "Close", not "Cancel".
    expect(screen.getByText(FORGET_CARD.doneEyebrow)).toBeTruthy();
    expect(screen.queryByText(FORGET_CARD.eyebrow)).toBeNull();
    expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: FORGET_CARD.close }));
    expect(onClose).toHaveBeenCalledOnce();
  });

  it("asks with Confirm · Forget and a Cancel while a memory is on it", async () => {
    render(<BotForgetCard keys={["note:release"]} more={0} onClose={async () => {}} />);
    expect(await screen.findByText("“the release goes out on fridays”")).toBeTruthy();
    expect(screen.getByText(FORGET_CARD.eyebrow)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Cancel" })).toBeTruthy();
  });

  it("counts the matches it doesn't show, with the way to What Bot remembers", async () => {
    render(<BotForgetCard keys={["note:release"]} more={2} onClose={async () => {}} />);
    expect((await screen.findByTestId("bot-forget-more")).textContent).toContain(FORGET_CARD.more(2));
    expect(screen.getByText(FORGET_CARD.open)).toBeTruthy();
  });
});
