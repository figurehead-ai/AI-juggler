/**
 * D-118, AJ-E3713 — one post of Home's feed. 0.5.5 (D-169), X-style, as
 * the approved mock draws it (`feed-x-reports-055/1-home-feed`): no panel
 * behind it, the feed column is the reading surface and a thin rule ends
 * each post (PAT-SURF-9); hover is one fill step.
 *
 *   [logo]  Release checks · Claude app · Work Max · web-app · 9 min
 *           Finished in 42 min. Rewrote the redirect; Login refactor …
 *           │ an attachment: the agent's reply quoted (a left rule), the
 *           │ files changed, a switch's before → after, an Account's room
 *           │ ↳ 2 min later · Login refactor finished.
 *           ↑  ↓  ⏰  +  💬                              ↗ Open
 *           ───────────────────────────────────────────────── (the rule)
 *
 * The head is "name · app · project · time" (`lib/feed-post-head`): the
 * session's name first when the story leads with it, else the author.
 * Names in the words are plain links. Each post is one self-contained row
 * (its look never depends on a neighbour), so a windowed list can draw
 * any slice of the feed.
 *
 * The author is the App's own icon (read at run time) or AI Juggler's
 * mark for its own posts. The story is `lib/feed-story`'s, its things
 * chips that open them. Follow-ups of the same session or task thread
 * under the post instead of new rows. A rollup tells its count and lists
 * its things in place. 0.5.7: no unread dot (the maintainer: ugly and
 * unexplained); what's new is one "New since" line in the feed
 * (`HomeFeedList`), and a new post not opened yet says ", unread" to a
 * screen reader.
 */
import { memo, useState, type JSX } from "react";
import { ownPost } from "./HomeFeedOwnPost";
import { PrActions } from "./HomeFeedShipped";
import { POST, PostAttachment, PostAvatar, PostThread, Story } from "./HomeFeedParts";
import { GestureBar, WhyPanel } from "./HomeFeedGestures";
import { TurnReview } from "./TurnReview";
import { FeedSummary } from "./FeedSummary";
import { exactWhen, feedWhen, rollupSentence, said, sentence } from "../lib/feed-words";
import { attachmentOf, changesOf, excerptOf, postAuthor, story, type Attachment, type PostAuthor, type StoryPart } from "../lib/feed-story";
import { foldedSentence, stateOf, threadOf, timesOf, type FeedCard, type FeedThing } from "../lib/feed-rollup";
import { isTurnPost, limitOnly, ROLLUP_NAMED, rollupStory, statusOf, threadStory, turnStory, type Told } from "../lib/feed-standup";
import { LimitChoices } from "./HomeFeedLimit";
import type { RailItem } from "../lib/rail-items";
import { postHead } from "../lib/feed-post-head";
import type { FeedItemInfo } from "../lib/ipc/feed";
import type { ReviewAsk } from "../lib/ipc/turn-review";
import { useAiJob } from "../lib/ai-availability";
import { useKnownPlaces } from "../lib/places";

/** What a post's controls do (Home's handlers). */
export interface CardActions {
  /** Opens an item's thing; false when it has none to open. */
  open: (item: FeedItemInfo) => boolean;
  /** Marks a finished session reviewed. */
  review: (sessionId: string) => void;
  /** The rail's row for an item's session, when it is one. */
  railOf: (item: FeedItemInfo) => RailItem | null;
  /** The rail's row for a session it lists, live or ended (a digest's
   * lines name each as the rail does, in its state now: 0.5.2 G21). */
  sessionOf?: (sessionId: string) => RailItem | null;
  /** 0.5.5 J18: the reader chose to wait for a limit's reset: the post
   * is read (it no longer says ", unread"). */
  waited?: (item: FeedItemInfo) => void;
  /** ADR-0042 §5.3: the feed shows All (a report's gap line). */
  showAll?: () => void;
}

/** The kinds that are a session's ending (Home's e archives one). */
const ENDED = new Set(["finished", "failed", "crashed", "ended", "stopped"]);

/** A rollup shows this many of its things before "Show all". */
const SAMPLES = 3;

/** When a card happened: a rollup (or a day's folded repeats, AJ-E3715)
 * from its oldest to its newest. */
export function whenOf(card: FeedCard, now: number): string {
  const newest = card.head.at_ms;
  const oldest = card.rolled ? card.things[card.things.length - 1]!.head.at_ms : (card.head.facts.first_ms ?? newest);
  // AJ-E2314 L5: never "2 min–2 min": a range only when its ends read apart.
  const [from, to] = [feedWhen(oldest, now), feedWhen(newest, now)];
  return from !== to ? `${from}–${to}` : to;
}

/** The item's pool, as a thing to open (a pool chip). */
function poolOf(item: FeedItemInfo): FeedItemInfo {
  const pool = item.target.pool_id ?? item.facts.pool_id;
  return { ...item, target: { ...item.target, session_id: null, conversation_id: null, pool_id: pool } };
}

/** A rollup's sentence (`feed-words`) as a story's, its author first
 * when it starts with a verb ("Claude Code CLI finished 3 sessions"). */
function asStory(parts: ReturnType<typeof sentence>, author: PostAuthor): StoryPart[] {
  const told: StoryPart[] = parts.map((part) => (part.strong ? { text: part.text, strong: true } : { text: part.text }));
  const first = told[0]?.text ?? "";
  return /^[a-z]/.test(first) ? [{ text: `${author.name} ` }, ...told] : told;
}

/** The head, "name · app · project · time" (D-169): the thing's name in
 * bold when the story led with it (it opens the thing), then the App and
 * its profile and place, muted; else the author in bold. The time faint,
 * its exact time in its name. */
function Who({ id, author, name, onOpen, at, when, unread, where }: { id: string; author: PostAuthor; name: string | null; onOpen: () => void; at: number; when: string; unread: boolean; where: string | null }): JSX.Element {
  return (
    <p className="flex min-w-0 items-start gap-1.5 text-body text-muted">
      {/* 0.5.3 H18: at 390 px the meta ran over the time, then (clipped)
          lost its words. Its parts wrap as wholes on `.meta-line` (the
          rail's and Your apps' pattern: the "·" a wrapped part would start
          its line with is clipped), and the time keeps its own place. The
          spoken name keeps its separators (sr-only). */}
      <span id={`${id}-who`} className="block min-w-0 flex-1 overflow-hidden">
        <span className="meta-line items-baseline">
          {name ? (
            <button type="button" title={name} onClick={onOpen} className="max-w-full truncate rounded text-left font-semibold text-ink outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="feed-head-name">
              {name}
            </button>
          ) : (
            <b className="shrink-0 whitespace-nowrap font-semibold text-ink">{author.name}</b>
          )}
          {name && <span className="min-w-0 max-w-full truncate" data-testid="feed-head-app"><span className="sr-only">, </span>{author.name}</span>}
          {author.place && <span className="min-w-0 max-w-full truncate"><span className="sr-only">, </span>{author.place}</span>}
          {where && <span className="min-w-0 max-w-full truncate" data-testid="feed-meta-where"><span className="sr-only">, </span>{where}</span>}
        </span>
        {unread && <span className="sr-only">, unread</span>}
      </span>
      <time className="shrink-0 text-faint" dateTime={new Date(at).toISOString()} title={exactWhen(at)} aria-label={exactWhen(at)}>· {when}</time>
    </p>
  );
}

/** What a post's words are made of: its story's parts; for an app
 * session's turn (AJ-E3705 Part B), the title when it moved to the meta
 * line, what follows the lead, and whether it is one turn's (the AI
 * summary's line then takes the lead's place: the facts and the status
 * stay code's). */
function viewOf(card: FeedCard, post: FeedItemInfo, follow: readonly FeedItemInfo[] | undefined, author: PostAuthor, now: number): { parts: StoryPart[]; meta: string | null; rest: StoryPart[]; single: boolean } {
  const { parts, told } = toldOf(card, post, follow ?? [], author, now);
  return { parts, meta: told?.meta ?? null, rest: told?.rest ?? [], single: told !== null && (follow?.length ?? 0) === 0 };
}

/** D-169: the post's head (`lib/feed-post-head`): one session's or
 * conversation's post leads with its name when its story did. */
function headOf(card: FeedCard, post: FeedItemInfo, view: { parts: StoryPart[]; meta: string | null; single: boolean }): ReturnType<typeof postHead> {
  return postHead(view.parts, view.meta, !card.rolled && (view.single || Boolean(post.target.session_id ?? post.target.conversation_id)));
}

/** A post's sentence: its story, or (AJ-E3705 Part B, D-157) the AI
 * summary's line in its lead's place (D-172: no AI tag), then the facts
 * and the status, which stay code's. */
function Sentence({ parts, ai, single, rest, onOpen, onPool, onItem }: { parts: readonly StoryPart[]; ai: string | null; single: boolean; rest: readonly StoryPart[]; onOpen: () => void; onPool: () => void; onItem: (item: FeedItemInfo) => void }): JSX.Element {
  if (ai === null || !single) return <Story parts={parts} onOpen={onOpen} onPool={onPool} onItem={onItem} />;
  return (
    <>
      <span data-testid="feed-summary-line">{ai}</span>
      {/[.!?…”]$/u.test(ai) ? "" : "."}
      <Story parts={rest} onOpen={onOpen} onPool={onPool} />
    </>
  );
}

/** Mark reviewed, on a finished session's post (A runs it). */
function Review({ sessionId, subject, onReview }: { sessionId: string; subject: string; onReview: (id: string) => void }): JSX.Element {
  return (
    <button type="button" data-home-action onClick={() => onReview(sessionId)} className="inline-flex h-7 items-center rounded-[7px] px-2 text-label outline-none hover:bg-surface-3 hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="feed-review">
      Mark reviewed<span className="sr-only"> {subject}</span>
    </button>
  );
}

/** The kinds that end a turn a review can be about (AJ-E3820). */
const TURN_ENDS = new Set(["finished", "failed", "crashed", "ended", "stopped"]);

/** AJ-E3820 R3, R5: the post's turn, as its review asks for it, when the
 * review covers it: a turn's end of an App whose tool the review job
 * covers (the AI query says which) and whose turn ends AI Juggler sees
 * (AJ-E3705: the post says so, `turn_ends`, for a desktop app's too:
 * the Claude app's Code tab, the Codex app), with its session or
 * conversation. A post that doesn't say keeps the old rule: a
 * command-line App's. */
function reviewAskOf(card: Pick<FeedCard, "rolled">, post: FeedItemInfo, covers: readonly string[] | undefined): ReviewAsk | null {
  const provider = post.author.provider;
  const seen = post.author.turn_ends ?? !post.author.desktop;
  if (card.rolled || !TURN_ENDS.has(post.kind) || !provider || !seen || !covers?.includes(provider)) return null;
  // 0.5.5 J18: a turn its tool stopped at a limit before it did anything
  // has nothing to review or summarise: its post says the stop.
  if (limitOnly(post)) return null;
  const { session_id, account_id, conversation_id } = post.target;
  if (!session_id && !(account_id && conversation_id)) return null;
  return { session_id, account_id, conversation_id, until_ms: post.at_ms, ended: post.kind };
}

/** The post's turn review, when the review covers it (the AI query's
 * `covers`). */
function PostReview({ card, post }: { card: FeedCard; post: FeedItemInfo }): JSX.Element | null {
  const ask = reviewAskOf(card, post, useAiJob("review")?.covers);
  return ask ? <TurnReview ask={ask} quote /> : null;
}

/** AJ-E3831 (D-154): the post's AI summary, when its Beta runs and it
 * covers the turn (the same turns the review covers). */
function PostSummary({ card, post, onLine, inline }: { card: FeedCard; post: FeedItemInfo; onLine: (line: string | null) => void; inline: boolean }): JSX.Element | null {
  const ask = reviewAskOf(card, post, useAiJob("feed")?.covers);
  return ask ? <FeedSummary ask={ask} onLine={inline ? onLine : undefined} /> : null;
}

/** AJ-E3705 Part B: where the post was, on the meta line ("· api"): its
 * project, else its folder's name, for an app session's turn or its
 * fallback. */
function whereOf(post: FeedItemInfo): string | null {
  if (!isTurnPost(post) && post.kind !== "worked") return null;
  return post.facts.project ?? post.facts.cwd?.split("/").filter(Boolean).pop() ?? null;
}

/** The post's story: an app session's turn told as at a stand-up (a
 * thread's, a rollup's), else the template's (`lib/feed-story`). */
function toldOf(card: FeedCard, post: FeedItemInfo, follow: readonly FeedItemInfo[], author: PostAuthor, now: number): { parts: StoryPart[]; told: Told | null } {
  if (card.rolled) {
    const heads = card.things.map(stateOf);
    if (heads.every(isTurnPost)) return { parts: rollupStory(author.place ?? author.name, heads, now), told: null };
    return { parts: asStory(rollupSentence(card.head.kind, card.things.length, card.head, heads), author), told: null };
  }
  if (timesOf(post) > 1) return { parts: asStory(foldedSentence(post), author), told: null };
  if (!isTurnPost(post)) return { parts: story(post, follow), told: null };
  const told = follow.length > 0 ? threadStory(post, follow, now) : turnStory(post);
  return { parts: [...told.lead, ...told.rest], told };
}

/** A rollup's things: three, then Show all in place. */
function Rolled({ card, now, actions }: { card: FeedCard; now: number; actions: CardActions }): JSX.Element | null {
  const [all, setAll] = useState(false);
  // 0.5.3 H14: a stand-up rollup's sentence names its first sessions as
  // chips that open them; the list holds only the rest, never a second
  // naming.
  const named = card.things.every((thing) => isTurnPost(stateOf(thing))) ? ROLLUP_NAMED : 0;
  const rest = card.things.slice(named);
  const shown = all ? rest : rest.slice(0, SAMPLES);
  if (rest.length === 0) return null;
  return (
    <div className="mb-2 ml-0.5 border-l-2 border-divider py-0.5 pl-3">
      <ul className="flex flex-col gap-0.5" data-testid="feed-rollup">
        {shown.map((thing: FeedThing) => {
          const item = stateOf(thing);
          return (
            <li key={thing.key} className="flex min-w-0 items-baseline gap-3 text-meta text-ink-2" data-testid="feed-rollup-thing">
              {/* A whole 24 px target (WCAG 2.5.8). */}
              <button type="button" onClick={() => actions.open(item)} className="min-h-6 min-w-0 truncate rounded text-left outline-none hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60">{item.subject || said(sentence(item))}</button>
              <time className="ml-auto shrink-0 text-label text-muted" dateTime={new Date(item.at_ms).toISOString()} title={exactWhen(item.at_ms)}>{feedWhen(item.at_ms, now)}</time>
            </li>
          );
        })}
      </ul>
      {rest.length > SAMPLES && (
        <button type="button" aria-expanded={all} onClick={() => setAll((was) => !was)} className="rounded text-label text-ink-2 outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="feed-rollup-all">
          {all ? "Show fewer" : `Show all ${rest.length}`}
        </button>
      )}
    </div>
  );
}

/** What a card shows beside its words: a rollup its things' diff stat
 * (AJ-E3713 R6a), a post its own attachment, its follow-ups' turns
 * counted in. */
function attachmentOfCard(card: FeedCard, post: FeedItemInfo, follow: readonly FeedItemInfo[] = []): Attachment | null {
  return card.rolled ? changesOf(card.things.flatMap((thing) => thing.items)) : attachmentOf(post, follow);
}

/** AJ-E3708 R2: one turn's own words, quoted, when no AI line stands in
 * the lead (its "Show its words" has them then). */
function excerptOfCard(card: FeedCard, post: FeedItemInfo, view: { parts: StoryPart[]; single: boolean }, ai: string | null): Attachment | null {
  return !card.rolled && view.single && ai === null ? excerptOf(post, view.parts) : null;
}

/** A post's own action before Open: Mark reviewed on a finished
 * session's, a pull request card's link and look-up (AJ-E3706); a turn
 * stopped at a limit, its choices (0.5.5 J18). */
function extraOf(card: FeedCard, finished: string | null, actions: CardActions): JSX.Element | null {
  const item = card.head;
  if (!card.rolled && item.level >= 2 && isTurnPost(item) && statusOf(item) === "limit") return <LimitChoices item={item} actions={actions} />;
  if (finished) return <Review sessionId={finished} subject={item.subject} onReview={actions.review} />;
  return !card.rolled && item.kind === "pr" ? <PrActions item={item} /> : null;
}

/** What a post is drawn from. */
interface HomeFeedCardProps {
  card: FeedCard;
  pos: number;
  now: number;
  unread: boolean;
  fresh: boolean;
  actions: CardActions;
  /** A lean was kept on this post (it stays in place with its why). */
  onLeaned?: (key: string) => void;
  /** Its why was closed: the lean now acts on it too (0.5.2 G24: a
   * "less" post folds, a "more" one rises). */
  onSettled?: (key: string) => void;
  /** J20: its row's key in the feed's window. */
  rowKey?: string;
}

/** AJ-E805 R3 (idle CPU): a post draws again only when what it shows can
 * have changed: its card (kept as it was while equal, `keepCards`), its
 * place, the clock its times are said by, its unread word and fresh mark. Its
 * handlers are the feed's, which always call Home's latest. An agent
 * digest draws with every feed draw: its lines name each session as the
 * rail does now (`actions.sessionOf`). */
function samePost(a: HomeFeedCardProps, b: HomeFeedCardProps): boolean {
  if (a.card.head.kind === "agent_digest" || b.card.head.kind === "agent_digest") return false;
  return a.card === b.card && a.pos === b.pos && a.now === b.now && a.unread === b.unread && a.fresh === b.fresh
    && a.actions === b.actions && a.onLeaned === b.onLeaned && a.onSettled === b.onSettled && a.rowKey === b.rowKey;
}

export const HomeFeedCard = memo(function HomeFeedCard({ card, pos, now, unread, fresh, actions, onLeaned, onSettled, rowKey }: HomeFeedCardProps): JSX.Element {
  const [why, setWhy] = useState(false);
  const [allThread, setAllThread] = useState(false);
  const [ai, setAi] = useState<string | null>(null);
  // H16: profiles in the rail's words ("Work Max"), from the remembered places.
  const places = useKnownPlaces();
  const item = card.head;
  // AJ-E3712's digest and ADR-0042's Bot report are their own posts.
  const own = ownPost(item, actions, now, pos, rowKey);
  if (own) return own;
  const id = `feed-${item.id.replace(/[^a-zA-Z0-9_-]/g, "_")}`;
  // AJ-E3715: a day's folded repeats are one post, their newest (an older read of it is no follow-up).
  const folded = !card.rolled && item.facts.times != null;
  const thread = card.rolled || folded ? null : threadOf(card.things[0]!);
  const post = thread?.post ?? item;
  const author = postAuthor(post, places);
  const view = viewOf(card, post, thread?.follow, author, now);
  const head = headOf(card, post, view);
  const attachment = attachmentOfCard(card, post, thread?.follow);
  const excerpt = excerptOfCard(card, post, view, ai);
  const open = () => void actions.open(item);
  const finished = !card.rolled && item.kind === "finished" ? item.target.session_id : null;
  const when = card.rolled || folded ? whenOf(card, now) : feedWhen(post.at_ms, now);
  return (
    <article
      aria-labelledby={`${id}-who ${id}-what`}
      aria-describedby={`${id}-facts`}
      aria-posinset={pos}
      aria-setsize={-1}
      tabIndex={-1}
      data-row-key={rowKey}
      data-feed-item
      data-home-item
      data-session-id={card.rolled ? undefined : (item.target.session_id ?? undefined)}
      data-ended={!card.rolled && ENDED.has(item.kind) ? "yes" : undefined}
      data-testid="feed-card"
      // Every item it shows (the tests hold that none is a digest line as well).
      data-feed-ids={card.things.flatMap((thing) => thing.items.map((one) => one.id)).join(" ")}
      data-kind={item.kind}
      data-level={card.level}
      data-rolled={card.rolled || undefined}
      className={POST + (fresh ? " feed-fresh" : "")}
    >
      <PostAvatar item={post} author={author} />
      <div className="min-w-0">
        <Who id={id} author={author} name={head.name} onOpen={open} at={post.at_ms} when={when} unread={unread} where={whereOf(post)} />
        <p id={`${id}-what`} className="mb-2 mt-0.5 text-body leading-normal text-ink-2" data-testid="feed-sentence">
          <Sentence parts={head.parts} ai={ai} single={view.single} rest={view.rest} onOpen={open} onPool={() => void actions.open(poolOf(post))} onItem={(one) => void actions.open(one)} />
        </p>
        {/* AJ-E3707: the post's description, its quote and facts (its AI
            line, what it shows beside its words, its review). */}
        <div id={`${id}-facts`} className="contents">
          <PostSummary card={card} post={post} onLine={setAi} inline={view.single} />
          {attachment && <PostAttachment attachment={attachment} />}
          {excerpt && <PostAttachment attachment={excerpt} />}
          <PostReview card={card} post={post} />
        </div>
        {card.rolled && <Rolled card={card} now={now} actions={actions} />}
        {thread && thread.follow.length > 0 && (
          <PostThread
            from={post.at_ms}
            follow={thread.follow}
            shownAll={allThread}
            onAll={() => setAllThread(true)}
            onOpen={(one) => void actions.open(one)}
            onPool={(one) => void actions.open(poolOf(one))}
          />
        )}
      </div>
      <GestureBar
        item={post}
        parts={view.parts}
        why={why}
        onOpen={open}
        onLeaned={() => {
          setWhy(true);
          onLeaned?.(card.key);
        }}
        onWhy={() => {
          if (why) onSettled?.(card.key);
          setWhy(!why);
        }}
        extra={extraOf(card, finished, actions)}
      />
      {why && <WhyPanel item={post} />}
    </article>
  );
}, samePost);
