/**
 * AJ-E3401 R5 vitest — a driven session's panel reads the same feed and
 * draws the same turns as the session page (one renderer); only the
 * words still streaming in are its own line under them.
 */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { DrivenPanel } from "./DrivenPanel";
import { instance } from "../../test/fixtures";
import type { RuntimeInfo, RuntimeViewInfo } from "../../lib/ipc/runtime";

const runtime: RuntimeInfo = {
  kind: "driven",
  label: "Claude Code without a terminal",
  beta: true,
  state: "working",
  asks: [],
  can_steer: false,
  fell_back: null,
  error: null,
  limits: [],
  cut_off: null,
};

afterEach(() => {
  cleanup();
  Reflect.deleteProperty(window, "__AIJ_FIXTURE__");
});

describe("AJ-E3401 R5: a driven session on the one renderer", () => {
  it("draws the feed's turns, a picture and a run among them, with the streaming words under them", async () => {
    Object.assign(window, { __AIJ_FIXTURE__: {
      last_messages: {
        "conv-d": {
          state: "shown",
          redacted: 0,
          turns: [
            { speaker: "you", blocks: [{ kind: "text", text: "fix the totals" }, { kind: "image", image: { line: 9, nth: 0, media_type: "image/png", width: 800, height: 500, kind: "inline", url: null } }] },
            { speaker: "assistant", blocks: [{ kind: "steps", steps: ['ran "pnpm test"'], title: "Ran a command", calls: [] }, { kind: "text", text: "The rounding was off." }] },
          ],
        },
      },
    } });
    const session = instance({ id: "sess-d", status: "running", account_id: "acc-1", conversation_id: "conv-d", project_id: null, runtime });
    const view: RuntimeViewInfo = { session_id: "sess-d", runtime, items: [{ kind: "agent_message", text: "old item list", at_ms: 1 }], streaming: "Now running the tests", model: null, written: true };
    render(<DrivenPanel session={session} view={view} />);
    const list = await screen.findByTestId("driven-turns");
    // The session page's own turn rows.
    const turns = list.querySelectorAll("[data-testid='last-turn']");
    expect(Array.from(turns).map((turn) => turn.getAttribute("data-speaker"))).toEqual(["you", "assistant"]);
    expect(list.querySelector("[data-testid='conversation-image']")).not.toBeNull();
    expect(list.querySelector("[data-testid='last-turn-fold']")?.textContent).toContain("Ran a command");
    expect(list.textContent).toContain("The rounding was off.");
    // The live words, the panel's own, under the turns; the runtime's
    // item list no longer drawn beside them.
    expect(screen.getByTestId("driven-streaming").textContent).toBe("Now running the tests");
    expect(screen.queryByTestId("driven-items")).toBeNull();
  });
});
