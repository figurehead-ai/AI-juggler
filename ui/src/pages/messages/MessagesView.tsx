/**
 * E18 (AJ-E1802) — a pool's messages, or a session's: its threads on the
 * left (newest first, a page at a time, searchable), the open thread as a
 * conversation on the right, and a new message. A pool whose messages are
 * paused (by you, or because two agents kept answering each other or one
 * kept sending past its limit) says so at the top, with Resume.
 *
 * The same rows and fold patterns as the rest of the app; nothing here
 * reaches a session but your own Deliver. 0.5.5 J20 (S7): the threads
 * are read through the shared windowed list (only the threads in view
 * drawn, at most 10 pages kept, read again by cursor).
 */
import { useCallback, useEffect, useState, type JSX } from "react";
import { Button } from "../../components/primitives";
import { errorText } from "../../lib/bridge";
import { usePagedState } from "../../lib/paged-state";
import { useWindowedPages, type PageRequest } from "../../lib/paged";
import { WindowedList } from "../../components/WindowedList";
import { LoadingState } from "../../components/LoadingState";
import { ago } from "../../lib/time-words";
import {
  FOCUS_THREAD,
  messagesSearch,
  messagesSetPool,
  messagesThreads,
  onMessagesChanged,
  takeFocusedThread,
  type MessageInfo,
  type ThreadInfo,
  type PauseInfo,
} from "../../lib/ipc/messages";
import { Compose, type Member } from "./Compose";
import { ThreadView } from "./ThreadView";
import { THREAD_WORDS } from "./words";
import { SELECTED } from "../../components/controls/selected";

function ThreadRow({ thread, selected, now, onOpen }: { thread: ThreadInfo; selected: boolean; now: number; onOpen: () => void }): JSX.Element {
  return (
      <button
        type="button"
        onClick={onOpen}
        aria-current={selected ? "true" : undefined}
        className={
          "flex w-full min-w-0 flex-col gap-0.5 rounded-lg px-3 py-2.5 text-left outline-none transition-colors focus-visible:ring-1 focus-visible:ring-accent/60 " +
          (selected ? SELECTED : "hover:bg-surface-2")
        }
        data-testid="thread-row"
        data-state={thread.state}
      >
        <span className="flex min-w-0 items-baseline gap-2">
          <span className={"min-w-0 flex-1 truncate text-body text-ink " + (thread.unread > 0 ? "font-semibold" : "font-medium")}>{thread.subject}</span>
          <span className="shrink-0 text-label text-muted">{ago(thread.updated_at_ms, now)}</span>
        </span>
        <span className="flex min-w-0 items-center gap-2">
          <span className="min-w-0 flex-1 truncate text-meta text-muted">
            {thread.last_from}: {thread.last_line}
          </span>
          {thread.state !== "open" && <span className="shrink-0 text-label font-medium text-warning">{THREAD_WORDS[thread.state]}</span>}
          {thread.unread > 0 && (
            <span className="shrink-0 rounded-full bg-accent px-1.5 text-label font-semibold text-white" aria-label={`${thread.unread} new for you`}>
              {thread.unread}
            </span>
          )}
        </span>
      </button>
  );
}

type ViewProps = {
  /** The pool whose messages these are (and where you write). */
  poolId: string;
  /** Only this session's threads (its page). */
  sessionId?: string;
  members: Member[];
  now: number;
  /** A session's page writes to that session only. */
  composeTo?: string;
};

/** F-rc3g-13: the open thread, its list, search and draft belong to one
 * pool's or one session's page. A page opened in place of another (the
 * same page component, another session) starts afresh, never showing the
 * thread the page before had open beside a list that doesn't hold it. */
export function MessagesView(props: ViewProps): JSX.Element {
  return <ScopedMessages key={`${props.poolId}|${props.sessionId ?? ""}`} {...props} />;
}

/** The thread a page shows from its list: the open one while the list
 * holds it (or it was asked for by name: a Needs you card, a task, the
 * one you just wrote, which a list may not hold yet), else the newest. */
export function threadToShow(open: string | null, listed: readonly ThreadInfo[], asked: string | null): string | null {
  if (open !== null && (open === asked || listed.some((thread) => thread.id === open))) return open;
  return listed[0]?.id ?? null;
}

function ScopedMessages({ poolId, sessionId, members, now, composeTo }: ViewProps): JSX.Element {
  const [open, setOpen] = useState<string | null>(takeFocusedThread);
  // The thread asked for by name, shown even before a list holds it.
  const [asked, setAsked] = useState(open);
  const ask = (thread: string) => {
    setAsked(thread);
    setOpen(thread);
  };
  const [writing, setWriting] = useState(false);
  const [query, setQuery] = useState("");
  const [hitsFor, setFound] = useState<{ words: string; hits: MessageInfo[] } | null>(null);
  const [error, setError] = useState<string | null>(null);
  // The pool's paused state rides on the first page of its threads.
  const [paused, setPaused] = useState<PauseInfo | null>(null);
  const fetchPage = useCallback(
    (request: PageRequest) =>
      messagesThreads(sessionId ? { sessionId } : { poolId }, request.cursor).then((page) => {
        if (request.cursor === null) setPaused(page.paused);
        return { items: page.threads, next_cursor: page.next, total: null };
      }),
    [poolId, sessionId],
  );
  const list = useWindowedPages<ThreadInfo>(`messages-threads:${poolId}:${sessionId ?? ""}`, fetchPage, { pageSize: 30, keyOf: (thread) => thread.id });
  const { refresh } = list;
  useEffect(() => onMessagesChanged(refresh), [refresh]);
  const setPool = (pause: boolean) => void messagesSetPool(poolId, pause).then((page) => (setPaused(page.paused), refresh()), (cause) => setError(errorText(cause)));

  // E19: a task's thread, asked for while this tab is already open. Taken
  // a moment later, once a link that also opens another page has: that
  // page's own Messages starts on it then, and this one never takes it.
  useEffect(() => {
    let timer = 0;
    const take = () => {
      window.clearTimeout(timer);
      timer = window.setTimeout(() => {
        const thread = takeFocusedThread();
        if (!thread) return;
        setAsked(thread);
        setOpen(thread);
        setWriting(false);
      }, 0);
    };
    window.addEventListener(FOCUS_THREAD, take);
    return () => {
      window.clearTimeout(timer);
      window.removeEventListener(FOCUS_THREAD, take);
    };
  }, []);

  useEffect(() => {
    const words = query.trim();
    if (!words) return undefined;
    let alive = true;
    const timer = window.setTimeout(() => void messagesSearch(poolId, words).then((hits) => alive && setFound({ words, hits }), () => undefined), 200);
    return () => {
      alive = false;
      window.clearTimeout(timer);
    };
  }, [query, poolId]);
  // The hits are the words typed now's, or none.
  const found = query.trim() && hitsFor?.words === query.trim() ? hitsFor.hits : null;

  const threads = list.items;
  // Once its list is read, the open thread is one it holds.
  const selected = list.loading ? open : threadToShow(open, threads, asked);
  // The open thread follows what is shown (state set while drawing: React
  // draws again at once, before anything is painted).
  if (selected !== open) setOpen(selected);
  const shown = found ? threads.filter((t) => found.some((m) => m.thread_id === t.id)) : threads;
  const read = usePagedState({ ...list, items: shown }, "the threads");
  return (
    <div className="flex w-full min-w-0 max-w-[1440px] flex-col gap-4" data-testid="messages-view">
      {paused && (
        <div className="flex flex-wrap items-center gap-3 rounded-xl border border-warning/35 bg-warning-soft/60 px-4 py-3" role="status" data-testid="messages-paused">
          <p className="min-w-0 flex-1 text-body text-ink">
            <span className="font-semibold">Messages in this pool are paused</span> — {paused.reason}. No agent can send or be woken until you resume them.
          </p>
          <Button size="sm" variant="primary" onClick={() => setPool(false)} data-testid="messages-resume">
            Resume messages
          </Button>
        </div>
      )}
      <div className="grid min-w-0 gap-4 lg:grid-cols-[minmax(280px,360px)_minmax(0,1fr)]">
        <aside className="flex min-w-0 flex-col gap-2" aria-label="Threads">
          <div className="flex items-center gap-2">
            <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
              type="search"
              aria-label="Search messages"
              placeholder="Search messages"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              className="h-9 min-w-0 flex-1 rounded-lg border border-hairline bg-surface-2 px-3 text-meta text-ink outline-none focus:border-accent/60"
            />
            <Button size="md" variant="primary" onClick={() => setWriting(true)} data-testid="messages-new">
              New message
            </Button>
          </div>
          <LoadingState
            state={read.state}
            slow={read.slow}
            what="the threads"
            skeleton={
              <output className="flex flex-col gap-2" aria-label="Loading the threads" data-testid="threads-skeleton">
                {[0, 1, 2].map((n) => (
                  <span key={n} className="h-14 rounded-lg bg-skeleton motion-safe:animate-pulse" />
                ))}
              </output>
            }
            empty={
              <p className="rounded-lg border border-dashed border-hairline px-3 py-4 text-meta text-ink-2" data-testid="messages-empty">
                {found ? "No message has those words." : sessionId ? "No messages to or from this session yet." : "No messages yet. When agents here write to each other or to you, their threads show here."}
              </p>
            }
            onRetry={refresh}
          >
            <WindowedList
              list={{ ...list, items: shown, hasMore: list.hasMore && !found }}
              keyOf={(thread) => thread.id}
              label="Threads"
              empty={null}
              rowHeight={58}
              maxHeight="min(36rem, 70vh)"
              bare
              testId="thread-list"
              renderRow={(thread) => <ThreadRow thread={thread} now={now} selected={!writing && thread.id === selected} onOpen={() => (setOpen(thread.id), setWriting(false))} />}
            />
          </LoadingState>
          {!paused && !sessionId && (
            <button type="button" className="self-start text-label text-muted underline decoration-hairline underline-offset-2 hover:text-ink" onClick={() => setPool(true)} data-testid="messages-pause">
              Pause this pool's messages
            </button>
          )}
          {error && (
            <p role="alert" className="text-meta text-danger">
              {error}
            </p>
          )}
        </aside>
        <div className="min-w-0 rounded-xl border border-hairline bg-surface p-4">
          {writing || (selected === null && !list.loading) ? (
            <div className="flex flex-col gap-3">
              <h3 className="text-[16px] font-semibold text-ink">New message</h3>
              <Compose
                poolId={poolId}
                members={members}
                to={composeTo}
                onSent={(sent) => {
                  setWriting(false);
                  ask(sent.thread.id);
                }}
                onCancel={selected ? () => setWriting(false) : undefined}
              />
            </div>
          ) : selected ? (
            <ThreadView key={selected} threadId={selected} poolId={poolId} members={members} now={now} />
          ) : null}
        </div>
      </div>
    </div>
  );
}
