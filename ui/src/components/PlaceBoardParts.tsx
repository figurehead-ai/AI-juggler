/**
 * AJ-E2104 — the rail by place's smaller parts: a section's head (Needs
 * you, Open now with its order menu, D-47), the fold chevron and the
 * "Also:" line. `PlaceBoard` draws the list with them.
 */
import { Fragment, type JSX, type ReactNode } from "react";
import { flushSync } from "react-dom";
import { moveLine } from "../lib/roving";
import { IconAlert, IconPin } from "./icons";
import { IconHistory, IconWindow } from "./icons-places";
import { IconPlus } from "./icons-actions";
import type { HiddenApp } from "../lib/shown-apps";
import type { AlsoCounts, Line, OffRail, SectionId } from "../lib/rail-lines";
import { isSearching, parseQuery, showInRail, useRailView, type ShowKey } from "../lib/rail-view";
import { searchHistory } from "../lib/nav";
import { levelCountWords, type AttentionLevel } from "../lib/attention";
import { SELECTED } from "./controls/selected";

const SECTION: Record<SectionId, { label: string; tone: string; Icon: typeof IconAlert; testId: string }> = {
  needs: { label: "Needs you", tone: "text-warning", Icon: IconAlert, testId: "rail-needs-you" },
  open: { label: "Open now", tone: "text-live", Icon: IconWindow, testId: "rail-open-now" },
  // D-100: apps found running that you haven't added (Add), then D-64:
  // your apps that aren't running.
  offered: { label: "Running, not added", tone: "text-ink-2", Icon: IconPlus, testId: "rail-running-not-added" },
  idle: { label: "Inactive apps", tone: "text-ink-2", Icon: IconHistory, testId: "rail-inactive-apps" },
  // 0.4.4: by Account, the ones with nothing open but a pinned session.
  pinned: { label: "Pinned", tone: "text-ink-2", Icon: IconPin, testId: "rail-pinned" },
};

/** A fold chevron, as the Project lens's (FoldButton). D-117: muted at
 * rest (faint), never hidden; ink when its control is hovered or focused
 * (`group/fold`). */
export function Chevron({ open }: { open: boolean }): JSX.Element {
  return (
    <svg aria-hidden="true" width="10" height="10" viewBox="0 0 10 10" data-testid="fold-chevron" className={"ml-auto shrink-0 text-faint transition-transform group-hover/fold:text-ink group-focus-visible/fold:text-ink motion-reduce:transition-none " + (open ? "rotate-90" : "")}>
      <path d="M3.5 2 L7 5 L3.5 8" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

/** A link line under a place ("+3 quiet", "Last 3 inactive" with its
 * chevron, "Show 4 more"). */
export function RailLink({ onClick, testId, expanded, children }: { onClick: () => void; testId: string; expanded?: boolean; children: ReactNode }): JSX.Element {
  return (
    // D-117: a link in the rail is ink-2 (the accent is for actions and
    // focus), underlined on hover.
    <button type="button" aria-expanded={expanded} onClick={onClick} data-rail-nav={expanded === undefined ? undefined : true} data-testid={testId} className="group/fold ml-3 flex h-[24px] items-center gap-1 rounded-md px-2.5 text-label text-ink-2 outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60">
      {children}
      {expanded !== undefined && <Chevron open={expanded} />}
    </button>
  );
}

/** D-103.1: "Recent", muted, over the last ones of an App with nothing
 * open (persona D6: "nothing open" above three rows read as a
 * contradiction). Words only, never a stop on the keys' path; it starts
 * where the rows' link under them does. */
export function RailCaption({ children }: { children: string }): JSX.Element {
  return (
    <p className="ml-3 flex h-[22px] items-end px-2.5 text-label font-medium text-muted" data-testid="rail-recent-caption">
      {children}
    </p>
  );
}

/** D-117: "To review", faint, over Needs you's notes (done, review it;
 * low room nothing live is on): listed last, never counted. Words only,
 * never a stop on the keys' path. */
export function ToReviewCaption(): JSX.Element {
  return (
    <p className="flex h-[22px] items-end px-2 text-label text-faint" data-testid="rail-to-review">
      To review
    </p>
  );
}

/** AJ-E3602 R5 (D-117 rule 5): past five needs, a kind's head over its
 * rows ("4 ask you"): the level's amber mark on the head, its words in
 * calm ink, as the rows under it keep their own marks. Words only, never
 * a stop on the keys' path (as To review). */
export function FloodHead({ words }: { words: string }): JSX.Element {
  return (
    <p className="flex h-[24px] items-center gap-1.5 px-2 pt-1 text-label font-semibold text-ink-2" data-testid="rail-flood-head">
      <span aria-hidden="true" className="level-mark" data-level={2} />
      {words}
    </p>
  );
}

/** A section's head: a click folds it in place, and unfolds it. D-117:
 * every head is the same calm label (`section-label`: the section tone,
 * capitals); on Needs you the count carries the level (amber ⚠ n at L2,
 * red ✕ n at L3) and none shows when only notes are listed. The glyph is
 * decoration: its name says the level in words, its visible words first
 * (WCAG 2.5.3): "Needs you 5, 2 stopped with an error, 3 wait on you"
 * (`broken`: each L3 thing's word). */
export function SectionHead({ id, count, level = 0, broken = [], open, onToggle, extra, summary, testId = SECTION[id].testId }: { id: SectionId; count?: number; level?: AttentionLevel; broken?: readonly string[]; open: boolean; onToggle: () => void; extra?: ReactNode; testId?: string | null; /** AJ-E1554 R5: folded, what it holds ("10 apps · 48 sessions") in place of its count. */ summary?: string }): JSX.Element {
  const { label, tone, Icon } = SECTION[id];
  const needs = id === "needs";
  const countTone = needs ? (level === 3 ? "text-danger" : level === 2 ? "text-warning" : "text-muted") : "text-muted";
  return (
    <div className="@container relative flex h-[30px] items-end px-0.5">
      <h3 className={"section-label flex min-w-0 flex-1"} data-section={id} data-classic-tone={tone} data-testid={testId ?? undefined} data-level={needs ? level : undefined}>
        <button type="button" aria-expanded={open} aria-label={needs && count !== undefined && count > 0 ? `${label} ${levelCountWords(count, broken)}` : undefined} data-rail-nav data-testid="rail-section-fold" onClick={onToggle} className="group/fold flex min-h-6 w-full items-center gap-1.5 rounded-md px-1.5 outline-none hover:bg-surface/60 focus-visible:ring-1 focus-visible:ring-accent/60">
          {/* The old look's icon (attention-classic.css shows it). */}
          <Icon width={13} height={13} aria-hidden="true" className="section-icon" />
          {/* On Needs you, a space after its label: the visible words read
              "Needs you 5", as its name begins (axe's label-in-name, WCAG
              2.5.3). */}
          {/* 0.5.1 F22: one line; the label gives way (its full words on
              hover), never the count or summary ("5 apps · 16 sessi…"). */}
          <span className="min-w-0 truncate" title={label} data-testid="section-label-words">
            {label}
          </span>
          {needs && " "}
          {summary !== undefined && (
            <span className="shrink-0 whitespace-nowrap font-normal normal-case tracking-normal tabular-nums text-muted" data-testid="section-summary">
              {summary}
            </span>
          )}
          {summary === undefined && count !== undefined && (!needs || count > 0) && (
            // The level's glyph (⚠ at L2, ✕ at L3) is drawn by
            // `.level-glyph` before the number: decoration, hidden; on
            // Needs you the button's name says the count in words (the
            // heading takes its name from it).
            <span className={"level-count inline-flex shrink-0 items-center gap-1 whitespace-nowrap font-semibold normal-case tracking-normal tabular-nums " + countTone} data-level={needs ? level : undefined} data-testid="section-count">
              {needs && level >= 2 && <span aria-hidden="true" className="level-glyph" data-level={level} />}
              {count}
            </span>
          )}
          <Chevron open={open} />
        </button>
      </h3>
      {/* D-47: Open now's order menu, on its head, before the fold chevron
          (which stays at the end, as Needs you's does). */}
      {extra && <div className="absolute bottom-0 right-7 flex h-6 max-w-[55%] items-center">{extra}</div>}
    </div>
  );
}

const ALSO: { key: keyof AlsoCounts; show: ShowKey; words: string }[] = [
  { key: "ended", show: "ended", words: "ended today" },
  { key: "inactive", show: "inactive", words: "inactive" },
  { key: "background", show: "background", words: "background" },
];

/** "Also: n ended today · n inactive · n background · History ›": each
 * part turns its view on (and off). */
export function AlsoLine({ also, hidden, offRail = [], openApp }: { also: AlsoCounts; hidden: HiddenApp[]; offRail?: OffRail[]; openApp?: (key: string) => void }): JSX.Element {
  const view = useRailView();
  // 24 px targets (WCAG 2.5.8), the line wrapping when it must.
  const link = "inline-flex min-h-6 items-center rounded px-0.5 outline-none hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60";
  return (
    <p className="flex min-h-[36px] flex-wrap items-center gap-x-1 px-2 pt-2 text-label text-muted" data-testid="rail-also">
      <span>Also:</span>
      {ALSO.filter((part) => also[part.key] > 0).map((part) => (
        <Fragment key={part.key}>
          <button type="button" aria-pressed={view.show[part.show]} data-testid={`rail-also-${part.key}`} onClick={() => showInRail(part.show, !view.show[part.show])} className={link + (view.show[part.show] ? " " + SELECTED : "")}>
            {also[part.key]} {part.words}
          </button>
          <span aria-hidden="true">·</span>
        </Fragment>
      ))}
      {hidden.map((part) => (
        <Fragment key={part.app}>
          <button type="button" data-testid="rail-also-hidden" className={link} title="Settings › Desktop apps" onClick={() => window.dispatchEvent(new CustomEvent("aij:open-screen", { detail: { id: "settings" } }))}>
            {part.count} in {part.app} hidden · Settings
          </button>
          <span aria-hidden="true">·</span>
        </Fragment>
      ))}
      {/* AJ-E3204: an App kept off the rail by its own Settings, and the way back. */}
      {offRail.map((part) => (
        <Fragment key={part.key}>
          <button type="button" data-testid="rail-also-off" className={link} title={`${part.name} isn't shown in the rail: open its Settings`} onClick={() => openApp?.(part.key)}>
            {part.short} off the rail{part.open > 0 ? ` (${part.open} ${part.open === 1 ? "session" : "sessions"})` : ""}
          </button>
          <span aria-hidden="true">·</span>
        </Fragment>
      ))}
      <button type="button" data-testid="rail-also-history" className={link} onClick={() => window.dispatchEvent(new CustomEvent("aij:open-screen", { detail: { id: "history" } }))}>
        History ›
      </button>
    </p>
  );
}

/** A rail search that finds nothing (persona D3 on rc33: "login" left
 * only the Also line, with no word of why): says so, and offers History's
 * search, which reaches every ended session and what was said in them.
 * `words` is what was typed; History is searched for `text`, the plain
 * words (an `is:` or `app:` is the rail's own). */
export function RailNoMatch({ words, text, children }: { words: string; text: string; children?: ReactNode }): JSX.Element {
  return (
    <div className="flex flex-col items-start gap-1.5 px-3 py-4" data-testid="rail-no-match">
      <p className="text-label font-medium text-ink">{words ? <>No open or recent session matches “{words}”</> : "No sessions match the filters"}</p>
      {text !== "" && (
        // D-117 (R23): a link in the rail is ink-2, underlined on hover;
        // the accent is for focus.
        <button
          type="button"
          onClick={() => searchHistory(text)}
          className="-mx-1 rounded-md px-1 text-left text-label text-ink-2 outline-none hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60"
          data-testid="rail-no-match-history"
        >
          Search all history for “{text}” ›
        </button>
      )}
      {children}
    </div>
  );
}

/** The lines that draw no session: all a search that matched nothing leaves. */
const NOT_A_MATCH: ReadonlySet<Line["kind"]> = new Set(["section", "label", "also"]);

/** The rail by place's `RailNoMatch`: drawn when `query` searches and
 * left no session among `lines` (only heads and the Also line), while
 * there is `anything` to find. */
export function RailSearchFoundNothing({ query, anything, lines }: { query: string; anything: boolean; lines: readonly Line[] }): JSX.Element | null {
  const parsed = parseQuery(query);
  if (!anything || !isSearching(parsed) || lines.some((line) => !NOT_A_MATCH.has(line.kind))) return null;
  return <RailNoMatch words={query.trim()} text={parsed.text} />;
}

/** The nearest box that scrolls `element` (the list's, wherever the rail
 * puts its scrolling). */
/** ↑/↓ past the first or last line drawn of a windowed list: the list
 * scrolls a row, is drawn there at once, and focus moves on. The scroll's
 * own event waits for a frame; keys pressed before it scrolled the list
 * away from the focus, and it was lost (0.4.1). */
export function stepPastEdge(list: HTMLElement, box: HTMLElement, step: 1 | -1, row: number, redraw: () => void): void {
  box.scrollTop += step * row;
  flushSync(redraw);
  moveLine(list, step);
}

export function scrollerOf(element: HTMLElement): HTMLElement | null {
  for (let at = element.parentElement; at; at = at.parentElement) {
    if (at.scrollHeight > at.clientHeight && /auto|scroll/.test(getComputedStyle(at).overflowY)) return at;
  }
  return null;
}

