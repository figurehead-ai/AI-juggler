/**
 * AJ-E1504 R2 (0.5.1 F89): ⌘⇧I folds a session page to its header line:
 * the side column steps aside so the conversation gets the room, and
 * Switch account… (D-143) stays one visible click.
 */
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { focusHandover, useHandoverFocus } from "../../lib/handover-focus";
import { SessionColumns } from "./SessionColumns";
import { PageFolded } from "../page-folded";

afterEach(cleanup);

function page(folded: boolean) {
  return render(
    <PageFolded.Provider value={folded}>
      <SessionColumns main={<p>its terminal</p>} side={<p>Where it runs</p>} lead={<button type="button">Switch account…</button>} />
    </PageFolded.Provider>,
  );
}

describe("a session page folded (⌘⇧I)", () => {
  it("shows its side column while open", () => {
    const view = page(false);
    expect(view.getByTestId("session-side").textContent).toContain("Where it runs");
    expect(view.getByText("its terminal")).toBeTruthy();
  });

  it("hides the side column when folded, keeping the conversation and Switch account…", () => {
    const view = page(true);
    expect(view.queryByTestId("session-side")).toBeNull();
    // Kept but not shown (D-143: its switch list still hears Switch account…).
    expect(view.getByText("Where it runs").closest("[hidden]")).toBe(view.getByTestId("session-side-parked"));
    expect(view.getByText("its terminal")).toBeTruthy();
    expect(view.getByRole("button", { name: "Switch account…" })).toBeTruthy();
    expect(view.getByTestId("session-overview").getAttribute("data-folded")).toBe("true");
  });
});

/** A side column's switch list, as HandoverSection and ContinueOn listen. */
function SwitchList({ heard }: { heard: () => void }) {
  useHandoverFocus(heard, "sess-1");
  return <p>Where it runs</p>;
}

describe("Switch account… with the side column not drawn (the a11y gate on #264)", () => {
  afterEach(() => vi.restoreAllMocks());

  function columns(folded: boolean, heard: () => void) {
    return render(
      <PageFolded.Provider value={folded}>
        <SessionColumns
          main={<p>its terminal</p>}
          side={<SwitchList heard={heard} />}
          lead={
            <button type="button" onClick={() => focusHandover("sess-1")}>
              Switch account…
            </button>
          }
        />
      </PageFolded.Provider>,
    );
  }

  it("folded (⌘⇧I): the press reaches the column's switch list, which opens its dialog", () => {
    const heard = vi.fn();
    const view = columns(true, heard);
    fireEvent.click(view.getByRole("button", { name: "Switch account…" }));
    expect(heard).toHaveBeenCalledTimes(1);
  });

  it("set aside to its edge on a narrow page (AJ-E2114): the press still reaches it", async () => {
    vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(760);
    const heard = vi.fn();
    const view = columns(false, heard);
    await waitFor(() => expect(view.getByTestId("session-overview").dataset.side).toBe("collapsed"));
    fireEvent.click(view.getByRole("button", { name: "Switch account…" }));
    expect(heard).toHaveBeenCalledTimes(1);
  });
});
