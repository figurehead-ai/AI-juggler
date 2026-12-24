/**
 * AJ-E2108 — a session's conversation, on its page only (never in rows,
 * the tray or notifications): its turns as its own app shows them
 * (`ConversationTurn`). 0.3.5 (ADR-0024): followed while the page shows
 * it (`useConversation`): its latest turns once, then only what changes,
 * appended or grown in place under stable ids; the view stays where the
 * reader is (`useStickToBottom`); a problem after turns were shown is a
 * line over them, never an empty card. Earlier turns on request; keys
 * and tokens taken out; held in memory, never written (ADR-0024). When it asks you, the question
 * waits at the bottom with Go to it. A chat its app keeps on its servers
 * has no transcript on this Mac: its title is all there is.
 */
import { useEffect, useMemo, useRef, type JSX, type ReactNode, type RefObject } from "react";
import { Button, Card } from "../../components/primitives";
import { IconGoTo } from "../../components/icons-actions";
import type { TurnInfo } from "../../lib/ipc/conversations";
import { newestTurn, type FeedState } from "../../lib/conversation-feed-state";
import { showLater } from "../../lib/conversation-store";
import { useLoadDeadline } from "../../lib/loading";
import { LoadingState } from "../../components/LoadingState";
import { plainWords } from "./Markdown";
import { foldOf } from "./TurnWork";
import { Turn } from "./ConversationTurn";
import { sessionSource, useConversation, type FeedSource } from "./useConversation";
import { rowKey, useTurnWindow } from "./useTurnWindow";
import { LaterTurns } from "./LaterTurns";
import { NewMessagesPill } from "./NewMessagesPill";
import { TurnReview } from "../../components/TurnReview";
import { useAiJob } from "../../lib/ai-availability";
import type { ReviewAsk } from "../../lib/ipc/turn-review";
import { appWords, heldByDesktopApp, picksInSidebar, speakerName, type SessionModel } from "./model";
import { FeedRefContext } from "./feed-ref";
import { FindBar, FindButton } from "./FindBar";
import { ReplyArea } from "./ReplyArea";
import { useConversationFind, type ConversationFind } from "./useConversationFind";
import { Bone } from "../../components/skeleton";

/** Why there's nothing to show, in words. */
const NONE: Record<string, string> = {
  none: "There's no transcript of it on this computer to read, so its title is all AI Juggler shows.",
  compressed: "Its transcript is stored compressed now that it has ended, so it isn't read here.",
  unreadable: "Its transcript couldn't be read just now.",
};

/** What a line over the turns says (they stay shown). */
const BANNER: Record<string, string> = {
  unreadable: "Couldn't read the latest changes. Trying again.",
  retrying: "Couldn't reach the latest changes. Trying again.",
  gone: "Its transcript is no longer on this computer. This is what was read.",
  none: "Its transcript is no longer on this computer. This is what was read.",
  ended: "It ended and its transcript was stored compressed. This is what was read.",
  compressed: "It ended and its transcript was stored compressed. This is what was read.",
  earlier: "Couldn't load earlier messages.",
};

/** AJ-E3820 R3, R5: the last turn's review, as it asks for it: an
 * assistant turn that has ended, of a command-line App whose tool the
 * review job covers (the AI query says which). */
function reviewAskOf(model: SessionModel, last: TurnInfo | undefined, covers: readonly string[] | undefined): ReviewAsk | null {
  if (!last || last.speaker !== "assistant" || last.at_ms === null || model.conversationId === null) return null;
  if ((model.live && model.state.working) || heldByDesktopApp(model) || !covers?.includes(model.tool)) return null;
  return {
    session_id: model.sessionId,
    account_id: model.profileId,
    conversation_id: model.conversationId,
    until_ms: last.at_ms,
    ended: model.state.tone === "danger" ? "failed" : null,
  };
}

/** The space between two turns (`gap-6`, px). */
const TURN_GAP = 24;

/** Meta text: 7:1 or better on every surface, both themes. */
const META = "text-meta text-muted";

/** "1 key", "3 keys". */
function keysWords(count: number): string {
  return count === 1 ? "1 key" : `${count} keys`;
}

function openSettings(): void {
  window.dispatchEvent(new CustomEvent("aij:open-settings", { detail: { section: "last-messages" } }));
}

export function LastMessages({
  model,
  visible,
  remoteMac,
  onGoTo,
  source,
  title = "Conversation",
  head,
  asker,
}: {
  model: SessionModel;
  visible: boolean;
  remoteMac?: string | null;
  /** Go to it, from the question card (a live session). */
  onGoTo?: () => void;
  /** AJ-E1520: another conversation than the session's own (a
   * subagent's), followed the same way; it asks no one, so no question
   * card. */
  source?: FeedSource;
  /** The card's heading. */
  title?: string;
  /** Before the heading (a way back). */
  head?: ReactNode;
  /** Who the "you" side is, said over its turns ("The session"). */
  asker?: string;
}): JSX.Element {
  const own = useMemo(() => (model.conversationId === null ? null : sessionSource(model.profileId, model.conversationId)), [model.profileId, model.conversationId]);
  const { state: chat, showEarlier, retry } = useConversation({ source: remoteMac ? null : (source ?? own), visible: visible && !remoteMac });
  const speaker = speakerName(model.tool);
  const following = chat.status === "shown" && chat.subscription !== null && model.live && visible;
  // AJ-E3402: ⌘F and the Find button, while there is something to search.
  const { card, scroller, searchable, find, reveal } = useCardFind(chat, (source ?? own)?.key ?? null, !remoteMac && visible);
  return (
    // Sized to what it holds, at most the column's height (then its
    // messages scroll): a short conversation has its question card right
    // under its last message, never a void between them.
    // R2: its 22rem floor is for the stacked page only; beside the side
    // column it asks the session page's container (`@4xl/session`), not
    // the conversation switcher's narrower one, which kept the floor and
    // made the tab's section scroll on its own.
    <Card ref={card} className="reading flex min-h-[22rem] flex-initial flex-col overflow-hidden @4xl/session:min-h-0" data-testid="last-messages">
      <div className="flex flex-wrap items-center gap-x-3 gap-y-1 border-b border-hairline px-5 py-3.5">
        {head}
        <h3 className="min-w-0 max-w-full truncate text-section font-semibold text-ink">{title}</h3>
        {following && (
          // Not a state: the session's own is in the header alone (0.5.16:
          // "Live" here, with a dot, read as a third answer beside "Idle"
          // on the rail and "Done, review it" above it).
          <span className="inline-flex items-center gap-1.5 text-label font-medium text-muted" data-testid="last-messages-live" title="New messages appear here on their own">
            Updates as it's written
          </span>
        )}
        {chat.status === "shown" && (
          <span className={"ml-auto " + META} data-testid="last-messages-note">
            From its transcript · not saved
            {redacted(chat.turns) > 0 && ` · ${keysWords(redacted(chat.turns))} taken out`}
          </span>
        )}
        {searchable && <FindButton find={find} />}
      </div>
      {remoteMac ? (
        <Quiet testId="last-messages-remote">Open on {remoteMac} to read: its messages stay on that Mac.</Quiet>
      ) : model.conversationId === null ? (
        <Quiet>It hasn't written anything yet.</Quiet>
      ) : (
        <Body chat={chat} model={model} speaker={speaker} onShowEarlier={showEarlier} onRetry={retry} asker={asker} scroller={scroller} find={find} feedKey={(source ?? own)?.key ?? null} reveal={reveal} />
      )}
      {!remoteMac && !source && <Foot chat={chat} model={model} speaker={speaker} onGoTo={onGoTo} />}
    </Card>
  );
}

/** AJ-E3402: find over the card's turns, while there is something to
 * search (shown turns of a followed read). */
function useCardFind(chat: FeedState, feedKey: string | null, enabled: boolean) {
  const card = useRef<HTMLDivElement | null>(null);
  const scroller = useRef<HTMLDivElement | null>(null);
  const reveal = useRef<((id: string) => void) | null>(null);
  const searchable = enabled && chat.status === "shown" && chat.subscription !== null && chat.turns.length > 0;
  const find = useConversationFind({ feedKey, chat, card, scroller, enabled: searchable, reveal });
  return { card, scroller, searchable, find, reveal };
}

/** Under the turns: the question or the working line, then (AJ-E3403)
 * the composer for a session AI Juggler can answer, or (AJ-E3404) how
 * it can be answered. */
function Foot({ chat, model, speaker, onGoTo }: { chat: FeedState; model: SessionModel; speaker: string; onGoTo?: () => void }): JSX.Element {
  // The question card already says where to answer it and has Go to it:
  // the choice under it doesn't say so again (one place says where).
  const answeredAbove = model.live && model.state.asks && onGoTo !== undefined && appWords(model.places[0], model.tool) !== null;
  return (
    // J32, J34 (0.5.5): the turns keep their room. The question card and
    // the reply area take what they need up to what the turns leave
    // (`Body`'s floor), then scroll here, never squeezing the turns to a
    // sliver (22 px at 2000×1100 and 200 % zoom).
    <div className="flex min-h-0 shrink flex-col overflow-y-auto" data-testid="last-messages-foot">
      <Bottom chat={chat} model={model} speaker={speaker} onGoTo={onGoTo} />
      {/* AJ-E3404: a session AI Juggler can't send to (a
          conversation-index one too) has its choice in the same spot. */}
      <ReplyArea className="mx-auto w-full max-w-[800px] px-5 pb-4 pt-2" sessionId={model.sessionId} model={model} onGoTo={onGoTo} answeredAbove={answeredAbove} speaker={speaker} stateKey={`${model.live}:${model.state.working}:${model.state.asks}:${model.state.words}`} />
    </div>
  );
}

/** Keys or tokens taken out of what is shown. */
function redacted(turns: TurnInfo[]): number {
  return turns.reduce((sum, turn) => sum + turn.redacted, 0);
}

function Quiet({ children, testId, state }: { children: ReactNode; testId?: string; state?: string }): JSX.Element {
  return (
    <div className="flex flex-1 items-center justify-center px-6 py-10">
      <p className={"max-w-md text-center text-body leading-[1.5] text-muted"} data-testid={testId} data-state={state} role="status">
        {children}
      </p>
    </div>
  );
}

function Body({ chat, model, speaker, onShowEarlier, onRetry, asker, scroller, find, feedKey, reveal }: { chat: FeedState; model: SessionModel; speaker: string; onShowEarlier: () => void; onRetry: () => void; asker?: string; scroller: RefObject<HTMLDivElement | null>; find: ConversationFind; feedKey: string | null; reveal: RefObject<((id: string) => void) | null> }): JSX.Element {
  const turns = chat.turns;
  const last = newestTurn(chat);
  const list = useRef<HTMLOListElement | null>(null);
  // J20: the turns around the view only, the newest at the bottom.
  const { rows, win, toNewest, newestId } = useTurnWindow({ chat, feedKey, box: scroller, list, gap: TURN_GAP, lastKey: last ? `${last.id}:${last.revision}` : null, reveal });
  // A first read that passed a long stretch with no turn: read on.
  const further = chat.status === "shown" && turns.length === 0 && chat.earlier !== null;
  useEffect(() => {
    if (further && !chat.loadingEarlier) onShowEarlier();
  }, [further, chat.loadingEarlier, onShowEarlier]);

  const covers = useAiJob("review")?.covers;
  // AJ-E3401: the read these turns came from: a picture or a detail in
  // them is asked for by its offset into it.
  const feedRef = useMemo(() => (chat.subscription === null ? null : { subscription: chat.subscription, generation: chat.generation }), [chat.subscription, chat.generation]);
  if (turns.length === 0) return <Empty chat={chat} further={further} onRetry={onRetry} />;
  const reviewAsk = asker ? null : reviewAskOf(model, last, covers);
  const asksId = model.state.asks && last?.speaker === "assistant" ? last.id : null;
  const shown: JSX.Element[] = [];
  const draw = (index: number) => {
    const row = rows[index]!;
    if (row.kind === "gap") {
      shown.push(<LaterTurns key={rowKey(row)} rowKey={rowKey(row)} count={row.count} height={win.offsets[index + 1]! - win.offsets[index]! - (index < rows.length - 1 ? TURN_GAP : 0)} loading={chat.loadingLater} onShow={() => feedKey && void showLater(feedKey)} />);
      return;
    }
    const { turn } = row;
    shown.push(<Turn key={turn.id} turn={turn} tool={model.tool} speaker={speaker} layout={chat.layout} asks={turn.id === asksId} asker={asker} startedMs={row.before?.at_ms ?? null} working={model.live && model.state.working && turn.id === newestId} />);
  };
  for (let index = win.from; index < win.to; index += 1) draw(index);
  return (
    // J34: a floor for the turns (about five lines), so the question card
    // and the reply area under them scroll before the turns go.
    <div className="relative flex min-h-32 flex-1 flex-col" data-testid="last-messages-body">
      {chat.banner && BANNER[chat.banner] && (
        <p className={"border-b border-hairline bg-surface-2 px-5 py-2 " + META} role="status" data-testid="last-messages-banner" data-banner={chat.banner}>
          {BANNER[chat.banner]}
        </p>
      )}
      {find.open && <FindBar find={find} />}
      <div ref={scroller} onScroll={win.onScroll} className="min-h-0 flex-1 overflow-y-auto outline-none focus-visible:ring-1 focus-visible:ring-inset focus-visible:ring-accent/60" tabIndex={0} role="region" aria-label="Messages" data-testid="last-messages-scroll">
        <div className="mx-auto flex w-full max-w-[760px] flex-col gap-6 px-5 py-5">
          {chat.earlier !== null ? (
            <div className="flex justify-center">
              <Button size="md" variant="secondary" onClick={onShowEarlier} disabled={chat.loadingEarlier || chat.subscription === null} data-testid="last-messages-earlier">
                {chat.lookingFurther ? "Looking further back…" : chat.loadingEarlier ? "Loading earlier messages…" : "Show earlier messages"}
              </Button>
            </div>
          ) : (
            <p className={"text-center " + META} data-testid="last-messages-start">
              The start of the conversation
            </p>
          )}
          <FeedRefContext.Provider value={feedRef}>
          <ol ref={list} className="flex flex-col gap-6" style={{ paddingTop: win.padTop, paddingBottom: win.padBottom }} data-testid="last-messages-turns" data-turns-kept={turns.length + chat.tail.length} data-pages-below={chat.gap.length}>
            {shown}
          </ol>
          </FeedRefContext.Provider>
          {reviewAsk && (
            <div className="-mt-3 pl-9" data-testid="last-messages-review">
              <TurnReview key={`${last?.id}:${last?.revision}`} ask={reviewAsk} quote={false} />
            </div>
          )}
        </div>
      </div>
      {win.pill && <NewMessagesPill onClick={toNewest} testId="last-messages-new" />}
    </div>
  );
}

/** Before any turn was shown: loading (AJ-E1552: Still loading after
 * 3 s, an error with Retry at the deadline), a failure, or why there is
 * none. */
function Empty({ chat, further, onRetry }: { chat: FeedState; further: boolean; onRetry: () => void }): JSX.Element {
  const waiting = chat.status === "loading" || further;
  const { slow, timedOut } = useLoadDeadline(waiting, "the conversation");
  const state = chat.status === "failed" || timedOut ? "error" : waiting ? "loading" : "empty";
  return (
    <LoadingState
      state={state}
      slow={slow}
      what="the conversation"
      failed={chat.status === "failed" && chat.why ? `Couldn't read them: ${chat.why}` : undefined}
      skeleton={
        <output className="flex flex-1 flex-col gap-5 px-5 py-6" aria-label={further ? "Looking further back" : "Loading the conversation"} data-testid="last-messages-skeleton">
          <Bone className="ml-auto h-10 w-1/2 rounded-2xl" />
          <Bone className="h-16 w-3/4 rounded-2xl" />
          <Bone className="ml-auto h-8 w-1/3 rounded-2xl" />
        </output>
      }
      empty={<NoTurns chat={chat} />}
      onRetry={onRetry}
    >
      {null}
    </LoadingState>
  );
}

/** Why a conversation that answered shows no turn. */
function NoTurns({ chat }: { chat: FeedState }): JSX.Element {
  if (chat.status === "off") {
    return (
      <Quiet testId="last-messages-off">
        Last messages are off.{" "}
        <button type="button" onClick={openSettings} className="font-medium text-ink underline decoration-hairline underline-offset-2 outline-none hover:decoration-ink focus-visible:ring-1 focus-visible:ring-accent/60">
          Turn them on in Settings › Desktop apps
        </button>
        .
      </Quiet>
    );
  }
  return (
    <Quiet testId="last-messages-none" state={chat.status}>
      {NONE[chat.status] ?? "Its transcript holds no messages yet."}
    </Quiet>
  );
}

/** The question an asking turn ends on: its reply's last paragraph with a
 * "?", else its last paragraph, in plain words. Only the reply (0.3.4): a
 * "?" in the notes written while it worked isn't what it asks. */
export function questionOf(turn: TurnInfo | undefined): string | null {
  if (!turn || turn.speaker !== "assistant") return null;
  const { reply } = foldOf(turn);
  const text = reply ? reply.text : turn.blocks.filter((block) => block.kind === "text").map((block) => block.text).join("\n\n");
  const paragraphs = text
    .replace(/```[\s\S]*?```/g, "")
    .split(/\n\s*\n/)
    .map((paragraph) => plainWords(paragraph))
    .filter(Boolean);
  const asked = [...paragraphs].reverse().find((paragraph) => paragraph.includes("?"));
  return asked ?? paragraphs[paragraphs.length - 1] ?? null;
}

function Bottom({ chat, model, speaker, onGoTo }: { chat: FeedState; model: SessionModel; speaker: string; onGoTo?: () => void }): JSX.Element | null {
  if (!model.live) return null;
  const place = model.places[0];
  const app = appWords(place, model.tool);
  // Said only while it asks (the backlog: a working session's page said
  // "Answer it in ChatGPT" with nothing to answer).
  const answer = app && model.state.asks ? (
    <p className={META} data-testid="last-messages-answer">
      Answer it in {app}. Go to it brings {place?.label || app} to the front
      {picksInSidebar(place, model.tool) ? "; if another session is showing there, pick this one in its sidebar." : "."}
    </p>
  ) : null;
  const last = newestTurn(chat);
  const question = model.state.asks ? questionOf(last) : null;
  if (model.state.asks) {
    return (
      // 0.5.1 F66 (PAT-COLOR-2, PAT-SURF-1): a need card's tone with an
      // amber mark by its words; never an amber fill behind them or a line.
      // AJ-E3611: the question's one loud copy in the conversation (L2).
      <div className="bg-surface-2 px-5 py-4" data-testid="last-messages-asks" data-level={2}>
        <div className="mx-auto flex w-full max-w-[760px] flex-wrap items-start gap-x-4 gap-y-3">
          <div className="flex min-w-0 flex-1 basis-72 flex-col gap-1">
            <p className="flex items-center gap-1.5 text-meta font-semibold text-warning" data-testid="last-messages-asks-who">
              <span aria-hidden="true" className="level-mark" data-level={2} data-testid="last-messages-asks-mark" />
              {speaker} asks you
            </p>
            {question && (
              <p className="line-clamp-3 text-body leading-[1.5] text-ink" data-testid="last-messages-question">
                {question}
              </p>
            )}
            {answer}
          </div>
          {onGoTo && (
            <Button size="md" variant="primary" onClick={onGoTo} data-testid="last-messages-go-to" className="shrink-0">
              Go to it
              <IconGoTo width={14} height={14} aria-hidden="true" />
            </Button>
          )}
        </div>
      </div>
    );
  }
  // J32 (0.5.5): not asking, Go to it's hint isn't said here: the header
  // has Go to it, and the reply area's choice has it with its hint in
  // "What does this mean?". Only the working line stays.
  if (!model.state.working) return null;
  return (
    <div className="border-t border-hairline px-5 py-3" data-testid="last-messages-working">
      <div className="mx-auto flex w-full max-w-[760px] flex-col gap-1">
        {/* AJ-E3611 (D-117 rule 6): working is the calm picture (L0): a
            teal dot that breathes as it arrives, then holds still; the
            words in ink-2. Nothing loops while it runs. */}
        <p className="inline-flex items-center gap-2 text-body font-medium text-ink-2" role="status">
          <span aria-hidden="true" className="dot-live size-1.5 rounded-full bg-live" />
          {speaker} is working
        </p>
      </div>
    </div>
  );
}
