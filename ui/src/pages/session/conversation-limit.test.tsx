/**
 * 0.5.5 J18 — a turn its tool stopped at a limit, on a conversation's
 * page: the stop said as a state, in place of the limit's message (the
 * adapter left those words out: never a reply), quiet as the page's
 * other marks.
 */
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { Turn } from "./ConversationTurn";
import { seedTurn } from "../../preview/conversation-feed";
import { resetsWords } from "../../lib/time-words";

afterEach(() => cleanup());

describe("0.5.5 J18 — a stop on the conversation's page", () => {
  it("says the limit it hit and when it resets, quietly", () => {
    const reset = Date.now() + 3 * 24 * 3_600_000;
    const turn = { ...seedTurn({ speaker: "assistant", blocks: [], at_ms: null }, 1), limit: { window: "weekly", resets_at_ms: reset } };
    const view = render(
      <ol>
        <Turn turn={turn} tool="claude-code" speaker="Claude" layout="stretches" asks={false} startedMs={null} working={false} />
      </ol>,
    );
    const stop = view.getByTestId("last-turn-limit");
    expect(stop.textContent).toBe(`Stopped: hit its weekly limit (${resetsWords(reset)}).`);
    expect(view.container.textContent).not.toMatch(/You've hit/u);
    expect(stop.className).not.toMatch(/text-(warning|danger)/u);
  });

  it("a turn with no stop draws none", () => {
    const view = render(
      <ol>
        <Turn turn={seedTurn({ speaker: "assistant", text: "Done.", at_ms: null }, 1)} tool="codex" speaker="Codex" layout="folded" asks={false} startedMs={null} working={false} />
      </ol>,
    );
    expect(view.queryByTestId("last-turn-limit")).toBeNull();
  });
});
