/**
 * AJ-E2108 — a session page's body: its conversation as the main pane
 * (the last messages of a session another app runs, the terminal of one
 * AI Juggler runs), filling the height under the header, and beside it a
 * fixed column (where it runs, its runway, where it could continue) that
 * scrolls within itself. One layout for every kind of session.
 */
import { useContext, useEffect, useState, type JSX, type ReactNode, type RefObject } from "react";
import { SIDE_PANEL_ID, SideEdge, SideFloat, SidePanelToggle, useSideColumn, type SideMark } from "../../components/SidePanelToggle";
import { MoreBelow, useMoreBelow } from "../../components/MoreBelow";
import { PageFolded } from "../page-folded";

/** AJ-E2114 R1/R2: under this width of its own (the page's container,
 * never the window: Tailwind's `@4xl`, as this layout always used) the
 * session page draws no column beside its conversation. */
const SIDE_FROM = 896;
const SIDE_LABEL = "About this session";

/** The width a box's scroll bar takes from its content (0 while it
 * overlays or doesn't show). */
function useScrollbarGutter(box: RefObject<HTMLElement | null>): number {
  const [gutter, setGutter] = useState(0);
  useEffect(() => {
    const el = box.current;
    if (!el) return undefined;
    const measure = () => setGutter(Math.max(0, el.offsetWidth - el.clientWidth));
    measure();
    if (typeof ResizeObserver === "undefined") return undefined;
    const watch = new ResizeObserver(measure);
    watch.observe(el);
    for (const child of el.children) watch.observe(child);
    return () => watch.disconnect();
  });
  return gutter;
}

/** D-143 (PAT-SW): the column's cards while it isn't drawn (folded with
 * ⌘⇧I, or set aside to its slim edge, AJ-E2114), kept mounted but not
 * shown. Switch account… and ⌘⇧H open the switch list's dialog, which
 * the list in this column draws in the page's body: with the column
 * unmounted no list heard the press, and at 800 px (or 200 % zoom), where
 * the column folds by itself, Switch account… did nothing (the a11y gate
 * on #264). Hidden, so nothing in it is seen, read out or reachable by
 * Tab. */
function Parked({ children }: { children: ReactNode }): JSX.Element {
  return (
    <div hidden data-testid="session-side-parked">
      {children}
    </div>
  );
}

export function SessionColumns({ main, side, lead, mark = null, testId = "session-overview" }: { main: ReactNode; side: ReactNode; lead?: ReactNode; mark?: SideMark; testId?: string }): JSX.Element {
  const [box, moreBelow, onSideScroll] = useMoreBelow();
  // AJ-E1504 R2 (F89): folded (⌘⇧I), the side column steps aside and the
  // conversation gets the room; `lead` (Switch account…, D-143) stays,
  // above it on the right, where the column was.
  const folded = useContext(PageFolded);
  const [own, panel] = useSideColumn("session", SIDE_FROM, !folded);
  // The 0.5.0 walk, F7: with a scroll bar shown, the cards under `lead`
  // were 13 px narrower than it; `lead` leaves the same room.
  const gutter = useScrollbarGutter(box);
  if (folded) {
    return (
      <div className="@container/session flex min-h-0 flex-1 flex-col" data-testid={testId} data-folded="true">
        <div className={"mx-auto grid w-full max-w-[1440px] min-h-0 flex-1 grid-cols-1 gap-4 " + (lead ? "grid-rows-[auto_minmax(0,1fr)]" : "grid-rows-[minmax(0,1fr)]")}>
          {lead && (
            <div className="min-w-0 @4xl:ml-auto @4xl:w-[340px]" data-testid="session-lead">
              {lead}
            </div>
          )}
          <div className="flex min-h-[28rem] min-w-0 flex-col @4xl:min-h-0">{main}</div>
        </div>
        <Parked>{side}</Parked>
      </div>
    );
  }
  // AJ-E2114 R2/R3: hidden by the user, or a page too narrow for it: the
  // column leaves a slim edge (never stacked under the conversation), and
  // on a narrow page it floats over the content when asked.
  if (panel.collapsed) {
    return (
      <div ref={own} className="@container/session relative flex min-h-0 flex-1 flex-col" data-testid={testId} data-side="collapsed">
        <div className={"mx-auto grid w-full max-w-[1440px] min-h-0 flex-1 grid-cols-[minmax(0,1fr)_auto] gap-x-3 gap-y-4 " + (lead ? "grid-rows-[auto_minmax(0,1fr)]" : "grid-rows-[minmax(0,1fr)]")}>
          {lead && (
            <div className="col-start-1 row-start-1 min-w-0" data-testid="session-lead">
              {lead}
            </div>
          )}
          <div className={"col-start-1 flex min-h-0 min-w-0 flex-col " + (lead ? "row-start-2" : "row-start-1")}>{main}</div>
          <div className={"col-start-2 row-start-1 flex min-h-0 " + (lead ? "row-span-2" : "")}>
            <SideEdge page="session" label={SIDE_LABEL} mark={mark} />
          </div>
        </div>
        {panel.narrow && panel.open ? (
          <SideFloat page="session" label={SIDE_LABEL} className="right-[52px]">
            {side}
          </SideFloat>
        ) : (
          <Parked>{side}</Parked>
        )}
      </div>
    );
  }
  return (
    // R2 (the 0.5.0 re-walk): named, so what sits inside the main pane
    // (under the conversation switcher's own container) asks this one
    // whether the page has two columns (`@4xl/session:`).
    <div ref={own} className="@container/session flex min-h-0 flex-1 flex-col" data-testid={testId}>
      <div className="mx-auto grid w-full max-w-[1440px] min-h-0 flex-1 grid-cols-1 gap-4 @4xl:grid-cols-[minmax(0,1fr)_340px] @4xl:grid-rows-[minmax(0,1fr)]">
        <div className="flex min-h-[28rem] min-w-0 flex-col @4xl:col-start-1 @4xl:row-start-1 @4xl:min-h-0">{main}</div>
        {/* The column: its top row (its toggle, then `lead`), then its cards. */}
        <div className="flex min-w-0 flex-col gap-4 @4xl:col-start-2 @4xl:row-start-1 @4xl:min-h-0" data-side-panel="session" data-testid="session-column">
          {/* D-143 (PAT-SW): `lead`, the column's first thing, never
              scrolls away: above the cards, outside their scroll. 0.5.10:
              the column's own toggle starts the row, inside the column at
              the corner nearest the conversation, centred on Switch
              account…; with no `lead` the row holds the toggle alone. */}
          <div className="flex min-w-0 shrink-0 items-center gap-2" style={gutter > 0 ? { paddingRight: gutter } : undefined} data-testid="session-lead">
            <SidePanelToggle page="session" />
            {lead && <div className="min-w-0 flex-1">{lead}</div>}
          </div>
          <div className="flex min-w-0 flex-col gap-2 @4xl:min-h-0 @4xl:flex-1">
            <div
              ref={box}
              onScroll={onSideScroll}
              className="flex min-w-0 flex-col gap-4 rounded-card outline-none focus-visible:ring-1 focus-visible:ring-accent/60 @4xl:min-h-0 @4xl:flex-1 @4xl:overflow-y-auto"
              id={SIDE_PANEL_ID("session")}
              data-testid="session-side"
              data-more-below={moreBelow ? "true" : undefined}
              tabIndex={0}
              role="region"
              aria-label={SIDE_LABEL}
            >
              {side}
            </div>
            {/* Under the column, never over a card: the cards stay whole and
                bright, and this says there's more (a click scrolls to it). */}
            {moreBelow && <MoreBelow box={box} className="hidden @4xl:inline-flex" testId="session-side-more" />}
          </div>
        </div>
      </div>
    </div>
  );
}
