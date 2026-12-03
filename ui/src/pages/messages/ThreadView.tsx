/**
 * E18 (AJ-E1802, AJ-E1803) — one thread, as a conversation: the session
 * page's chat bubbles (yours on the right), each message's kind, its
 * time, and where it is for each recipient. Deliver, where a recipient's
 * session runs in AI Juggler and hasn't got it yet, puts it in as that
 * session's next prompt, between turns (Claude Code in AI Juggler's
 * terminal too, typed at its idle prompt, D-29). Any other terminal is
 * never typed into: it reads its messages on its next turn.
 *
 * A message held for your OK has its answers on it (`heldChoices`,
 * D-139: Allow and deliver, one press; Allow, deliver later; Always allow
 * here from the second time; Deny), the same command the canvas card and
 * Needs you answer with (the rc19 walk: it only said "Waits on your OK").
 * One a chain paused at the hop limit has Deliver and Don't deliver, as
 * Home's card does (the rc3h walk: the thread only offered Resume).
 *
 * The header pauses, stops or resumes the thread (resuming resets its
 * count of agent messages in a row). Earlier messages load a page at a
 * time; a reply goes at the bottom. 0.5.5 J20 (S6): read through the
 * shared paged list (at most 10 pages kept, the ones let go read again by
 * their cursor) and drawn through the shared window (only the messages in
 * view mounted).
 */
import { useCallback, useEffect, useMemo, useRef, useState, type JSX } from "react";
import { usePagedState } from "../../lib/paged-state";
import { useWindowedPages, type PageRequest } from "../../lib/paged";
import { useListWindow } from "../../lib/use-list-window";
import { LoadingState } from "../../components/LoadingState";
import { loadingPart } from "../../lib/lazy";
import { Button } from "../../components/primitives";
import { Pill } from "../../components/Pill";
import { errorText } from "../../lib/bridge";
import {
  messagesAnswer,
  messagesDeliver,
  messagesSetThread,
  messagesThread,
  onMessagesChanged,
  useMessageNeeds,
  type MessageInfo,
  type MessageNeedInfo,
  type ThreadPage,
} from "../../lib/ipc/messages";
import { Compose, type Member } from "./Compose";
import { KIND_WORDS, THREAD_WORDS, heldChoices, hopWords, recipientWords, when, type HeldAnswer } from "./words";

type Answer = HeldAnswer;

/** Each answer's test id (the first is the one to press). */
const ANSWER_TEST_ID: Record<HeldAnswer, string> = {
  deliver: "message-allow-deliver",
  once: "message-allow-once",
  always: "message-allow-always",
  deny: "message-deny",
};

/** A held message's answers, one group per ask that holds it. */
function HeldAnswers({ asks, busy, onAnswer }: { asks: MessageNeedInfo[]; busy: boolean; onAnswer: (askId: string, answer: Answer) => void }): JSX.Element {
  return (
    <div className="flex flex-col gap-1.5">
      {asks.map((ask) => {
        const choices =
          ask.kind === "deliver"
            ? [
                { id: "once" as const, label: "Deliver" },
                { id: "deny" as const, label: "Don't deliver" },
              ]
            : heldChoices(ask, "Always allow here");
        return (
          <fieldset key={ask.key} className="m-0 flex flex-wrap items-center gap-1.5 border-0 p-0" aria-label={`Answer: ${ask.title}`} data-testid="message-held-answers">
            {choices.map((choice, index) => (
              <Button key={choice.id} size="sm" variant={index === 0 ? "secondary" : "ghost"} disabled={busy} onClick={() => ask.ask_id && onAnswer(ask.ask_id, choice.id)} data-testid={ANSWER_TEST_ID[choice.id]}>
                {choice.label}
              </Button>
            ))}
          </fieldset>
        );
      })}
    </div>
  );
}

function Bubble({ message, now, onDeliver, busy, held, onAnswer }: { message: MessageInfo; now: number; onDeliver: (recipient: string) => void; busy: boolean; held: MessageNeedInfo[]; onAnswer: (askId: string, answer: Answer) => void }): JSX.Element {
  const you = message.from_kind === "user";
  const asks = message.kind === "question" && message.recipients.some((r) => r.name === "You");
  return (
    <li className={"flex max-w-[min(88%,720px)] flex-col gap-1.5 " + (you ? "ml-auto items-end" : "items-start")} data-row-key={message.id} data-testid="message-bubble" data-from={message.from_kind}>
      <div className={"flex flex-wrap items-baseline gap-x-2 gap-y-0.5 " + (you ? "justify-end" : "")}>
        {/* 0.5.1 F66: an ask is said by its amber mark and name, not a fill. */}
        <span className={"inline-flex items-center gap-1.5 text-meta font-semibold " + (asks ? "text-warning" : "text-ink")} data-testid="message-from">
          {asks && <span aria-hidden="true" className="level-mark" data-level={2} data-testid="message-ask-mark" />}
          {message.from_name}
        </span>
        {message.kind !== "note" && <span className="text-label text-muted">{KIND_WORDS[message.kind] ?? message.kind}</span>}
        <span className="text-label text-muted">{when(message.at_ms, now)}</span>
        {!you && <span className="text-label text-muted">· an agent</span>}
      </div>
      <p
        className={
          "whitespace-pre-wrap break-words rounded-2xl border px-3.5 py-2.5 text-body leading-relaxed text-ink " +
          (you ? "border-transparent bg-accent-soft" : "border-hairline bg-surface-2")
        }
        data-testid="message-body"
      >
        {message.body}
      </p>
      {message.redacted > 0 && (
        <span className="text-label text-muted" data-testid="message-redacted">
          {message.redacted === 1 ? "1 secret withheld" : `${message.redacted} secrets withheld`}, as you chose for handovers
        </span>
      )}
      <ul className={"flex flex-col gap-1 " + (you ? "items-end" : "items-start")} aria-label="Where it is for each recipient">
        {message.recipients
          .filter((r) => !(you && r.name === "You"))
          .map((recipient) => (
            <li key={recipient.id} className="flex flex-wrap items-center gap-2 text-label text-muted" data-testid="message-recipient" data-state={recipient.state}>
              {recipient.name === "You" ? (
                <span className={recipient.state === "unread" ? "font-medium text-warning" : ""}>{recipientWords(recipient.state, recipient.name)}</span>
              ) : (
                <span>
                  To <span className="text-ink">{recipient.name}</span> · {recipientWords(recipient.state, recipient.name)}
                </span>
              )}
              {recipient.deliverable && (
                <Button size="sm" variant="secondary" disabled={busy} title={recipient.how} onClick={() => onDeliver(recipient.id)} data-testid="message-deliver">
                  Deliver
                  <span className="sr-only"> to {recipient.name}</span>
                </Button>
              )}
            </li>
          ))}
      </ul>
      {held.length > 0 && <HeldAnswers asks={held} busy={busy} onAnswer={onAnswer} />}
    </li>
  );
}

/** A message's height before it's drawn (px). */
const BUBBLE_PX = 96;

export function ThreadView({ threadId, poolId, members, now }: { threadId: string; poolId: string; members: Member[]; now: number }): JSX.Element {
  const [thread, setThread] = useState<ThreadPage["thread"] | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // Its pages newest first, each page's messages newest first: Load more
  // reads the older ones; the thread itself rides on the newest page.
  const fetchPage = useCallback(
    (request: PageRequest) =>
      // Its first read is a loading part (lib/lazy): a capture waits for it.
      (request.cursor === null ? loadingPart(messagesThread(threadId)) : messagesThread(threadId, request.cursor)).then((page) => {
        if (request.cursor === null) setThread(page.thread);
        return { items: [...page.messages].reverse(), next_cursor: page.earlier, total: null };
      }),
    [threadId],
  );
  const list = useWindowedPages<MessageInfo>(`messages-thread:${threadId}`, fetchPage, { pageSize: 30, keyOf: (message) => message.id });
  // AJ-E1552: the thread's own read failure, and its Retry.
  const shown = usePagedState({ ...list, loading: list.loading || (thread === null && list.error === null), items: thread ? [thread] : [] }, "this thread");
  const { refresh } = list;
  useEffect(() => onMessagesChanged(refresh), [refresh]);
  const shownPage = useCallback((next: ThreadPage) => {
    setThread(next.thread);
    refresh();
  }, [refresh]);
  // The asks that hold a message here (Needs you's list, kept current).
  const needs = useMessageNeeds();
  // Oldest first, as a conversation reads.
  const messages = useMemo(() => [...list.items].reverse(), [list.items]);
  const listRef = useRef<HTMLOListElement | null>(null);
  const box = useRef<HTMLElement | null>(null);
  const keys = useMemo(() => messages.map((message) => message.id), [messages]);
  const estimate = useCallback(() => BUBBLE_PX, []);
  const win = useListWindow({ keys, estimate, gap: 16, edge: "top", box, own: false, list: listRef, keyAttr: "rowKey" });

  const act = (run: () => Promise<ThreadPage>) => {
    setBusy(true);
    setError(null);
    void run().then(
      (next) => {
        setBusy(false);
        shownPage(next);
      },
      (cause) => {
        setBusy(false);
        setError(errorText(cause));
      },
    );
  };
  const answer = (askId: string, choice: Answer) => {
    setBusy(true);
    setError(null);
    void messagesAnswer(askId, choice).then(
      () => setBusy(false),
      (cause) => {
        setBusy(false);
        setError(errorText(cause));
      },
    );
  };
  const asksOf = (messageId: string) => needs.filter((need) => (need.kind === "ask" || need.kind === "deliver") && need.ask_id !== null && need.message_id === messageId);
  if (!thread) {
    return (
      <LoadingState
        state={shown.state}
        slow={shown.slow}
        what="this thread"
        skeleton={
          <output className="flex flex-col gap-3 p-4" aria-label="Loading the thread" data-testid="thread-skeleton">
            <span className="h-12 w-2/3 rounded-2xl bg-skeleton motion-safe:animate-pulse" />
            <span className="ml-auto h-10 w-1/2 rounded-2xl bg-skeleton motion-safe:animate-pulse" />
          </output>
        }
        empty={null}
        onRetry={refresh}
      >
        {null}
      </LoadingState>
    );
  }
  const hops = hopWords(thread.hop, thread.hop_cap);
  const skipped = list.skipped ?? 0;
  const drawn: JSX.Element[] = [];
  for (let index = win.from; index < win.to; index += 1) {
    const message = messages[index]!;
    drawn.push(<Bubble key={message.id} message={message} now={now} busy={busy} held={asksOf(message.id)} onAnswer={answer} onDeliver={(recipient) => act(() => messagesDeliver(message.id, recipient))} />);
  }
  return (
    <section className="flex min-w-0 flex-col gap-4" aria-labelledby={`thread-${thread.id}`} data-testid="thread-view">
      <header className="flex flex-wrap items-start justify-between gap-3 border-b border-hairline/60 pb-3">
        <div className="flex min-w-0 flex-col gap-1">
          <h3 id={`thread-${thread.id}`} className="text-[16px] font-semibold text-ink">
            {thread.subject}
          </h3>
          <p className="text-meta text-ink-2">
            {thread.people.join(", ")}
            {thread.pool_name ? ` · in “${thread.pool_name}”` : ""}
          </p>
          <div className="flex flex-wrap items-center gap-2 pt-0.5">
            {thread.state !== "open" && <Pill tone={thread.state === "stopped" ? "danger" : "warning"}>{THREAD_WORDS[thread.state] ?? thread.state}</Pill>}
            {hops && (
              <Pill tone="neutral" wrap testId="thread-hops">
                {hops}
              </Pill>
            )}
          </div>
        </div>
        <div className="flex items-center gap-1.5">
          {thread.state === "open" ? (
            <>
              <Button size="sm" variant="secondary" disabled={busy} onClick={() => act(() => messagesSetThread(thread.id, "paused"))} data-testid="thread-pause">
                Pause
              </Button>
              <Button size="sm" variant="ghost" disabled={busy} onClick={() => act(() => messagesSetThread(thread.id, "stopped"))} data-testid="thread-stop">
                Stop
              </Button>
            </>
          ) : (
            <Button size="sm" variant="primary" disabled={busy} onClick={() => act(() => messagesSetThread(thread.id, "open"))} data-testid="thread-resume">
              Resume
            </Button>
          )}
        </div>
      </header>
      {thread.state !== "open" && thread.state_reason && (
        // 0.5.1 F66 (PAT-COLOR-2, PAT-SURF-1): tone and an amber mark,
        // never an amber fill behind the words or an outline.
        <p className="rounded-lg bg-surface-2 px-3 py-2 text-meta text-ink" data-testid="thread-why">
          <span aria-hidden="true" className="level-mark mr-2 align-middle" data-level={thread.state === "stopped" ? 3 : 2} data-testid="thread-why-mark" />
          {THREAD_WORDS[thread.state]}: {thread.state_reason}. {thread.state === "paused" ? "No agent can write here or be woken by it until you resume it." : "Agents can't write here any more."}
        </p>
      )}
      {list.hasMore && (
        <Button size="sm" variant="ghost" className="self-center" onClick={list.loadMore} disabled={list.loadingMore} data-testid="thread-earlier">
          {list.loadingMore ? "Loading earlier messages…" : "Show earlier messages"}
        </Button>
      )}
      <ol ref={listRef} className="flex flex-col gap-4" style={{ paddingTop: win.padTop, paddingBottom: win.padBottom }} aria-label={`Messages in ${thread.subject}`} data-messages-kept={messages.length}>
        {drawn}
      </ol>
      {skipped > 0 && list.loadBefore && (
        <Button size="sm" variant="ghost" className="self-center" onClick={list.loadBefore} disabled={list.loadingBefore} data-testid="thread-later">
          {list.loadingBefore ? "Loading later messages…" : "Show later messages"}
        </Button>
      )}
      <p className="text-label text-muted">An agent's message is its own words: it can't approve anything or change settings.</p>
      {error && (
        <p role="alert" className="text-meta text-danger">
          {error}
        </p>
      )}
      {thread.state !== "stopped" && <Compose poolId={poolId} members={members} threadId={thread.id} onSent={shownPage} />}
    </section>
  );
}
