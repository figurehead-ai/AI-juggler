/**
 * D-118 (AJ-E3701 R1) and AJ-E2114 — Home's body. With room, two columns
 * that scroll on their own: the feed on the left, read at 720 px at most,
 * and the right column (Your apps, Runway by account).
 *
 * Narrow (under 860 px of main area), or with the column hidden by the
 * header's toggle or ⌥⌘B, the feed keeps its own scroll beside the
 * column's slim edge. The edge keeps Your apps' icons (one click to each)
 * and the runway's loudest mark, and it floats the column over the feed
 * when asked. Never stacked under it (H17).
 *
 * Each column is `relative`: an absolutely placed child (a row's sr-only
 * words, its hover actions) then takes the column as its box and is
 * clipped there. Without it they escaped to the page's scroller
 * (pages.tsx, `relative`) and gave it a scroll of its own, so a wheel
 * moved both columns up and left a gap (CI run 43857640404,
 * home-scrolled).
 */
import { useEffect, type JSX, type ReactNode, type UIEvent } from "react";
import { SIDE_PANEL_ID, SideEdge, SideFloat, type SideMark } from "../components/SidePanelToggle";
import { COLUMNS, type HomeLayout } from "../lib/home-layout";
import { setSideNarrow, sidePresent, useSide } from "../lib/side-panel";

/** Home's side column, by the name its region has always had. */
const SIDE_LABEL = "Apps and runway";

/** Each column's hairline once it is scrolled (`.scroll-edge`). */
const edgeLine = (event: UIEvent<HTMLDivElement>) => event.currentTarget.toggleAttribute("data-scrolled", event.currentTarget.scrollTop > 0);

const SCROLLER = "scroll-edge relative min-h-0 min-w-0 overflow-y-auto overscroll-contain pb-10 pr-1";
/** The feed's column: the reading scope, a calm page with its own room. */
const READING = "reading scroll-edge relative min-h-0 min-w-0 overflow-y-auto overscroll-contain rounded-[14px] px-5 pt-4 pb-10";

export function HomeColumns({ layout, feed, side, edge, mark, feedRef }: {
  layout: HomeLayout;
  /** The feed's column: the pinned zone, the feed, its foot. */
  feed: ReactNode;
  /** The right column's cards. */
  side: ReactNode;
  /** What the folded column's edge keeps (Your apps' icons). */
  edge: ReactNode;
  mark: SideMark;
  feedRef: (node: HTMLDivElement | null) => (() => void) | undefined;
}): JSX.Element {
  useEffect(() => sidePresent("home"), []);
  useEffect(() => setSideNarrow("home", layout === "narrow"), [layout]);
  const panel = useSide("home");
  const aside = (
    <aside aria-label={SIDE_LABEL} id={panel.collapsed ? "home-side" : SIDE_PANEL_ID("home")} className="flex min-w-0 flex-col gap-5" data-testid="home-side" data-layout={layout}>
      {side}
    </aside>
  );
  // 0.5.5 (D-169, COL-12): the feed's column is the reading surface (its
  // posts have no panel of their own, PAT-SURF-9), the side column stays
  // on the canvas.
  const feedColumn = (
    <div ref={feedRef} onScroll={edgeLine} className={READING} data-testid="home-main">
      <div className="flex w-full max-w-[720px] flex-col gap-5">{feed}</div>
    </div>
  );
  if (panel.collapsed) {
    return (
      <div className="relative grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_auto] gap-3" data-testid="home-columns" data-side="collapsed">
        {feedColumn}
        <div className="flex min-h-0 pb-10">
          <SideEdge page="home" label={SIDE_LABEL} mark={mark}>
            {edge}
          </SideEdge>
        </div>
        {panel.open && (
          <SideFloat page="home" label={SIDE_LABEL} className="right-[52px] bottom-10">
            {aside}
          </SideFloat>
        )}
      </div>
    );
  }
  return (
    <div className={"grid min-h-0 flex-1 gap-6 " + COLUMNS} data-testid="home-columns">
      {feedColumn}
      <div onScroll={edgeLine} className={SCROLLER} data-testid="home-side-scroll">
        {aside}
      </div>
    </div>
  );
}
