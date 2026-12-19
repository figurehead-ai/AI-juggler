/**
 * D-118 (AJ-E3701 R1) and AJ-E2114 — Home's body. With room, two columns
 * that scroll on their own: the feed on the left, read at 720 px at most,
 * and the right column (Your apps, each App with its Account's runway).
 *
 * Narrow (under 860 px of main area), or with the column hidden by its
 * own toggle (beside Your apps' heading, inside the column) or ⌥⌘B, the
 * feed keeps its own scroll beside the column's slim edge. The edge keeps Your apps' icons (one click to each)
 * and the runway's loudest mark, and it floats the column over the feed
 * when asked. Never stacked under it (H17).
 *
 * J33 (D-169, the approved home-feed mock): the feed's column is the
 * reading surface, edge to edge (Home's scroller reaches over the work
 * area's padding, shell/pages.tsx), with Home's title and counts inside it at its top;
 * the right column stays on the canvas with its own padding. The title
 * and the feed share one 720 px measure, centred in the column.
 *
 * Each column is `relative`: an absolutely placed child (a row's sr-only
 * words, its hover actions) then takes the column as its box and is
 * clipped there. Without it they escaped to the page's scroller
 * (pages.tsx, `relative`) and gave it a scroll of its own, so a wheel
 * moved both columns up and left a gap (CI run 43857640404,
 * home-scrolled).
 */
import { useEffect, type JSX, type ReactNode, type UIEvent } from "react";
import { SIDE_PANEL_ID, SideEdge, SideFloat, SidePanelScope, type SideMark } from "../components/SidePanelToggle";
import { COLUMNS, type HomeLayout } from "../lib/home-layout";
import { setSideNarrow, sidePresent, useSide } from "../lib/side-panel";

/** Home's side column, by the name its region has always had. */
const SIDE_LABEL = "Apps and runway";

/** Each column's hairline once it is scrolled (`.scroll-edge`). */
const edgeLine = (event: UIEvent<HTMLDivElement>) => event.currentTarget.toggleAttribute("data-scrolled", event.currentTarget.scrollTop > 0);

/** 0.5.9: a scroller's top room is its content's, never its own padding:
 * the edge line sticks below a scroller's padding, so text scrolled into
 * that band showed above the line, under the title (the briefings
 * gallery, after a night away). */
const SCROLLER = "scroll-edge relative min-h-0 min-w-0 overflow-y-auto overscroll-contain px-5 pb-10";
/** The feed's column: the reading scope, edge to edge, its head on top. */
const READING = "reading flex min-h-0 min-w-0 flex-col";
/** The column's room on each side, the head's and the feed's alike. */
const GUTTER = "px-8";
/** The one measure the title and the feed are read at. */
const MEASURE = "mx-auto flex w-full max-w-[720px] flex-col";

export function HomeColumns({ layout, head, feed, side, edge, mark, feedRef }: {
  layout: HomeLayout;
  /** Home's title, counts and any page banner, at the top of the column. */
  head: ReactNode;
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
    <aside aria-label={SIDE_LABEL} id={panel.collapsed ? "home-side" : SIDE_PANEL_ID("home")} className="flex min-w-0 flex-col gap-5 pt-5" data-testid="home-side" data-side-panel={panel.collapsed ? undefined : "home"} data-layout={layout}>
      {/* Its toggle sits in its first heading's row (Your apps). */}
      <SidePanelScope page="home">{side}</SidePanelScope>
    </aside>
  );
  // 0.5.5 (D-169, COL-12): the feed's column is the reading surface (its
  // posts have no panel of their own, PAT-SURF-9), the side column stays
  // on the canvas.
  const feedColumn = (
    <div className={READING} data-testid="home-reading">
      <div className={"shrink-0 pt-5 " + GUTTER} data-testid="home-head">
        <div className={MEASURE + " gap-4"}>{head}</div>
      </div>
      <div ref={feedRef} onScroll={edgeLine} className={"scroll-edge relative min-h-0 min-w-0 flex-1 overflow-y-auto overscroll-contain pb-10 " + GUTTER} data-testid="home-main">
        <div className={MEASURE + " gap-5 pt-4"}>{feed}</div>
      </div>
    </div>
  );
  if (panel.collapsed) {
    return (
      <div className="relative grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_auto]" data-testid="home-columns" data-side="collapsed">
        {feedColumn}
        {/* Its toggle's icon where the column's was, on Your apps' heading line. */}
        <div className="flex min-h-0 px-2 pt-3 pb-5">
          <SideEdge page="home" label={SIDE_LABEL} mark={mark}>
            {edge}
          </SideEdge>
        </div>
        {panel.open && (
          <SideFloat page="home" label={SIDE_LABEL} className="right-14 bottom-5 mt-5">
            {aside}
          </SideFloat>
        )}
      </div>
    );
  }
  return (
    <div className={"grid min-h-0 flex-1 " + COLUMNS} data-testid="home-columns">
      {feedColumn}
      <div onScroll={edgeLine} className={SCROLLER} data-testid="home-side-scroll">
        {aside}
      </div>
    </div>
  );
}
