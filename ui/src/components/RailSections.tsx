/**
 * AJ-E2103 — the rail's order, before the new rail (AJ-E2104): what needs
 * you first, then what is open now, then one line for the rest, "Also:
 * n ended today · n inactive · n background · History ›", each part
 * turning its view on. Nothing hidden is silent: a view that is off
 * leaves its count on that line.
 */
import { Fragment, useState, type JSX, type ReactNode } from "react";
import { ConversationRow, asksYou, railSlice, type OutsideScope } from "./OutsideConversations";
import { useActionHost } from "./ItemMenu";
import { outside, useConversations } from "../lib/conversations";
import type { ConversationInfo } from "../lib/ipc/conversations";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { RowGroup } from "../lib/railview";
import { useRailNeeds } from "../lib/rail-sign-ins"; // 0.5.1 F27: a sign-in once in the rail
import { useNoticeActions } from "../lib/notice-actions";
import { RailNoticeRow } from "./RailNoticeRow";
import { itemsOf, needsYou } from "../lib/rail-items";
import { brokenOf, counted, highest, itemLevel, noticeLevel } from "../lib/attention";
import { useSeen } from "../lib/seen";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import { FloodHead, SectionHead, ToReviewCaption } from "./PlaceBoardParts";
import { NeedRow } from "./PlaceRows";
import { SELECTED } from "./controls/selected";
import { floodedLines, loudLines } from "../lib/needs-order";
import { useMessageAbout } from "../lib/ipc/messages";
import { RAIL_NEEDS_PLACE, keptShape, useKeepShape } from "../lib/needs-place";
import { LoadingState } from "./LoadingState";

const ENDED = new Set(["finished", "stopped", "failed", "handed_over"]);

/** The default view's order for AI Juggler's own sessions: what needs
 * you (a snoozed one waits in its project, as before), what is open (the
 * rest, under their projects), and what ended today (behind "Also:"; an
 * older one is in History). A pinned session stays where the user put it. */
export interface RailOrder {
  needs: InstanceInfo[];
  endedToday: InstanceInfo[];
  /** The rows of a project's group that show under Open now. */
  shown: (rows: InstanceInfo[]) => InstanceInfo[];
}

export function railOrder(sorted: InstanceInfo[], isNeed: (row: InstanceInfo) => boolean, now: number): RailOrder {
  // D-49: in Needs you as the backend says (a snoozed one waits in its project).
  const needs = sorted.filter(isNeed);
  const folded = (row: InstanceInfo) => ENDED.has(row.status) && !row.pinned && !needs.includes(row);
  const since = startOfDay(now);
  return {
    needs,
    endedToday: sorted.filter((row) => folded(row) && (row.last_activity_ms ?? row.started_at_ms ?? 0) >= since),
    shown: (rows) => rows.filter((row) => !needs.includes(row) && !folded(row)),
  };
}

/** Open now's groups: a project shows while something of it is open
 * (its header still sums up all its sessions), and a pinned one stays
 * where the user put it (AJ-E1502). */
export function openGroups(order: RailOrder | null, groups: RowGroup[], all: ConversationInfo[], scope: OutsideScope, pinned: ReadonlySet<string> = new Set()): RowGroup[] {
  if (!order) return groups;
  return groups.filter((group) => pinned.has(group.id) || order.shown(group.rows).length > 0 || railSlice(all, group.id, scope).shown.length > 0);
}

export type AlsoView = "ended" | "inactive" | "background";
const VIEWS: AlsoView[] = ["ended", "inactive", "background"];
const WORDS: Record<AlsoView, string> = { ended: "ended today", inactive: "inactive", background: "background" };
const TITLES: Record<AlsoView, string> = { ended: "Ended today", inactive: "Inactive", background: "Background" };

/** The start of `now`'s day, local time. */
function startOfDay(now: number): number {
  const day = new Date(now);
  day.setHours(0, 0, 0, 0);
  return day.getTime();
}

/** What each part of the "Also:" line holds, of the sessions AI Juggler
 * didn't start: ended today; in an app's sidebar with no process on it;
 * open but headless. */
export function alsoParts(all: ConversationInfo[], now: number): Record<AlsoView, ConversationInfo[]> {
  const mine = outside(all);
  const since = startOfDay(now);
  return {
    ended: mine.filter((c) => !c.live && !c.inactive && (c.last_activity_ms ?? 0) >= since),
    inactive: mine.filter((c) => !c.live && c.inactive),
    background: mine.filter((c) => c.live && c.background),
  };
}

/** A section's label; with `onToggle`, a click folds the section in
 * place and unfolds it (Needs you, Open now). */
function SectionLabel({ children, testId, open, onToggle }: { children: ReactNode; testId?: string; open?: boolean; onToggle?: () => void }): JSX.Element {
  const words = "text-meta font-semibold text-muted";
  if (!onToggle) {
    return (
      <p className={"px-3 pb-0.5 pt-1.5 " + words} data-testid={testId}>
        {children}
      </p>
    );
  }
  return (
    <h3 className="px-1 pt-1" data-testid={testId}>
      <button type="button" aria-expanded={open} data-testid="rail-section-fold" onClick={onToggle} className={"flex min-h-6 w-full items-center gap-1 rounded-md px-2 text-left outline-none hover:bg-surface/60 focus-visible:ring-1 focus-visible:ring-accent/60 " + words}>
        {children}
        <svg aria-hidden="true" width="10" height="10" viewBox="0 0 10 10" className={"ml-auto shrink-0 text-muted transition-transform motion-reduce:transition-none " + (open ? "rotate-90" : "")}>
          <path d="M3.5 2 L7 5 L3.5 8" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
      </button>
    </h3>
  );
}

/** The fold key of the Project lens's Open now (kept with the groups'). */
export const OPEN_NOW = "rail-open-now";

/** "Open now", above the projects' open sessions: folds them in place.
 * D-117: every lens's section head is the one calm head. */
export function OpenNowLabel({ open, onToggle }: { open: boolean; onToggle: () => void }): JSX.Element {
  return <SectionHead id="open" open={open} onToggle={onToggle} />;
}

interface RowProps {
  selectedId: string | null;
  density: "comfortable" | "compact";
  now: number;
}

function Rows({ rows, selectedId, density, now }: RowProps & { rows: ConversationInfo[] }): JSX.Element {
  const host = useActionHost();
  return (
    <>
      {rows.map((conversation) => (
        <ConversationRow
          key={`${conversation.account_id}/${conversation.id}`}
          conversation={conversation}
          selected={selectedId === conversation.id}
          density={density}
          now={now}
          onOpen={(c) => host.openConversation?.(c)}
        />
      ))}
    </>
  );
}

/** Needs you: AI Juggler's sessions that need you and the ones other
 * apps say ask you, in one order (the kind of need, then the one waiting
 * longest: the App grouping's), then the rest the bell counts (a sign-in, a cap, an agent's message; AJ-E3104: the same
 * number as the bell's, in every lens). Past five, grouped by kind
 * (AJ-E3602 R5, `floodedLines`). D-117: the App
 * lens's section, from its parts — the calm head counts L2 and L3 (its
 * level's glyph, its words), its rows are Needs you rows (NeedRow), and
 * the notes (L1) come last under "To review", uncounted. */
export function NeedsYouSection({ rows, sessions, projects, onSelect, ...props }: RowProps & { rows: InstanceInfo[]; sessions: InstanceInfo[]; projects: ProjectInfo[]; onSelect: (id: string) => void }): JSX.Element | null {
  const { all } = useConversations();
  const { needOf, rows: needs, known, held } = useRailNeeds();
  const seen = useSeen();
  const actions = useNoticeActions(sessions);
  const about = useMessageAbout(); // D-118: an agent's message, subject first
  const [open, setOpen] = useState(true);
  const asking = outside(all).filter((c) => asksYou(c) && needOf.has(`c:${c.account_id}/${c.id}`));
  const others = needs.filter((row) => !needOf.has(row.subject));
  // One order with the other groupings' (AJ-E2802 R7): by the kind of
  // need, then the one waiting longest; AI Juggler's and other apps'
  // sessions together.
  const items = needsYou(itemsOf({ sessions: rows, conversations: asking, projects, seen, needOf }));
  const loud = items.filter((item) => counted(itemLevel(item)));
  const loudRest = others.filter((notice) => counted(noticeLevel(notice)));
  const notes = items.filter((item) => !counted(itemLevel(item)));
  const notesRest = others.filter((notice) => !counted(noticeLevel(notice)));
  const loudHeld = held; // 0.5.1 F34: a sign-in its Sign-ins entry shows: counted here, not listed
  // AJ-E1551 (D-103.6's rule, as Home's Needs you): until the needs are
  // known the section holds the place it had last time, so the same needs
  // arriving push nothing below; none last time, no place.
  const box = useKeepShape<HTMLElement>(RAIL_NEEDS_PLACE, known, items.length + others.length + loudHeld.length);
  if (!known) {
    const kept = keptShape(RAIL_NEEDS_PLACE);
    if (kept && kept.rows > 0 && kept.height > 0) {
      const skeleton = <span className="mb-1 block rounded-lg bg-skeleton motion-safe:animate-pulse" style={{ height: kept.height }} />;
      return (
        <LoadingState state="loading" what="what needs you" skeleton={skeleton} empty={null} onRetry={() => undefined}>
          {null}
        </LoadingState>
      );
    }
  }
  if (items.length + others.length + loudHeld.length === 0) return null;
  const count = loud.length + loudRest.length + loudHeld.length;
  const level = highest([...loud.map(itemLevel), ...loudRest.map(noticeLevel), ...loudHeld.map(noticeLevel)]);
  const broken = [...brokenOf(loud, itemLevel, (item) => item.need), ...brokenOf(loudRest, noticeLevel, (notice) => notice.kind)];
  const needRow = (item: (typeof items)[number]) => (
    <NeedRow key={item.key} item={item} selected={props.selectedId === (item.session?.id ?? item.conversation?.id)} onSelect={onSelect} now={props.now} compact={props.density === "compact"} />
  );
  const noticeRow = (notice: (typeof others)[number]) => <RailNoticeRow key={notice.subject} notice={notice} now={props.now} onOpen={actions.primary} canHandOver={actions.canHandOver(notice)} about={about.get(notice.subject ?? "")} />;
  return (
    <section ref={box} aria-label="Needs you" data-testid="rail-needs-you" className="mb-1 flex flex-col gap-0.5">
      <SectionHead id="needs" testId={null} count={count} level={level} broken={broken} open={open} onToggle={() => setOpen((now) => !now)} />
      {open && (
        <>
          {/* D-118's mock: one order with Home's (the louder, then the one waiting longest). */}
          {/* AJ-E3602 R5: past five, what waits grouped by kind, what broke on top. */}
          {floodedLines(loudLines(loud, loudRest), count).map((line) => (line.kind === "need" ? needRow(line.item) : line.kind === "notice" ? noticeRow(line.notice) : line.kind === "flood-head" ? <FloodHead key={`flood:${line.group}`} words={line.words} /> : null))}
          {notes.length + notesRest.length > 0 && <ToReviewCaption />}
          {notes.map(needRow)}
          {notesRest.map(noticeRow)}
        </>
      )}
    </section>
  );
}

/** The "Also:" line, and the views it turns on; `ended` and `renderRow`
 * are AI Juggler's own sessions that ended today. */
export function AlsoLine({ ended, renderRow, ...props }: RowProps & { ended: InstanceInfo[]; renderRow: (row: InstanceInfo) => ReactNode }): JSX.Element {
  const { all } = useConversations();
  const [shown, setShown] = useState<ReadonlySet<AlsoView>>(new Set());
  const parts = alsoParts(all, props.now);
  const count = (view: AlsoView) => parts[view].length + (view === "ended" ? ended.length : 0);
  const toggle = (view: AlsoView) =>
    setShown((current) => {
      const next = new Set(current);
      if (next.has(view)) next.delete(view);
      else next.add(view);
      return next;
    });
  const link = "rounded px-0.5 outline-none hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60";
  return (
    <div className="mt-1 flex flex-col gap-0.5" data-testid="rail-also">
      <p className="flex flex-wrap items-center gap-x-1 px-3 py-1 text-label text-muted">
        <span>Also:</span>
        {VIEWS.filter((view) => count(view) > 0).map((view) => (
          <Fragment key={view}>
            <button type="button" aria-pressed={shown.has(view)} data-testid={`rail-also-${view}`} onClick={() => toggle(view)} className={link + (shown.has(view) ? " " + SELECTED : "")}>
              {count(view)} {WORDS[view]}
            </button>
            <span aria-hidden="true">·</span>
          </Fragment>
        ))}
        <button type="button" data-testid="rail-also-history" className={link} onClick={() => window.dispatchEvent(new CustomEvent("aij:open-screen", { detail: { id: "history" } }))}>
          History ›
        </button>
      </p>
      {VIEWS.filter((view) => shown.has(view) && count(view) > 0).map((view) => (
        <section key={view} aria-label={TITLES[view]} data-testid={`rail-also-view-${view}`} className="flex flex-col gap-0.5">
          <SectionLabel open onToggle={() => toggle(view)}>{TITLES[view]}</SectionLabel>
          {view === "ended" && ended.map(renderRow)}
          <Rows rows={parts[view]} {...props} />
        </section>
      ))}
    </div>
  );
}
