/**
 * 0.5.6: "remember …" is the model's `remember` call; its answer says
 * what it kept, and under it the receipt says where (What Bot remembers)
 * with Edit and Undo. Nothing shows for a turn that kept nothing.
 */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { STATES } from "../../preview/bot";
import { BotMemoryKept } from "./BotMemoryParts";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";

afterEach(cleanup);

function remembered(): BotTurnInfo {
  const turns = STATES.remember!.bot.turns ?? [];
  const kept = turns.find((t) => t.memory);
  if (!kept) throw new Error("the preview keeps a memory");
  return { ...kept, outcome: "general" };
}

describe("BotMemoryKept", () => {
  it("says where the memory is kept, with Edit and Undo", () => {
    render(<BotMemoryKept turn={remembered()} />);
    const kept = screen.getByTestId("bot-memory-kept");
    expect(kept.textContent).toContain("Kept in");
    expect(screen.getByTestId("bot-memory-edit")).toBeTruthy();
    expect(screen.getByTestId("bot-memory-undo")).toBeTruthy();
  });

  it("shows nothing for a turn that kept no memory", () => {
    const { container } = render(<BotMemoryKept turn={{ ...remembered(), memory: null }} />);
    expect(container.textContent).toBe("");
  });
});
