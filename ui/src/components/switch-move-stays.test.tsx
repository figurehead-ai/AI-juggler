/**
 * AJ-E2329 vitest — the move screen's "Stays" row: what belongs to the
 * account a move leaves (its Artifacts and their comment replies), said
 * plainly with a link to the guide; nothing when nothing stays.
 */
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { MoveBody } from "./switch/MoveScreen";
import { EXAMPLE_MOVE_OFFER } from "../preview/switch-move";

const STAYS =
  "17 Artifacts it watches for comments stay with Claude app · Work, and their comments are no longer answered automatically: they belong to the account that published them";

function body(stays: string[]) {
  return render(<MoveBody offer={{ ...EXAMPLE_MOVE_OFFER, stays }} target="Claude app · Personal" source="Claude app · Work" tool="claude-code" takeNotes={false} onTakeNotes={vi.fn()} />);
}

afterEach(() => {
  cleanup();
  delete window.__AIJ_OPENED__;
});

describe("Move: what stays with the old account", () => {
  it("says it plainly, with a link to the guide", () => {
    window.__AIJ_OPENED__ = [];
    const view = body([STAYS]);
    const text = view.getByTestId("switch-move-stays").textContent ?? "";
    expect(text).toContain("Stays");
    expect(text).toContain(`${STAYS}.`);
    expect(text).not.toMatch(/monitor|artifacts\.json|armed|transcript/i);
    fireEvent.click(view.getByTestId("switch-move-stays-more"));
    expect(window.__AIJ_OPENED__).toEqual([{ kind: "guide", id: "switching#artifacts-stay-with-their-account" }]);
  });

  it("shows nothing when nothing stays", () => {
    expect(body([]).queryByTestId("switch-move-stays")).toBeNull();
  });
});
