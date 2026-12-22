/**
 * 0.5.11 vitest — Settings › Advanced › Bot debug log: off by default, its
 * hint says what "on" does, and Show in Finder and Clear are always shown,
 * disabled with the reason while the file is empty.
 */
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { BOT_DEBUG_HINT, BotDebugLogSection, botDebugFileWords } from "./BotDebugLogSection";

const w = (): Window => window;

afterEach(cleanup);
beforeEach(() => {
  delete w().__AIJ_BOT_DEBUG__;
});

describe("0.5.11 — Bot debug log", () => {
  it("is off by default, says what on does, and its buttons wait for a file", async () => {
    const { findByTestId, getByTestId } = render(<BotDebugLogSection />);
    const row = await findByTestId("bot-debug-log");
    expect(row.textContent).toContain(BOT_DEBUG_HINT);
    expect(BOT_DEBUG_HINT).toContain("on this computer only, never sent anywhere");
    expect(BOT_DEBUG_HINT).not.toMatch(/\bturns?\b|full request/);
    expect(getByTestId("bot-debug-log-switch").getAttribute("aria-checked")).toBe("false");
    expect(getByTestId("bot-debug-file").textContent).toContain("nothing to show or clear yet");
    expect(getByTestId("bot-debug-reveal").hasAttribute("disabled")).toBe(true);
    expect(getByTestId("bot-debug-clear").hasAttribute("disabled")).toBe(true);
    await act(async () => {
      fireEvent.click(getByTestId("bot-debug-log-switch"));
    });
    expect(w().__AIJ_BOT_DEBUG__?.on).toBe(true);
    expect(getByTestId("bot-debug-log").textContent).toContain("On from the next question.");
  });

  it("with questions kept: its size, then Clear empties it", async () => {
    w().__AIJ_BOT_DEBUG__ = { on: true, bytes: 3 * 1024 * 1024, turns: 12 };
    const { findByTestId, getByTestId } = render(<BotDebugLogSection />);
    const file = await findByTestId("bot-debug-file");
    expect(file.textContent).toContain("12 questions");
    expect(file.textContent).toContain("At most 20 MB");
    expect(getByTestId("bot-debug-reveal").hasAttribute("disabled")).toBe(false);
    await act(async () => {
      fireEvent.click(getByTestId("bot-debug-clear"));
    });
    expect(getByTestId("bot-debug-file").textContent).toContain("Empty");
  });

  it("words for one question", () => {
    expect(botDebugFileWords({ on: false, bytes: 900, turns: 1 })).toMatch(/^1 question, /);
  });
});
