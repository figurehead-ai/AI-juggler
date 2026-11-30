/**
 * AJ-E805 R3 (idle CPU, 0.5.3): a finished turn's review and summary are
 * asked for once, however often its post is drawn again or put back on
 * the page; a turn without an end, a failed ask and an answer saying why
 * there is none yet are asked again.
 */
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { onceByTurn, TURNS_KEPT } from "./turn-asks";
import { forgetSharedReads } from "./shared-read";
import { TurnReview } from "../components/TurnReview";
import type { ReviewAsk } from "../types/generated/ReviewAsk";

const asks = vi.hoisted(() => ({ review: 0 }));
vi.mock("./ipc/turn-review", async (original) => {
  const real = await original<typeof import("./ipc/turn-review")>();
  return {
    ...real,
    reviewTurn: (ask: ReviewAsk) => {
      asks.review += 1;
      return real.reviewTurn(ask);
    },
  };
});

const turn = (until: number | null): ReviewAsk => ({ session_id: "s-1", account_id: null, conversation_id: null, until_ms: until, ended: "finished" });

beforeEach(() => {
  forgetSharedReads();
  asks.review = 0;
});
afterEach(() => {
  cleanup();
  delete window.__AIJ_REVIEWS__;
});

describe("AJ-E805 R3 — a finished turn is asked for once", () => {
  it("a post drawn again or put back on the page asks nothing again", async () => {
    window.__AIJ_REVIEWS__ = { "s-1": { state: "shown", turn: "t1", files: 0, changed: [], reverted: [], undone_unclear: false, reverted_words: null, failures: [], question: null, tests: null, tests_words: null, risk: "low", risk_why: [], ai: null } };
    for (let i = 0; i < 5; i++) {
      const view = render(<TurnReview ask={turn(1_000)} quote />);
      await act(async () => Promise.resolve());
      view.unmount();
    }
    expect(asks.review).toBe(1);
    // Another turn is its own ask.
    render(<TurnReview ask={turn(2_000)} quote />);
    await act(async () => Promise.resolve());
    expect(asks.review).toBe(2);
  });

  it("a turn without an end, a failed ask and a 'not yet' answer are asked again", async () => {
    let n = 0;
    const read = vi.fn(async () => ++n);
    const once = onceByTurn(read);
    await once(turn(null));
    await once(turn(null));
    expect(read).toHaveBeenCalledTimes(2);
    const failing = vi.fn(async () => {
      throw new Error("busy");
    });
    const failOnce = onceByTurn(failing);
    await failOnce(turn(5)).catch(() => undefined);
    await failOnce(turn(5)).catch(() => undefined);
    expect(failing).toHaveBeenCalledTimes(2);
    const notYet = vi.fn(async () => "off");
    const notYetOnce = onceByTurn(notYet, (got) => got !== "off");
    await notYetOnce(turn(5));
    await notYetOnce(turn(5));
    expect(notYet).toHaveBeenCalledTimes(2);
  });

  it("keeps at most TURNS_KEPT turns, the least recently asked going first", async () => {
    const read = vi.fn(async (ask: ReviewAsk) => ask.until_ms);
    const once = onceByTurn(read);
    for (let i = 0; i <= TURNS_KEPT; i++) await once(turn(i));
    await once(turn(TURNS_KEPT));
    expect(read).toHaveBeenCalledTimes(TURNS_KEPT + 1);
    await once(turn(0));
    expect(read).toHaveBeenCalledTimes(TURNS_KEPT + 2);
  });
});
