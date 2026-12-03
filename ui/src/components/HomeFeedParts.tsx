/**
 * AJ-E3713 R2 — a post's parts, as the approved mock draws them
 * (`AIJuggler-design-refs/story-feed`): the author's picture (the App's
 * own icon, read at run time as the rail's and Your apps' are, or AI
 * Juggler's mark on its own tile), the story with its things as chips,
 * what it shows beside the words (a diff stat among them, R6a), and its
 * thread.
 *
 * The chip is one unbroken, left-aligned box (0.5.1 Nightly: the ChatGPT ·
 * Codex row's bold title, a button, wrapped inside itself and centred
 * mid-row); past its width it ends in "…", its whole name in its tooltip.
 */
import type { FocusEvent, JSX } from "react";
import { AppIconTile } from "./AppIcon";
import { ClampedQuote } from "./ClampedQuote";
import { PlaceMark } from "./PlaceMarks";
import { cliAppId } from "../lib/app-name";
import { keyboardFocus, useTip } from "./WhyTip";
import { IconJuggler } from "./icons";
import { appOfTool } from "../lib/app-of";
import { clock } from "../lib/time-words";
import { followUp, laterWords, type Attachment, type Changes, type PostAuthor, type StoryPart } from "../lib/feed-story";
import { collapsedFollow } from "../lib/feed-follow";
import type { FeedItemInfo } from "../lib/ipc/feed";

/** The post's look, 0.5.5 (D-169, PAT-SURF-9): no panel, a row on the
 * feed column's reading surface, its own thin rule under it (the reading
 * rule), hover one fill step, reaching 12 px past the column's words on
 * each side as the mock's; a keyboard ring when its row (Open) has focus.
 * Self-contained: nothing in it depends on the post before or after. */
export const POST =
  "group/card tone-host relative -mx-3 grid min-w-0 grid-cols-[40px_minmax(0,1fr)] gap-x-3 border-b border-hairline px-3 pb-1.5 pt-3.5 outline-none hover:bg-hover has-[[data-home-row]:focus-visible]:ring-1 has-[[data-home-row]:focus-visible]:ring-accent/60";

/** The author's picture, 40 px (the mock's): an App's own icon, read at
 * run time, with its profile's badge at the corner (AJ-E3705 Part B: the
 * App's one colour, keyed by the App, as the rail's marks are). */
export function PostAvatar({ item, author }: { item: FeedItemInfo; author: PostAuthor }): JSX.Element {
  if (author.kind === "app" && item.author.provider) {
    const app = appOfTool(item.author.provider);
    const key = item.author.app ?? (item.author.folder ? cliAppId(item.author.folder) : null);
    if (key && author.place) {
      return <PlaceMark place={{ key, app: author.name, appId: app.appId, kind: item.author.desktop ? "desktop" : null, profile: author.place, appPid: null, host: null }} size={40} ring="var(--color-surface)" />;
    }
    return <AppIconTile appId={app.appId} appPid={null} name={author.name} size={40} />;
  }
  return (
    <span aria-hidden="true" className="flex size-10 shrink-0 items-center justify-center rounded-[11px] bg-surface-3" data-testid="post-mark">
      <IconJuggler width={26} height={26} />
    </span>
  );
}

/** A thing's name in the words, 0.5.5 (D-169, the mock's call): a plain
 * link in the accent's words colour, no pill, so long text reads as text;
 * it wraps with the sentence. */
const CHIP =
  "inline rounded-sm text-left font-medium text-accent-hi outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60";

/** A story's parts: a chip opens its thing (a rollup's chips, each its
 * own: `onItem`). */
export function Story({ parts, onOpen, onPool, onItem }: { parts: readonly StoryPart[]; onOpen: () => void; onPool: () => void; onItem?: (item: FeedItemInfo) => void }): JSX.Element {
  return (
    <>
      {parts.map((part, at) => {
        if (part.chip) {
          const open = part.open && onItem ? () => onItem(part.open!) : part.chip === "pool" ? onPool : onOpen;
          return (
            <button key={at} type="button" title={part.text} onClick={open} className={CHIP} data-testid={part.chip === "pool" ? "feed-pool" : "feed-subject"}>
              {part.text}
            </button>
          );
        }
        return part.strong ? <strong key={at} className="font-semibold text-ink">{part.text}</strong> : <span key={at}>{part.text}</span>;
      })}
    </>
  );
}

/** An App's small mark in a switch's before → after. */
function AppSide({ label, provider }: { label: string; provider: string | null }): JSX.Element {
  const app = provider ? appOfTool(provider) : null;
  return (
    <span className="inline-flex min-w-0 items-center gap-2 rounded-lg bg-surface px-2.5 py-1.5 text-ink">
      {app ? <AppIconTile appId={app.appId} appPid={null} name={label} size={16} /> : null}
      <span className="truncate">{label}</span>
    </span>
  );
}

/** Room used, as a small meter (measured, one reading): the amber step
 * once under half is left, as the Runway's bar. */
function UsageMeter({ left, window, resetsAt }: { left: number; window: string | null; resetsAt: number | null }): JSX.Element {
  const used = Math.max(0, Math.min(100, 100 - left));
  const low = left < 50;
  return (
    <div className="flex items-center gap-4" data-testid="feed-usage">
      <span aria-hidden="true" className="block h-1.5 w-28 shrink-0 overflow-hidden rounded-full bg-surface-3">
        <span className={"block h-full rounded-full " + (low ? "bg-warning" : "bg-accent/55")} style={{ width: `${Math.max(3, used)}%` }} />
      </span>
      <span className="flex flex-col">
        <b className={low ? "font-semibold text-warning" : "font-semibold text-ink"}>{used}% used</b>
        <span className="text-faint">{[window ? `${window} window` : null, resetsAt ? `resets ${clock(resetsAt)}` : null].filter(Boolean).join(" · ")}</span>
      </span>
    </div>
  );
}

/** The diff stat's names, one a line (the tip's words). */
function NamesTip({ names, more }: { names: readonly string[]; more: number }): JSX.Element {
  return (
    <span className="flex flex-col font-mono" data-testid="feed-changes-names">
      {names.map((name) => (
        <span key={name} className="break-all">{name}</span>
      ))}
      {more > 0 && <span className="font-sans">and {more} more</span>}
    </span>
  );
}

/** AJ-E3713 R6a: the diff stat, as the approved mock draws it: "14
 * files +412 −96" and a calm bar of the two (green added, red removed,
 * PAT-COLOR), the files' names on hover. A tool whose calls don't count
 * lines shows the files only, with their names.
 * 0.5.2 G22: the names are the app's tip (`useTip`), on hover and on
 * keyboard focus (the stat is a tab stop), never a native `title`, which
 * the app's web view shows only after a still hover in a key window and
 * never on focus (the RW1 walk saw none). */
function DiffStat({ changes, look }: { changes: Changes; /** The attachment's box (the tab stop and its ring are the box's). */ look: string }): JSX.Element {
  const files = `${changes.files} ${changes.files === 1 ? "file" : "files"}`;
  const list = changes.names.join(", ");
  const { ref, show, hide, shown, tipId, tip } = useTip<HTMLDivElement>(<NamesTip names={changes.names} more={changes.files - changes.names.length} />, "feed-changes-tip");
  const reach = {
    ref,
    tabIndex: 0,
    "aria-describedby": shown ? tipId : undefined,
    onPointerEnter: show,
    onPointerLeave: hide,
    onFocus: (event: FocusEvent<HTMLDivElement>) => keyboardFocus(event.currentTarget) && show(),
    onBlur: hide,
  };
  const { added, removed } = changes;
  if (added === null || removed === null) {
    return (
      <>
        <div {...reach} className={look + " flex min-w-0 items-baseline gap-3.5 outline-none focus-visible:ring-1 focus-visible:ring-accent/60"} data-testid="feed-changes" data-files-only="yes">
          <span className="shrink-0">{files}</span>
          <span className="min-w-0 truncate text-faint">{list}</span>
        </div>
        {tip}
      </>
    );
  }
  const all = added + removed;
  const share = all > 0 ? Math.round((added / all) * 100) : 0;
  return (
    <>
    <div {...reach} className={look + " flex items-center gap-3.5 tabular-nums outline-none focus-visible:ring-1 focus-visible:ring-accent/60"} data-testid="feed-changes">
      <span className="shrink-0">{files}</span>
      <span className="shrink-0 font-semibold text-success">
        +{added}
        <span className="sr-only"> {added === 1 ? "line" : "lines"} added</span>
      </span>
      <span className="shrink-0 font-semibold text-danger">
        −{removed}
        <span className="sr-only"> {removed === 1 ? "line" : "lines"} removed</span>
      </span>
      {all > 0 && (
        <span aria-hidden="true" className="flex h-1.5 w-20 shrink overflow-hidden rounded-full bg-surface-3">
          <span className="h-full bg-success-strong" style={{ width: `${share}%` }} />
          <span className="h-full bg-danger-strong" style={{ width: `${100 - share}%` }} />
        </span>
      )}
    </div>
    {tip}
    </>
  );
}

/** What a post shows beside its words, 0.5.5 (D-169): the files changed
 * as a plain line of facts, the reply quoted under a left rule (no box),
 * a switch and an Account's room in the reading surface's inset step. */
export function PostAttachment({ attachment }: { attachment: Attachment }): JSX.Element {
  const look = "mb-2 mt-0.5 rounded-[10px] bg-surface-2 px-3 py-2.5 text-meta text-ink-2";
  if (attachment.kind === "changes") return <DiffStat changes={attachment} look="mb-1.5 mt-0.5 rounded-sm text-meta text-muted" />;
  if (attachment.kind === "switch") {
    return (
      <div className={look + " flex flex-wrap items-center gap-2.5"} data-testid="feed-switch">
        <AppSide {...attachment.from} />
        <span aria-label="to">→</span>
        <AppSide {...attachment.to} />
      </div>
    );
  }
  if (attachment.kind === "quote") {
    // AJ-E3708 R2: two lines, Show more in place.
    return (
      <div className="mb-2 mt-1 border-l-2 border-hairline py-px pl-3 text-body text-ink-2" data-testid="feed-quote">
        <ClampedQuote text={attachment.text} who={attachment.who} foot={<span>{attachment.who}</span>} />
      </div>
    );
  }
  return (
    <div className={look}>
      <UsageMeter left={attachment.left} window={attachment.window} resetsAt={attachment.resetsAt} />
    </div>
  );
}

/** A post's thread: what came next for the same thing, oldest first. A
 * follow-up that broke or needs the reader always shows; the rest past
 * the newest three fold into one line. */
export function PostThread({ from, follow, shownAll, onAll, onOpen, onPool }: {
  from: number;
  follow: readonly FeedItemInfo[];
  shownAll: boolean;
  onAll: () => void;
  /** Opens a follow-up's thing, or its pool. */
  onOpen: (item: FeedItemInfo) => void;
  onPool: (item: FeedItemInfo) => void;
}): JSX.Element {
  // 0.5.5 J18: a run of the same words in a row is one line ("(3 times)").
  const lines = collapsedFollow(follow);
  const newest = lines.slice(-3);
  const shown = shownAll ? lines : lines.filter((line) => newest.includes(line) || line.item.level >= 2);
  const hidden = lines.filter((line) => !shown.includes(line)).reduce((sum, line) => sum + line.times, 0);
  return (
    <div className="mb-2 ml-0.5 flex flex-col gap-0.5 border-l-2 border-divider py-0.5 pl-3 text-meta text-ink-2" data-testid="feed-thread">
      {hidden > 0 && (
        <button type="button" onClick={onAll} className="self-start rounded text-label text-muted outline-none hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="feed-thread-all">
          {hidden} earlier {hidden === 1 ? "update" : "updates"}
        </button>
      )}
      {shown.map(({ item, times }) => (
        <p key={item.id} className="min-w-0" data-testid="feed-followup" data-level={item.level}>
          <span className="text-faint">{laterWords(item.at_ms, from)}</span> · <Story parts={followUp(item, item === follow[follow.length - 1])} onOpen={() => onOpen(item)} onPool={() => onPool(item)} />
          {times > 1 && <span className="text-faint" data-testid="feed-followup-times"> ({times} times)</span>}
        </p>
      ))}
    </div>
  );
}
