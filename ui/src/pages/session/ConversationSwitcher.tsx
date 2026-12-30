/**
 * 0.3.4 — beside a session's conversation, on its left, who works for it,
 * so one click drills in and Esc comes back. The Subagents tab's tree in a
 * narrow column, from the same read, in the same words
 * (`pages/subagents/TreeParts`): "This session" (the main agent, its own
 * conversation or terminal) at the root, then
 *
 * - **Working now**: its subagents and the sessions it started that work
 *   now, theirs nested under them, each opening its conversation here;
 * - **Waiting for you**: the sessions it started that wait for you;
 * - **Paused**: the ones that stopped partway, out of usage;
 * - **Finished**: the latest, folded while something works, then the
 *   Subagents tab for all of them.
 *
 * Shown only when there's something besides the conversation; a narrow
 * page gets it above the conversation instead.
 *
 * AJ-E1551: nothing moves after it appears. Whether the tree shows is
 * decided from what is already known on the first frame (the rows last
 * read for this session, else the rail's count), and while they are read
 * the column is a skeleton at its final width; the conversation never
 * slides over when they arrive.
 */
import { useCallback, useEffect, useMemo, useState, type JSX, type ReactNode } from "react";
import { Button } from "../../components/primitives";
import { useActionHost } from "../../components/ItemMenu";
import { useConversations } from "../../lib/conversations";
import type { StartedSessionInfo } from "../../types/generated/StartedSessionInfo";
import { subagentsFollow, type SubagentInfo, type SubagentRowInfo } from "../../lib/ipc/subagents";
import { showTab } from "../PageShell";
import { Elbows, factsOf, KindMark, KindTag, StateWords } from "../subagents/TreeParts";
import { sessionName } from "../subagents/words";
import { HEADINGS, titleOf } from "../subagents/words";
import { LastMessages } from "./LastMessages";
import { fromConversation, type SessionModel } from "./model";
import type { FeedSource } from "./useConversation";
import { knownHasSubagents } from "./useSubagents";
import { SELECTED } from "../../components/controls/selected";
import { rootOf } from "./root-row";
import { SwitcherLoading, useSwitcherLists, type SwitcherLists } from "./switcher-lists";

type Picked = { kind: "own" } | { kind: "subagent"; agent: SubagentInfo } | { kind: "started"; session: StartedSessionInfo };

/** `ownWords`: what the session's own pane is ("Its terminal", "Its
 * conversation"), under "This session" in the list. */
export function ConversationSwitcher({ model, visible, own, ownWords = "Its main conversation" }: { model: SessionModel; visible: boolean; own: ReactNode; ownWords?: string }): JSX.Element {
  const [round, setRound] = useState(0);
  const lists = useSwitcherLists(model, visible);
  const [picked, setPicked] = useState<Picked>({ kind: "own" });
  const back = useCallback(() => setPicked({ kind: "own" }), []);
  useEffect(() => {
    if (picked.kind === "own") return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !event.defaultPrevented) back();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [picked.kind, back]);
  // AJ-E1551: before its lists are read, the tree's column is reserved on
  // what's already known (a skeleton at its final width), never added
  // after a read pushes the conversation over.
  const listed = lists.known && lists.summary !== null;
  const any = lists.known ? listed : knownHasSubagents(model.profileId, model.conversationId);
  // The session's own pane stays mounted while another is shown (hidden):
  // a terminal is never rebuilt and replayed, a conversation keeps where it
  // was scrolled, and Back is instant.
  const ownPane = (
    <div hidden={picked.kind !== "own"} className="flex min-h-0 min-w-0 flex-1 flex-col" data-testid="switcher-own-pane">
      {own}
    </div>
  );
  // One tree whether or not there's a list (its slot stays, empty), so the
  // own pane is never remounted when the list arrives or goes.
  return (
    <div className="@container flex min-h-0 flex-1 flex-col" data-testid={any ? "conversation-switcher" : undefined}>
      {/* In one column (a narrow page) the list stands above the
          conversation at its own height and the page scrolls: held to the
          page's height, the grid squeezed the scrolling list to its border
          (0.3.5). Side by side, both fit the page. */}
      <div className={"grid grid-cols-1 gap-3 " + (any ? "@xl:min-h-0 @xl:flex-1 @xl:grid-cols-[12rem_minmax(0,1fr)]" : "min-h-0 flex-1")}>
        {any ? (
          <SwitcherLoading listed={listed} round={round} onRetry={() => (setRound((n) => n + 1), lists.refresh())}>
            <SwitcherList model={model} ownWords={ownWords} picked={picked} onPick={setPicked} lists={lists} />
          </SwitcherLoading>
        ) : null}
        <div className={"flex min-w-0 flex-col " + (any ? "min-h-[28rem] @xl:min-h-0" : "min-h-0 flex-1")}>
          {ownPane}
          {picked.kind === "subagent" && <SubagentPane model={model} agent={picked.agent} onBack={back} />}
          {picked.kind === "started" && <StartedPane session={picked.session} onBack={back} />}
        </div>
      </div>
    </div>
  );
}

/** What a row opens here. */
function pickOf(row: SubagentRowInfo): Picked | null {
  return row.agent ? { kind: "subagent", agent: row.agent } : row.session ? { kind: "started", session: row.session } : null;
}

/** One pick's name: a subagent's id is its session's own. */
function nameOf(picked: Picked): string {
  if (picked.kind === "own") return "own";
  return picked.kind === "subagent" ? `a:${picked.agent.session?.conversation_id ?? ""}/${picked.agent.id}` : `s:${picked.session.conversation_id}`;
}

function SwitcherList({ model, ownWords, picked, onPick, lists }: { model: SessionModel; ownWords: string; picked: Picked; onPick: (next: Picked) => void; lists: SwitcherLists }): JSX.Element {
  const { working, workingTotal, left, leftTotal, waiting, waitingTotal, paused, pausedTotal, finished, finishedTotal } = lists;
  // Folded while something works; with nothing working it is what there is
  // to see, so it opens on it. Decided once: it never opens by itself.
  const [doneOpen, setDoneOpen] = useState(() => working.length + left.length + waiting.length + paused.length === 0);
  const current = nameOf(picked);
  const leaf = (row: SubagentRowInfo, flat = false) => {
    const pick = pickOf(row);
    return pick && <Leaf key={row.key} row={row} flat={flat} picked={nameOf(pick) === current} onClick={() => onPick(pick)} />;
  };
  const shownOf = (rows: readonly SubagentRowInfo[]) => rows.filter((row) => !row.context).length;
  return (
    <nav aria-label="This session and who works for it" className="flex max-h-40 min-h-0 flex-col overflow-y-auto rounded-card border border-hairline p-1.5 @xl:max-h-none @xl:rounded-none @xl:border-0 @xl:p-0 @xl:pr-1" data-testid="switcher-list">
      <Root model={model} picked={picked.kind === "own"} onClick={() => onPick({ kind: "own" })} meta={ownWords} />
      {workingTotal > 0 && (
        <Heading words={HEADINGS.working!} count={workingTotal} testId="switcher-working">
          {working.map((row) => leaf(row))}
          {workingTotal > shownOf(working) && <MoreLine words={`All ${workingTotal.toLocaleString()} working in Subagents ›`} testId="switcher-working-all" />}
        </Heading>
      )}
      {([[HEADINGS.left!, left, leftTotal, "switcher-left"], [HEADINGS.waiting!, waiting, waitingTotal, "switcher-waiting"], [HEADINGS.paused!, paused, pausedTotal, "switcher-paused"]] as const).map(([words, rows, total, testId]) =>
        rows.length === 0 ? null : (
          <Heading key={testId} words={words} count={total} testId={testId}>
            {rows.map((row) => leaf(row))}
            {total > shownOf(rows) && <MoreLine words={`All ${total.toLocaleString()} in Subagents ›`} testId={`${testId}-all`} />}
          </Heading>
        ),
      )}
      {finishedTotal > 0 && (
        <section className="flex flex-col gap-0.5 pt-2" data-testid="switcher-done">
          <button
            type="button"
            aria-expanded={doneOpen}
            onClick={() => setDoneOpen((open) => !open)}
            className="flex w-full items-center gap-1.5 rounded px-1 py-0.5 text-left text-label font-semibold text-ink-2 outline-none hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60"
            data-testid="switcher-done-toggle"
          >
            <svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true" className={"shrink-0 transition-transform " + (doneOpen ? "rotate-90" : "")}>
              <path d="M9 6l6 6-6 6" />
            </svg>
            {HEADINGS.finished} · {finishedTotal.toLocaleString()}
          </button>
          {doneOpen && (
            <ul className="flex flex-col">
              {finished.map((row) => leaf(row, true))}
              <MoreLine words="See all in Subagents ›" testId="switcher-all" />
            </ul>
          )}
        </section>
      )}
    </nav>
  );
}

/** A quiet heading, how many it counts, then its rows. */
function Heading({ words, count, testId, children }: { words: string; count: number; testId: string; children: ReactNode }): JSX.Element {
  return (
    <section className="flex flex-col gap-0.5 pt-2" data-testid={testId}>
      <h3 className="px-1 text-label font-semibold text-ink-2">
        {words} · {count.toLocaleString()}
      </h3>
      <ul className="flex flex-col">{children}</ul>
    </section>
  );
}

/** A list's last line: the rest, on the Subagents tab. */
function MoreLine({ words, testId }: { words: string; testId: string }): JSX.Element {
  return (
    <li className="flex">
      <Elbows guides={[]} last at={14} />
      <button type="button" onClick={() => showTab("subagents")} className="min-h-6 min-w-0 flex-1 rounded px-1.5 py-1 text-left text-label text-accent-hi underline-offset-2 outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60" data-testid={testId}>
        {words}
      </button>
    </li>
  );
}

/** The session itself: the main agent every row hangs from. */
function Root({ model, picked, onClick, meta }: { model: SessionModel; picked: boolean; onClick: () => void; meta: string }): JSX.Element {
  const { look, works } = rootOf(model.state, model.live);
  return (
    <button
      type="button"
      aria-current={picked ? "true" : undefined}
      onClick={onClick}
      className={
        "flex w-full min-w-0 items-start gap-2 rounded-lg px-1.5 py-1.5 text-left outline-none transition-colors focus-visible:ring-1 focus-visible:ring-accent/60 " +
        (picked ? SELECTED : "text-ink-2 hover:bg-surface-2/60 hover:text-ink")
      }
      data-testid="switcher-own"
    >
      <span className="mt-[3px] flex">
        <KindMark kind="main" works={works} size={12} />
      </span>
      <span className="flex min-w-0 flex-col gap-0.5">
        <span className="line-clamp-2 break-words text-meta font-semibold leading-[1.35] text-ink">This session</span>
        <span className="flex flex-wrap items-center gap-x-1.5">
          <KindTag kind="main" />
          <StateWords look={look} narrow />
        </span>
        <span className="text-label font-normal text-muted">{meta}</span>
      </span>
    </button>
  );
}

/** One row, in the tab's words: its lines, its kind's mark, its name, its
 * kind and its state. `flat`: listed by itself (what finished). */
function Leaf({ row, flat, picked, onClick }: { row: SubagentRowInfo; flat: boolean; picked: boolean; onClick: () => void }): JSX.Element | null {
  const facts = factsOf(row);
  if (!facts) return null;
  return (
    <li className={"flex " + (row.context ? "opacity-60" : "")}>
      <Elbows guides={flat ? [] : row.guides} last={!flat && row.last} at={14} />
      <button
        type="button"
        aria-current={picked ? "true" : undefined}
        onClick={onClick}
        title={facts.name}
        className={
          "flex min-w-0 flex-1 items-start gap-1.5 rounded-lg px-1.5 py-1 text-left outline-none transition-colors focus-visible:ring-1 focus-visible:ring-accent/60 " +
          (picked ? SELECTED : "text-ink-2 hover:bg-surface-2/60 hover:text-ink")
        }
        data-testid={facts.kind === "session" ? "switcher-session" : "switcher-subagent"}
      >
        <span className="mt-[3px] flex">
          <KindMark kind={facts.kind} works={facts.works} size={12} />
        </span>
        <span className="flex min-w-0 flex-col gap-0.5">
          <span className="line-clamp-2 break-words text-meta font-medium leading-[1.35]">{facts.name}</span>
          <span className="flex flex-wrap items-center gap-x-1.5">
            <KindTag kind={facts.kind} type={facts.type} />
            <StateWords look={facts.look} narrow />
          </span>
        </span>
      </button>
    </li>
  );
}

function BackButton({ onBack, label }: { onBack: () => void; label: string }): JSX.Element {
  return (
    <Button size="sm" variant="ghost" onClick={onBack} data-testid="switcher-back" aria-label={label} aria-keyshortcuts="Escape">
      <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
        <path d="M15 6l-6 6 6 6" />
      </svg>
      Back
    </Button>
  );
}

/** A subagent's conversation in the session's own chat view. */
function SubagentPane({ model, agent, onBack }: { model: SessionModel; agent: SubagentInfo; onBack: () => void }): JSX.Element {
  // One of a started session's is read in that session.
  const conversationId = agent.session?.conversation_id ?? model.conversationId ?? "";
  const profileId = agent.session?.account_id ?? model.profileId;
  const running = agent.status === "running";
  const reader = useMemo<FeedSource>(
    () => ({ key: `${profileId}\u0000${conversationId}\u0000${agent.id}`, follow: (max, onDelta) => subagentsFollow(profileId, conversationId, agent.id, max, onDelta) }),
    [profileId, conversationId, agent.id],
  );
  // Its own state: followed while it runs; it asks no one.
  const sub = useMemo<SessionModel>(() => ({ ...model, live: (agent.session !== null || model.live) && running, state: { ...model.state, asks: false, working: running } }), [model, agent.session, running]);
  return <LastMessages key={reader.key} model={sub} visible source={reader} title={titleOf(agent)} asker="The session asked" head={<BackButton onBack={onBack} label="Back to this session's conversation" />} />;
}

/** A session it started: its conversation here, and its own page a click away. */
function StartedPane({ session, onBack }: { session: StartedSessionInfo; onBack: () => void }): JSX.Element {
  const { all } = useConversations();
  const host = useActionHost();
  const found = all.find((c) => c.tool === session.tool && c.id === session.conversation_id && (session.account_id === null || c.account_id === session.account_id));
  const model = useMemo(() => (found ? fromConversation(found) : null), [found]);
  if (!found || !model) {
    return (
      <div className="flex flex-col items-start gap-3 rounded-card border border-hairline bg-surface p-5" data-testid="switcher-started-missing">
        <BackButton onBack={onBack} label="Back to this session's conversation" />
        <p className="text-body text-ink-2">{session.title || "This session"} isn't in this computer's list of conversations yet. It shows here once its tool has written it.</p>
      </div>
    );
  }
  return (
    <LastMessages
      key={found.id}
      model={model}
      visible
      title={sessionName(session)}
      head={
        <span className="flex items-center gap-1">
          <BackButton onBack={onBack} label="Back to this session's conversation" />
          {host.openConversation && (
            <Button size="sm" variant="secondary" onClick={() => host.openConversation?.(found)} data-testid="switcher-open-page">
              Open its page
            </Button>
          )}
        </span>
      }
    />
  );
}
