/**
 * AJ-E2114 R3 — the pieces every page with a side column shares: the quiet
 * toggle inside the column, the slim edge a collapsed column leaves (the
 * same toggle at its top, the column's name, its loudest mark so a need is
 * never hidden silently, D-117, and anything the page keeps there), the
 * floated column over a narrow page, and the hook that measures the page's
 * own width. One state per page type (lib/side-panel): the column's
 * toggle, the edge and ⌥⌘B say and do the same.
 *
 * 0.5.8 (the maintainer: "any side panel anywhere should be made
 * collapsable", and Home's toggle went unnoticed): every toggle says what
 * it does and its keys, "Hide the side panel (⌥⌘B)", as its name and in a
 * tip drawn on hover and on keyboard focus (ICN-3: never a `title`, which
 * the web view shows late and never on focus), and the edge shows "Show"
 * on hover and keyboard focus.
 *
 * 0.5.10 (the maintainer, a repeat complaint: "You can't put an icon that
 * will collapse the panel outside of it"): the control that hides a column
 * is always inside it, never in the page's header. Shown, it sits in the
 * column's own top header row, at the corner nearest the main content
 * (left: every column is on the right), centred on that row's first
 * heading, inside the column's edge and padding; it adds no band of its
 * own. Collapsed, the edge left in its place carries it at its top. A
 * column marks itself with `data-side-panel` and gives its first heading
 * row the toggle, directly (`page`) or through `SidePanelScope` when that
 * row is drawn by a shared part (Home's Your apps, the memory subjects).
 */
import { createContext, useContext, useEffect, useRef, useState, type CSSProperties, type FocusEvent, type JSX, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { keysOf } from "../lib/shortcuts";
import { dismissSide, setSideNarrow, sidePresent, toggleSide, useSide, type SideNow, type SidePage } from "../lib/side-panel";
import { TIP_LOOK, keepInWindow, keyboardFocus, useTipSpot } from "./WhyTip";

export const SIDE_PANEL_ID = (page: SidePage) => `side-panel-${page}`;

/** A column's loudest need, for its edge (D-117's levels: 3 is L3). */
export type SideMark = "danger" | "warning" | null;

function IconSidePanel({ open }: { open: boolean }): JSX.Element {
  return (
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <rect x="3.5" y="4.5" width="17" height="15" rx="2.5" />
      <path d="M14.5 4.5v15" />
      {open && <path d="M16.8 8.5h1.4M16.8 11h1.4M16.8 13.5h1.4" />}
    </svg>
  );
}

/** "Hide the side panel (⌥⌘B)" or "Show the side panel (⌥⌘B)", as every
 * toggle on every page says it (its name and its tip). */
export function sideToggleWords(shown: boolean): string {
  return `${shown ? "Hide" : "Show"} the side panel (${keysOf("side-panel")[0]})`;
}

/** The keys for assistive tech (aria-keyshortcuts), from the same binding. */
const KEYS_ARIA = "Alt+Meta+B";

/** In a column's header row: its 6 px of room around the icon reach into
 * the row's margins, so the row keeps its height and the icon lines up
 * with the column's text. */
const IN_ROW = "-my-1.5 -ml-1.5 shrink-0 ";

const TOGGLE = "rounded-lg p-1.5 outline-none transition-colors hover:bg-surface-2 hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60 ";

/** After a press that swapped one toggle for the other (the column's for
 * the edge's, or back), focus goes to the one on screen now (R6). */
function focusToggleLater(page: SidePage): void {
  requestAnimationFrame(() => document.querySelector<HTMLElement>(`[data-side-toggle='${page}']`)?.focus());
}

/** Where a toggle's tip is anchored: `left` is its right edge's x. */
type Anchor = { left: number; top: number };
/** Both toggles sit at their column's left, beside the main content: the
 * tip goes to their left, over the content, never over the column. */
const toTheLeft = (box: DOMRect): Anchor => ({ left: box.left - 8, top: box.top + box.height / 2 });

/** A toggle's tip, drawn on hover and on keyboard focus (the name tip's
 * pattern, WhyTip's look, kept inside the window). Its words repeat the
 * toggle's name, so assistive tech skips it. */
function useToggleTip(words: ReactNode, testId: string, place: (box: DOMRect) => Anchor) {
  const { ref, at, show, hide } = useTipSpot<HTMLButtonElement>(place);
  const style: CSSProperties | undefined = at ? { right: window.innerWidth - at.left, top: at.top, transform: "translateY(-50%)" } : undefined;
  const tip =
    at &&
    createPortal(
      <span ref={keepInWindow} role="presentation" aria-hidden="true" style={style} className={TIP_LOOK + " w-max max-w-64"} data-testid={testId} data-tip="">
        {words}
      </span>,
      document.body,
    );
  const on = {
    onPointerEnter: show,
    onPointerLeave: hide,
    onFocus: (event: FocusEvent<HTMLButtonElement>) => {
      if (keyboardFocus(event.currentTarget)) show();
    },
    onBlur: hide,
  };
  return { ref, on, hide, tip };
}

/** The column a part is drawn in, for a toggle placed by a shared part
 * (Home's Your apps, the memory subjects, a pool's checklist): outside a
 * column (the float, another screen) there is none. */
const ScopeOf = createContext<SidePage | null>(null);

/** A side column's contents: a `SidePanelToggle` with no `page` in them
 * hides or shows this column. */
export function SidePanelScope({ page, children }: { page: SidePage; children: ReactNode }): JSX.Element {
  return <ScopeOf.Provider value={page}>{children}</ScopeOf.Provider>;
}

/**
 * The column's own toggle, shown while the column is beside the content:
 * the first thing in the column's top header row, at its left (the corner
 * nearest the main content). One toggle per state (the coordinator's
 * review): folded, the edge's toggle is the control and this one is gone;
 * floated over a narrow page, the float's × closes it; nothing either on a
 * page whose column isn't drawn (a tab with none, a page type with none).
 * `page` names the column; without it, the enclosing `SidePanelScope`'s.
 * It takes no height in its row and its icon starts at the column's text
 * edge (IN_ROW), so a row centred on its heading (`items-center`) keeps
 * its height and the icon's centre is the heading's; a row aligned to its
 * top wraps it in a box one heading line tall (`flex h-[1lh] items-center`
 * with the heading's type).
 */
export function SidePanelToggle({ page, testId = "side-toggle" }: { page?: SidePage; testId?: string }): JSX.Element | null {
  const scope = useContext(ScopeOf);
  const target = page ?? scope;
  return target ? <ColumnToggle page={target} testId={testId} /> : null;
}

function ColumnToggle({ page, testId }: { page: SidePage; testId: string }): JSX.Element | null {
  const side = useSide(page);
  const words = sideToggleWords(side.shown);
  const { ref, on, hide, tip } = useToggleTip(words, `${testId}-tip`, toTheLeft);
  if (side.present === 0 || side.collapsed) return null;
  return (
    <>
      <button
        ref={ref}
        type="button"
        data-side-toggle={page}
        {...on}
        onClick={() => {
          hide();
          toggleSide(page);
          focusToggleLater(page);
        }}
        aria-expanded={side.shown}
        aria-controls={SIDE_PANEL_ID(page)}
        aria-label={words}
        aria-keyshortcuts={KEYS_ARIA}
        data-testid={testId}
        className={TOGGLE + IN_ROW + (side.shown ? "text-ink-2" : "text-muted")}
      >
        <IconSidePanel open={side.shown} />
      </button>
      {tip}
    </>
  );
}

const MARK_WORDS: Record<NonNullable<SideMark>, string> = { danger: "Something here needs you", warning: "Something here is worth a look" };

/** The collapsed column: a slim edge with the only toggle while folded,
 * what it holds, its loudest mark, and anything the page keeps on it
 * (Home's App icons). On hover anywhere on the edge, and on the toggle's
 * keyboard focus, the toggle shows its word ("Show", or "Hide" while the
 * column floats) and its hover fill, so the edge reads as the way back.
 * The name reads top to bottom; at large text sizes (the edge too narrow
 * for it) it gives way to the toggle's tip. */
export function SideEdge({ page, label, mark = null, children }: { page: SidePage; label: string; mark?: SideMark; children?: ReactNode }): JSX.Element {
  const side = useSide(page);
  const words = sideToggleWords(side.shown);
  const [fitsRef, fits] = useFits();
  const { ref, on, hide, tip } = useToggleTip(
    <>
      {words}
      <span className="block text-muted">{label}</span>
    </>,
    "side-edge-tip",
    toTheLeft,
  );
  return (
    <div className="group/edge flex w-10 shrink-0 flex-col items-center gap-3 overflow-hidden rounded-card bg-surface py-2 shadow-card" data-testid="side-edge" data-page={page}>
      <button
        ref={ref}
        type="button"
        data-side-toggle={page}
        {...on}
        onClick={() => {
          hide();
          // Wide, a press shows the column again and its own toggle takes
          // over; narrow, it floats the column, which takes focus.
          const swaps = !side.narrow;
          toggleSide(page);
          if (swaps) focusToggleLater(page);
        }}
        aria-expanded={side.shown}
        aria-controls={SIDE_PANEL_ID(page)}
        aria-label={`${words}: ${label}${mark ? `, ${MARK_WORDS[mark].toLowerCase()}` : ""}`}
        aria-keyshortcuts={KEYS_ARIA}
        data-testid="side-edge-toggle"
        className={
          "group/edgebtn flex w-9 flex-col items-center gap-0.5 rounded-lg px-1 py-1.5 outline-none transition-colors hover:bg-surface-2 hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60 group-hover/edge:bg-surface-2 group-hover/edge:text-ink " +
          (side.shown ? "text-ink-2" : "text-muted")
        }
      >
        <IconSidePanel open={side.shown} />
        {/* The visible way back, on hover and keyboard focus (its room kept, so nothing moves). */}
        <span aria-hidden="true" className="invisible text-label leading-none group-hover/edge:visible group-focus-visible/edgebtn:visible" data-testid="side-edge-word">
          {side.shown ? "Hide" : "Show"}
        </span>
      </button>
      {tip}
      {mark && <span aria-hidden="true" className={"size-2 shrink-0 rounded-full " + (mark === "danger" ? "bg-danger" : "bg-warning")} title={MARK_WORDS[mark]} data-testid="side-edge-mark" data-mark={mark} />}
      {children}
      {/* Decoration for the eye (the toggle names it for assistive tech and
          in its tip). Where the whole name can't fit (a short window,
          large text) it gives way, never cut: the edge is the icon alone. */}
      <span ref={fitsRef} aria-hidden="true" className={"min-h-0 flex-1 overflow-hidden text-label whitespace-nowrap text-muted [writing-mode:vertical-rl] " + (fits ? "" : "invisible")} data-testid="side-edge-label" data-fits={fits ? "true" : "false"}>
        {label}
      </span>
    </div>
  );
}

/** Whether a box's text fits its room (followed as it resizes). */
function useFits(): [(el: HTMLElement | null) => void, boolean] {
  const [el, setEl] = useState<HTMLElement | null>(null);
  const [ok, setOk] = useState(true);
  useEffect(() => {
    if (!el) return undefined;
    const check = () => setOk(el.scrollHeight <= el.clientHeight + 1);
    check();
    if (typeof ResizeObserver === "undefined") return undefined;
    const watch = new ResizeObserver(check);
    watch.observe(el);
    return () => watch.disconnect();
  }, [el]);
  return [setEl, ok];
}

/** The column floated over a narrow page: its name and ×, then the
 * column; Esc, a press outside or × dismisses it, focus going back to the
 * control that opened it. `bare`: the child brings its own width and look
 * (a pool's inspector). */
export function SideFloat({ page, label, children, className = "", bare = false }: { page: SidePage; label: string; children: ReactNode; className?: string; bare?: boolean }): JSX.Element {
  const box = useRef<HTMLElement | null>(null);
  useEffect(() => {
    const opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    box.current?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !event.defaultPrevented) {
        event.preventDefault();
        dismissSide(page);
      }
    };
    const onDown = (event: PointerEvent) => {
      const target = event.target;
      if (!(target instanceof Node) || box.current?.contains(target)) return;
      if (target instanceof Element && target.closest(`[aria-controls='${SIDE_PANEL_ID(page)}']`)) return;
      dismissSide(page);
    };
    window.addEventListener("keydown", onKey);
    document.addEventListener("pointerdown", onDown, true);
    return () => {
      window.removeEventListener("keydown", onKey);
      document.removeEventListener("pointerdown", onDown, true);
      if (opener?.isConnected) opener.focus();
    };
  }, [page]);
  return (
    <section
      ref={box}
      id={SIDE_PANEL_ID(page)}
      aria-label={label}
      tabIndex={-1}
      className={
        "absolute top-0 bottom-0 z-10 flex max-w-[calc(100%-64px)] flex-col overflow-y-auto rounded-card outline-none " +
        (bare ? "bg-surface " : "w-[340px] gap-4 bg-canvas p-3 ") +
        " shadow-[0_18px_48px_-12px_rgba(14,18,25,.28),0_2px_6px_rgba(14,18,25,.10)] inset-ring-1 inset-ring-hairline/60 [[data-theme=dark]_&]:bg-canvas-hi [[data-theme=dark]_&]:shadow-[0_18px_48px_-12px_rgba(0,0,0,.6),0_2px_6px_rgba(0,0,0,.35)] " +
        className
      }
      data-testid="side-float"
      data-side-panel={page}
      data-page={page}
    >
      <div className={"flex shrink-0 items-center justify-between " + (bare ? "px-4 pt-2 pb-1" : "px-2 pt-1")}>
        <h3 className="text-label font-semibold text-section-label">{label}</h3>
        <button
          type="button"
          onClick={() => dismissSide(page)}
          aria-label={`Close ${label}`}
          title="Close (Esc)"
          className="rounded-lg p-1 text-muted outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60"
          data-testid="side-float-close"
        >
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
            <path d="M6 6l12 12M18 6 6 18" />
          </svg>
        </button>
      </div>
      {children}
    </section>
  );
}

/**
 * R1/R2: a page with a side column measures its own width (a callback ref:
 * the box is a new element when the layout changes), says whether it is
 * too narrow for the column (under `from`), and counts itself present.
 * 0 (not laid out: a test's DOM, a hidden tab) keeps the wide layout.
 * `drawn` false: the page shows no column now (no toggle for it).
 */
export function useSideColumn(page: SidePage, from: number, drawn = true): [(el: HTMLElement | null) => void, SideNow] {
  const [el, setEl] = useState<HTMLElement | null>(null);
  const [width, setWidth] = useState<number | null>(null);
  // Not drawn (a session page folded to its header, ⌘⇧I): no toggle.
  useEffect(() => (drawn ? sidePresent(page) : undefined), [page, drawn]);
  useEffect(() => {
    if (!el) return undefined;
    const measure = () => setWidth(el.clientWidth || null);
    measure();
    if (typeof ResizeObserver === "undefined") return undefined;
    const watch = new ResizeObserver(measure);
    watch.observe(el);
    return () => watch.disconnect();
  }, [el]);
  const narrow = width !== null && width < from;
  useEffect(() => setSideNarrow(page, narrow), [page, narrow]);
  return [setEl, useSide(page)];
}
