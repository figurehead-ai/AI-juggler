/**
 * AJ-E2114 — a pool's inspector is its side column. Beside the canvas it
 * needs the page to keep about 900 px of its own (the canvas's room plus
 * the inspector's default width), and it is drawn only while no panel
 * (Tasks, Messages) takes the width. Too narrow for it, or hidden by its
 * own toggle (at its head's left, inside it) or ⌥⌘B, it leaves a slim edge (its mark: something in
 * the pool waits on you) and floats over the canvas when asked, or when a
 * member is chosen on a narrow page (`revealSide`).
 */
import type { JSX, ReactNode } from "react";
import { SIDE_PANEL_ID, SideEdge, SideFloat, SidePanelScope, useSideColumn } from "../../components/SidePanelToggle";
import type { SideNow } from "../../lib/side-panel";

const POOL_SIDE_FROM = 900;

/** The pool page's box for its width, and the inspector's state. */
export function usePoolSide(panelOpen: boolean): [(el: HTMLElement | null) => void, SideNow] {
  return useSideColumn("pool", POOL_SIDE_FROM, !panelOpen);
}

/** Where the inspector goes: beside the canvas, or its edge and, asked,
 * floated over the canvas. Tasks and Messages are the page's other tabs
 * (D-55): open, they take the whole width (beside the inspector their list
 * and their open task or thread were squeezed into a column a few words
 * wide at 1280 px, the 0.3 re-render), and the inspector stays mounted,
 * hidden, as it was, for the canvas. */
export function PoolSide({ panelOpen, side, needs, inspector }: { panelOpen: boolean; side: SideNow; needs: number; inspector: ReactNode }): JSX.Element {
  return (
    <>
      {!panelOpen && side.collapsed && (
        <div className="flex shrink-0 py-2 pr-2 pl-3" data-testid="pool-side-edge">
          <SideEdge page="pool" label="Inspector" mark={needs > 0 ? "warning" : null} />
        </div>
      )}
      {!panelOpen && side.collapsed && side.open && (
        <SideFloat page="pool" label="Inspector" bare className="top-2 right-[60px] bottom-2">
          {inspector}
        </SideFloat>
      )}
      <div id={side.collapsed ? undefined : SIDE_PANEL_ID("pool")} className={panelOpen || side.collapsed ? "hidden" : "contents"} data-side-panel={side.collapsed ? undefined : "pool"} data-testid="pool-inspector-slot">
        {/* Its toggle sits in its head (or, setting up, the checklist's). */}
        {side.collapsed ? null : <SidePanelScope page="pool">{inspector}</SidePanelScope>}
      </div>
    </>
  );
}
