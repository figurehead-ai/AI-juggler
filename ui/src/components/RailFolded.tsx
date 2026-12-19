/**
 * The rail folded to icons (⌘B, and by itself below the narrow width): the
 * glance (§1.4 L1). The 0.2 walk (F2) found it saying "All clear" while
 * the bell said four things needed you, with no session in it: it only
 * knew AI Juggler's own sessions, and counted their needs itself.
 *
 * Now it reads what the full rail reads:
 * - **Needs you**: the backend's one count (D-49), the bell's and the
 *   badge's, a sign-in or This Mac included; its button opens Home, where
 *   each one is listed with its next step.
 * - **Open now**: every open session, AI Juggler's and the ones other apps
 *   run, by place in Open now's order (D-47), each as its app's icon with
 *   the profile's dot (D-38) and one more mark: its state's dot, or when it
 *   needs you its level's small mark at the corner (D-117 with AJ-E3603:
 *   an amber dot at L2, a red ✕ at L3, never a filled badge). Its name
 *   says the state first, then the
 *   title and where it runs. A session that waits on you or broke (L2/L3)
 *   is there open or not: one that stopped with an error has ended, and the
 *   count's red ✕ named it while no icon did (CI run 43768776781's
 *   69-rail-narrow capture).
 * - **All clear** only when nothing needs you, nothing is open and the
 *   computer is calm (`RailCalm`); while the sessions still load, round
 *   placeholders stand in, never a false "All clear" (AJ-E1503 Req.4, as
 *   the full rail's rows do; the 0.2.0 re-render found it).
 * - **Group and View** (0.3 re-render): the grouping switch and the View
 *   menu live in the list, so the folded column keeps one visible door to
 *   them, View's own icon, which shows the list (⌘B does the same).
 */
import { useId, useMemo, useRef, type JSX } from "react";
import { PlaceMark, ProfileBadge } from "./PlaceMarks";
import { AppIconTile } from "./AppIcon";
import { appOfTool } from "../lib/app-of";
import { IconView } from "./icons-places";
import { providerDisplayName } from "../lib/providers";
import { RailCalm } from "./RailCalm";
import { useActionHost } from "./ItemMenu";
import { usePrimary, whereWords } from "./PlaceRows";
import { ariaSummary } from "./row-details";
import { useBackendNeeds } from "../lib/needs-you";
import { useRoving } from "../lib/roving";
import { useRailFoldKeys } from "./rail-fold-keys";
import { useKeys } from "../lib/use-keys";
import { useShownConversations } from "../lib/shown-apps";
import { useSeen } from "../lib/seen";
import { useOffRail } from "../lib/rail-shown";
import { useKnownPlaces } from "../lib/places";
import { useRailOrder } from "../lib/rail-order-store";
import { arrangeGroups, rankOf, sortRows } from "../lib/rail-order";
import { groupItems } from "../lib/rail-places";
import { STATE_TONE, itemsOf, needWord, openNow, type RailItem } from "../lib/rail-items";
import { appTone, brokenOf, brokenParts, counted, hasStateMark, highest, itemLevel, levelTone, noticeLevel } from "../lib/attention";
import { isSnoozed, type SnoozeState } from "../lib/railview";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import { SELECTED_FILL } from "./controls/selected";
import { TipButton } from "./NameTip";
import { besideTop, keyboardFocus, useTip } from "./WhyTip";
import { Bone } from "./skeleton";

/** "4 things need you", as the bell says it. */
export function needsYouWords(count: number): string {
  return `${count} ${count === 1 ? "thing needs" : "things need"} you`;
}

/** What the folded column shows: what is open, and what waits on you or
 * broke (L2/L3, `counted`), open or not; a note (L1) only while open. */
export function foldedShows(item: RailItem): boolean {
  return openNow(item) || counted(itemLevel(item));
}

/** The folded items in Open now's order: places as arranged, rows in them
 * as arranged (pins first), Latest activity's rows by when they started
 * (the folded column holds still). */
export function foldedOrder(items: RailItem[], mode: "yours" | "latest" | "name", places: readonly string[], rows: readonly string[]): RailItem[] {
  const rank = rankOf(rows);
  return arrangeGroups(groupItems(items.filter(foldedShows), "place"), mode, places).flatMap((group) => sortRows(group.items, mode === "name" ? "name" : "yours", rank));
}

export function FoldedRail({
  sessions,
  projects = [],
  snooze = {},
  now = Date.now(),
  selectedId,
  onSelect,
  loading = false,
  onShowList,
}: {
  sessions: InstanceInfo[];
  projects?: ProjectInfo[];
  snooze?: SnoozeState;
  now?: number;
  selectedId: string | null;
  onSelect: (id: string) => void;
  /** The sessions haven't loaded yet. */
  loading?: boolean;
  /** Shows the list, where its grouping switch and View are. */
  onShowList?: () => void;
}): JSX.Element {
  const keys = useKeys("toggle-rail");
  const needs = useBackendNeeds();
  const { conversations } = useShownConversations();
  const seen = useSeen();
  const order = useRailOrder();
  const host = useActionHost();
  const pins = useMemo(() => new Set(order.pins), [order.pins]);
  const items = useMemo(
    () => itemsOf({ sessions, conversations, projects, seen, snoozed: (row) => isSnoozed(row, snooze, now), pins, needOf: needs.needOf }),
    [sessions, conversations, projects, seen, snooze, now, pins, needs.needOf],
  );
  // AJ-E3204: an App kept off the rail leaves the icons too, but for what needs you.
  const { offRail } = useOffRail(useKnownPlaces());
  const open = foldedOrder(items, order.mode, order.groups.place, order.rows).filter((item) => item.need !== null || !offRail(item.place.key));
  const count = needs.count;
  // D-117: the count takes its highest level (amber ⚠ n, red ✕ n), never
  // a fill; what broke is said in its name.
  const level = highest(needs.rows.map(noticeLevel).filter(counted));
  const broken = brokenOf(needs.rows, noticeLevel, (row) => row.kind);
  // F11: one stop on the Tab path; ↑↓ move through the icons, ← → fold a group (AJ-E3603).
  const root = useRef<HTMLDivElement | null>(null);
  useRoving(root);
  useRailFoldKeys(root);
  return (
    <div ref={root} className="flex flex-col items-center gap-1 pt-1" data-testid="rail-folded">
      {onShowList && (
        <TipButton
          data-rail-nav
          data-testid="rail-folded-show-list"
          onClick={onShowList}
          aria-label="Group and View: show the list"
          aria-keyshortcuts={keys.aria}
          // F61: its name drawn on hover and keyboard focus, never a title.
          tip={`Group and View — show the list (${keys.words})`}
          className="mb-1 flex size-8 items-center justify-center rounded-lg border border-hairline bg-surface/70 text-muted outline-none transition-colors hover:bg-surface hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60"
        >
          <IconView width={14} height={14} />
        </TipButton>
      )}
      {count > 0 && (
        <TipButton
          data-rail-nav
          data-testid="rail-folded-needs-you"
          onClick={() => host.openHome?.()}
          aria-label={`Needs you: ${needsYouWords(count)}${broken.length > 0 ? `, ${brokenParts(broken)}` : ""}. Open Home`}
          tip={`${needsYouWords(count)} — open Home`}
          data-level={level}
          className={"mb-1 flex min-h-6 items-center gap-1 rounded-md px-1.5 py-0.5 text-label font-semibold tabular-nums outline-none transition-colors hover:bg-surface focus-visible:ring-1 focus-visible:ring-accent/60 " + (level >= 2 ? levelTone(level).text : "text-muted")}
        >
          {/* The level's glyph (⚠ at L2, ✕ at L3): decoration. */}
          {level >= 2 && <span aria-hidden="true" className="level-glyph" data-level={level} />}
          <span aria-hidden="true">{count}</span>
        </TipButton>
      )}
      {open.map((item) => (
        <FoldedRow key={item.key} item={item} selected={selectedId === (item.session?.id ?? item.conversation?.id)} onSelect={onSelect} />
      ))}
      {loading && sessions.length === 0 ? (
        <div role="status" aria-label="Loading sessions" aria-busy="true" data-testid="placeholder-rail-folded" className="flex flex-col items-center gap-1">
          <span className="sr-only">Loading sessions</span>
          {[0, 1, 2, 3].map((index) => (
            <Bone key={index} className="size-9 rounded-lg" />
          ))}
        </div>
      ) : (
        count === 0 && open.length === 0 && !needs.loading && <RailCalm />
      )}
    </div>
  );
}

/** One open session as its icon: the app's with the profile's dot, its
 * state's dot or, when it needs you, its level's mark; the words in its
 * name and tooltip. */
function FoldedRow({ item, selected, onSelect }: { item: RailItem; selected: boolean; onSelect: (id: string) => void }): JSX.Element {
  const primary = usePrimary(item, onSelect);
  const describedId = useId();
  // D-117: only what waits on you or broke (L2/L3) lights its corner and
  // its icon; a note (L1, done, review it) keeps its word, calm.
  const level = itemLevel(item);
  const needs = level >= 2;
  const word = needWord(item);
  // AI Juggler's own sessions: the tool and account they run on, as the
  // place's app and profile name the others.
  const where = item.session ? [item.project, providerDisplayName(item.tool), item.accountLabel].filter(Boolean).join(" · ") : whereWords(item);
  const tone = STATE_TONE[item.state];
  // AI Juggler's own sessions keep their fuller summary (I-01..I-11).
  const more = item.session ? ariaSummary(item.session) : where;
  // Hover and focus: the words, never a bare icon. AJ-E1556: the app's
  // one tip, drawn over the page beside the icon (the rail's scroller cut
  // the card it drew inside it), the title whole and wrapping.
  const words = (
    <>
      <span className="block text-meta font-medium text-ink">{item.title}</span>
      <span className={"flex items-center gap-1.5 " + (needs ? "font-medium text-ink-2" : "text-muted")}>
        {needs && <span className="level-mark" data-level={level} data-probably={level === 2 && item.probably ? "true" : undefined} />}
        {word}
      </span>
      <span className="mt-0.5 block leading-relaxed text-muted">{more}</span>
    </>
  );
  const { ref, show, hide, tip } = useTip<HTMLButtonElement>(words, "rail-folded-tip", besideTop, "presentation");
  return (
    <>
      <button
        type="button"
        ref={ref}
        data-rail-item={item.key}
        data-instance-id={item.session?.id}
        data-conversation-id={item.conversation?.id}
        aria-current={selected ? "true" : undefined}
        data-rail-selected={selected ? "true" : undefined}
        aria-describedby={describedId}
        onPointerEnter={show}
        onPointerLeave={hide}
        onFocus={(event) => keyboardFocus(event.currentTarget) && show()}
        onBlur={hide}
        onClick={primary}
        className={
          "tone-host group relative flex size-9 shrink-0 items-center justify-center rounded-lg outline-none transition-colors focus-visible:ring-1 focus-visible:ring-accent/60 " +
          (selected ? SELECTED_FILL : "hover:bg-surface")
        }
      >
        <span id={describedId} hidden>
          {more}
        </span>
        {/* WCAG 2.5.3: an icon-only button's name, in words, state first. */}
        <span className="sr-only">
          {word}, {item.title}, {where}
        </span>
        {/* D-117: muted at rest; in full colour at L2/L3, when current, on hover or focus. */}
        <span aria-hidden="true" className={"flex " + appTone(needs || selected)}>
          {item.session ? <OwnMark tool={item.tool} app={item.place.key} profile={item.accountLabel} /> : <PlaceMark place={item.place} profile={item.accountLabel} size={22} />}
        </span>
        {/* AJ-E3603 R5: one quiet mark per need. A need's is its level's
            small mark at the corner (an amber dot, a ring for a guess, a red
            ✕) on a calm backing, never a filled badge, and it is the icon's
            only mark; a working session keeps its state's dot (static,
            calm), and an idle or ended one has none (no bullets). Decoration:
            its name leads with the word. */}
        {needs ? (
          <span aria-hidden="true" data-testid="rail-folded-needs" data-level={level} className="absolute right-0 top-0 flex size-3 items-center justify-center rounded-full bg-canvas">
            <span className="level-mark" data-level={level} data-probably={level === 2 && item.probably ? "true" : undefined} />
          </span>
        ) : (
          hasStateMark(item, level) && <span aria-hidden="true" data-state-dot={item.state} className={"absolute bottom-0.5 left-0.5 size-1.5 rounded-full ring-2 ring-canvas " + tone.dot} />
        )}
      </button>
      {tip}
    </>
  );
}

/** An AI Juggler session's mark: its App's icon (AJ-E3205 req. 5: never
 * the tool's letter, "C" for Claude Code and Codex alike), with its App's
 * dot at the corner, as a place's mark has it (AJ-E3206). */
function OwnMark({ tool, app: key, profile }: { tool: string; app: string; profile: string }): JSX.Element {
  const app = appOfTool(tool);
  return (
    <span className="relative inline-flex size-[22px] shrink-0 items-center justify-center" data-testid="folded-tool-mark" data-app={app.appId ?? tool}>
      <AppIconTile appId={app.appId} appPid={null} name={app.name} size={22} />
      <span className="absolute -bottom-0.5 -right-0.5 flex">
        <ProfileBadge app={key} name={profile} size={7} ring="var(--color-canvas)" />
      </span>
    </span>
  );
}
