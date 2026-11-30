/**
 * AJ-E2303/E2307 — the body of a session AI Juggler drives (in place of
 * its terminal): how it runs, its open asks with the tool's own options,
 * its recent conversation (held in memory to show it, never stored: the
 * tool's transcript is the record), a message box, Interrupt, and Open in
 * terminal (a hand-over at the turn's end: one writer at a time).
 *
 * AJ-E2310: a session whose turn was cut off when AI Juggler stopped says
 * so, with Resume (its conversation resumed, nothing sent) and End.
 *
 * AJ-E3401 R5: its conversation is the same feed and the same turns the
 * session page draws (`ConversationTurn`), read from the transcript the
 * tool writes as it runs; only what the tool hasn't written yet (the
 * words streaming in) is this panel's own line under them. Before the
 * tool wrote anything, the runtime's own items stand in.
 */
import { useActionHost } from "../../components/ItemMenu";
import { useMemo, useRef, useState, type JSX, type RefObject } from "react";
import type { FeedState } from "../../lib/conversation-feed-state";
import { FeedRefContext } from "./feed-ref";
import { Turn } from "./ConversationTurn";
import { speakerName } from "./model";
import { sessionSource, useConversation } from "./useConversation";
import { useStickToBottom } from "./useStickToBottom";
import { NewMessagesPill } from "./NewMessagesPill";
import { FindBar, FindButton } from "./FindBar";
import { useConversationFind, type ConversationFind } from "./useConversationFind";
import type { RuntimeViewInfo } from "../../lib/ipc/runtime";
import { Button, Card } from "../../components/primitives";
import { AskCard } from "../../components/AskCard";
import { errorText } from "../../lib/bridge";
import type { InstanceInfo } from "../../types/generated/InstanceInfo";
import type { LimitWindowInfo } from "../../types/generated/LimitWindowInfo";
import { runtimeEnd, runtimeHandover, runtimeInterrupt, runtimeResume, runtimeSend, useRuntimeView } from "../../lib/ipc/runtime";
import { useFolderTrust } from "../../components/FolderTrustAsk";
import { messagesTyping } from "../../lib/ipc/messages";
import { resetsWords } from "../../lib/time-words";
import { noteStop, turnNotes } from "../../lib/turn-words";

const ITEM_WORDS: Record<string, string> = {
  user_message: "You",
  agent_message: "Agent",
  command: "Ran",
  file_change: "Changed",
  tool: "Used",
  note: "Note",
  // E18 (D-29): a turn a delivered message started.
  delivered: "Message",
};

const STATE_WORDS: Record<string, string> = {
  working: "Working",
  idle: "Idle",
  asks_you: "Asks you",
  cut_off: "Cut off",
  ended: "Ended",
};

/** A limit window's name: its length, and its model when it is a week on
 * one model only ("Weekly (Opus)", as Claude's own usage page writes it),
 * never read as the account's week (AJ-E2311 item 8). */
function windowName(w: LimitWindowInfo): string {
  const length = w.window_mins === 300 ? "5 hours" : w.window_mins === 10080 ? "Weekly" : w.window_mins ? `${w.window_mins} min` : w.id;
  return w.model ? `${length} (${w.model})` : length;
}

export function DrivenPanel({
  session,
  onOpenSession,
  view: given,
}: {
  session: InstanceInfo;
  onOpenSession?: (id: string) => void;
  /** Its runtime as its page reads it (one read for the page and this
   * card: they say the same model); read here when not given. */
  view?: RuntimeViewInfo | null;
}): JSX.Element {
  const own = useRuntimeView(given === undefined ? session.id : null);
  const view = given === undefined ? own : given;
  const host = useActionHost();
  const runtime = view?.runtime ?? session.runtime ?? null;
  const [text, setText] = useState("");
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  // Lab 2: the tool's folder-trust question before its terminal opens.
  const trust = useFolderTrust();
  const act = (what: string, run: () => Promise<unknown>) => {
    setBusy(what);
    setError(null);
    void run().then(
      () => setBusy(null),
      (cause) => {
        setBusy(null);
        setError(errorText(cause));
      },
    );
  };
  // F-rc3f-5: notes and the turn's error in words, never a tool's code;
  // the line under the box only while nothing came after it.
  const notes = turnNotes(session.id, runtime, view?.items ?? []);
  // R5: the conversation from the feed, once the tool has written it.
  const source = useMemo(
    () => (session.account_id && session.conversation_id ? sessionSource(session.account_id, session.conversation_id) : null),
    [session.account_id, session.conversation_id],
  );
  const { state: chat } = useConversation({ source, visible: true });
  const fromFeed = chat.status === "shown" && chat.turns.length > 0;
  // AJ-E3402: ⌘F and Find over the same turns the session page draws.
  const card = useRef<HTMLDivElement | null>(null);
  const list = useRef<HTMLOListElement | null>(null);
  const find = useConversationFind({ feedKey: source?.key ?? null, chat, card, scroller: list, enabled: fromFeed && chat.subscription !== null });
  const cutOff = runtime?.cut_off ?? null;
  const state = cutOff ? "cut_off" : runtime?.state ?? null;
  // Ended, or cut off: nothing to send to until Resume.
  const ended = state === "ended" || cutOff !== null;
  return (
    <Card ref={card} className="flex min-h-[280px] flex-1 flex-col gap-3 p-4" data-testid="driven-panel">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex min-w-0 flex-col">
          <span className="text-label text-ink" data-testid="runtime-line">
            Runs through {runtime?.label ?? "its tool's protocol"}
            {runtime?.beta ? " (Beta)" : ""}
          </span>
          <span className="text-label text-muted">
            {state ? STATE_WORDS[state] ?? state : "Starting"}
            {view?.model ? ` · ${view.model}` : ""}
          </span>
        </div>
        <div className="flex items-center gap-1.5">
          {fromFeed && chat.subscription !== null && <FindButton find={find} />}
          {state === "working" && (
            <Button
              size="sm"
              variant="secondary"
              disabled={busy !== null}
              onClick={() =>
                act("interrupt", () => {
                  const undo = noteStop(session.id, "interrupt");
                  return runtimeInterrupt(session.id).catch((cause: unknown) => {
                    undo();
                    throw cause;
                  });
                })
              }
            >
              Interrupt
            </Button>
          )}
          {!ended && (
            <Button
              size="sm"
              variant="secondary"
              disabled={busy !== null}
              title="Waits for the turn to end, then continues this conversation in its own terminal."
              data-testid="open-in-terminal"
              onClick={() =>
                act("handover", async () => {
                  if (!(await trust.confirm(session.launch_recipe_id, session.cwd))) return;
                  const next = await runtimeHandover(session.id, "terminal");
                  onOpenSession?.(next.session_id);
                })
              }
            >
              {busy === "handover" ? "Waiting for the turn to end…" : "Open in terminal"}
            </Button>
          )}
        </div>
      </div>
      {cutOff && (
        <div className="flex flex-wrap items-center gap-2 rounded-lg border border-hairline bg-surface-2 p-3" data-testid="runtime-cut-off">
          <p className="min-w-0 flex-1 text-label text-ink">{cutOff}. Resume continues the conversation and sends nothing.</p>
          <Button size="sm" variant="primary" disabled={busy !== null} data-testid="runtime-resume" onClick={() => act("resume", () => runtimeResume(session.id).then((next) => onOpenSession?.(next.session_id)))}>
            {busy === "resume" ? "Resuming…" : "Resume"}
          </Button>
          <Button size="sm" variant="ghost" disabled={busy !== null} data-testid="runtime-end" onClick={() => act("end", () => runtimeEnd(session.id))}>
            End it
          </Button>
        </div>
      )}
      {runtime?.limits && runtime.limits.length > 0 && (
        <p className="text-label text-muted" data-testid="runtime-limits">
          {runtime.limits
            .map((w) => `${windowName(w)}: ${Math.round(w.used_pct)}% used${w.resets_at_ms ? `, ${resetsWords(w.resets_at_ms)}` : ""}`)
            .join(" · ")}
          {!runtime.limits.some((w) => w.window_mins === 300) && " · no 5-hour limit reported"}
        </p>
      )}
      {(runtime?.asks ?? []).map((ask) => (
        <AskCard key={ask.id} ask={ask} />
      ))}
      {fromFeed ? (
        <DrivenTurns chat={chat} tool={session.provider} working={runtime?.state === "working"} streaming={view?.streaming ?? null} list={list} find={find} />
      ) : (
        <DrivenItems items={notes.items} streaming={view?.streaming ?? null} />
      )}
      {!fromFeed && view?.written === true && view.items.length === 0 && !view.streaming && session.conversation_id && host.openConversationById && (
        // The RC walk: a conversation continued here (Run in AI Juggler,
        // Resume) showed a blank page; its earlier turns are the tool's.
        // Only once its tool has written it (the rc3h walk: offered before
        // any turn, it opened a conversation with nothing in it).
        <p className="text-meta text-ink-2" data-testid="driven-earlier">
          Earlier turns are in its conversation.{" "}
          <button type="button" className="font-medium text-accent-hi underline-offset-2 hover:underline" onClick={() => host.openConversationById?.(session.account_id ?? "", session.conversation_id!, session.project_id ?? null)}>
            Show them
          </button>
        </p>
      )}
      {!ended && (
        <form
          className="flex items-center gap-2"
          onSubmit={(event) => {
            event.preventDefault();
            const message = text.trim();
            if (!message) return;
            act("send", () => runtimeSend(session.id, message).then(() => (setText(""), void messagesTyping(session.id, false))));
          }}
        >
          <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
            aria-label={runtime?.can_steer ? "Add to the running turn" : "Message"}
            placeholder={runtime?.can_steer ? "Add to what it's doing…" : "Message…"}
            className="h-9 min-w-0 flex-1 rounded-lg border border-hairline bg-surface-2 px-3 text-meta text-ink outline-none focus:border-accent/60"
            value={text}
            disabled={busy !== null || state === "asks_you"}
            onChange={(event) => {
              // E18: a delivered message waits while you type here.
              const next = event.target.value;
              if ((next.trim() !== "") !== (text.trim() !== "")) void messagesTyping(session.id, next.trim() !== "");
              setText(next);
            }}
          />
          <Button type="submit" size="md" variant="primary" disabled={busy !== null || !text.trim() || state === "asks_you"}>
            Send
          </Button>
        </form>
      )}
      {notes.standing && (
        <p className={"text-label " + (notes.standing.yours ? "text-muted" : "text-warning")} data-testid="runtime-error">
          {notes.standing.text}
        </p>
      )}
      {trust.element}
      {error && (
        <p role="alert" className="text-label text-danger">
          {error}
        </p>
      )}
    </Card>
  );
}

/** AJ-E3401 R5: the conversation as the session page draws it (one
 * renderer), following the newest turn unless the reader scrolled up;
 * the words still streaming in, which the tool hasn't written yet, under
 * the turns. */
export function DrivenTurns({ chat, tool, working, streaming, list: given, find }: { chat: FeedState; tool: string; working: boolean; streaming: string | null; list?: RefObject<HTMLOListElement | null>; find?: ConversationFind }): JSX.Element {
  const own = useRef<HTMLOListElement | null>(null);
  const list = given ?? own;
  const turns = chat.turns;
  const last = turns[turns.length - 1];
  const { onScroll, pill, toBottom } = useStickToBottom(list, {
    firstId: turns[0]?.id ?? null,
    lastKey: last ? `${last.id}:${last.revision}:${turns.length}:${streaming?.length ?? 0}` : null,
  });
  const feedRef = useMemo(() => (chat.subscription === null ? null : { subscription: chat.subscription, generation: chat.generation }), [chat.subscription, chat.generation]);
  const speaker = speakerName(tool);
  return (
    <FeedRefContext.Provider value={feedRef}>
      <div className="relative flex min-h-0 flex-col">
        {find?.open && <FindBar find={find} />}
        <ol ref={list} onScroll={onScroll} className="flex max-h-[420px] flex-col gap-5 overflow-y-auto pr-1" aria-label="Recent conversation" data-testid="driven-turns">
          {turns.map((turn, index) => (
            <Turn key={turn.id} turn={turn} tool={tool} speaker={speaker} layout={chat.layout} asks={false} startedMs={turns[index - 1]?.at_ms ?? null} working={working && index === turns.length - 1} />
          ))}
          {streaming && (
            <li className="pl-9 text-meta whitespace-pre-wrap break-words text-muted" aria-live="polite" data-testid="driven-streaming">
              {streaming}
            </li>
          )}
        </ol>
        {pill && <NewMessagesPill onClick={toBottom} testId="driven-new" className="bottom-2" />}
      </div>
    </FeedRefContext.Provider>
  );
}

/** The recent conversation, following the newest output as it grows
 * unless the reader scrolled up (then a "New messages" pill takes them
 * down): the conversation's own scroll rule (rc27 live pass 2: the page
 * stayed put as a driven session's turns came in). */
export function DrivenItems({ items, streaming }: { items: RuntimeViewInfo["items"]; streaming: string | null }): JSX.Element {
  const list = useRef<HTMLOListElement | null>(null);
  const keyOf = (index: number) => `${items[index]?.at_ms ?? 0}-${index}`;
  const { onScroll, pill, toBottom } = useStickToBottom(list, {
    firstId: items.length > 0 ? keyOf(0) : null,
    lastKey: items.length > 0 || streaming ? `${items.length}:${streaming?.length ?? 0}` : null,
  });
  return (
    <div className="relative flex min-h-0 flex-col">
      <ol ref={list} onScroll={onScroll} className="flex max-h-[420px] flex-col gap-1.5 overflow-y-auto" aria-label="Recent conversation" data-testid="driven-items">
        {items.map((item, index) => (
          <li key={keyOf(index)} data-turn-id={keyOf(index)} className="flex gap-2 text-label">
            <span className="w-14 shrink-0 text-label uppercase tracking-wider text-muted">{ITEM_WORDS[item.kind] ?? item.kind}</span>
            <span className={"min-w-0 whitespace-pre-wrap break-words " + (item.kind === "command" ? "font-mono text-label text-ink" : "text-ink")}>{item.text}</span>
          </li>
        ))}
        {streaming && (
          <li className="flex gap-2 text-label" aria-live="polite">
            <span className="w-14 shrink-0 text-label uppercase tracking-wider text-muted">Agent</span>
            <span className="min-w-0 whitespace-pre-wrap break-words text-muted">{streaming}</span>
          </li>
        )}
      </ol>
      {pill && <NewMessagesPill onClick={toBottom} testId="driven-new" className="bottom-2" />}
    </div>
  );
}
