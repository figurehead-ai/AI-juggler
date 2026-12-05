/**
 * AJ-E1007 — replay an ended or archived Instance, read-only: its
 * conversation, what happened to it (status changes and lifecycle steps),
 * the switches it took part in and its processes.
 *
 * 0.5.1 F79: the conversation is drawn with the session page's own
 * conversation view (ADR-0024's `Turn`: your words on the right, the
 * agent's on the left under its mark and name), read-only: no composer,
 * nothing to send. Its facts are said in plain words, times as "2 h ago"
 * (the date on hover); no checksum, process roles, ledger states or
 * fidelity codes on screen.
 *
 * 0.5.5 J20 (S5): the conversation comes a page at a time from the
 * stored transcript (`instance_replay_page`, the session page's reader
 * and redaction), never the whole file in one answer, and is drawn as
 * the session page draws it: only the turns in view mounted, at most 10
 * pages kept, earlier ones as the top nears.
 */
import { useEffect, useMemo, useRef, useState, type JSX, type ReactNode } from "react";
import { errorText } from "../lib/bridge";
import { instanceReplay, instanceReplayPage } from "../lib/ipc/session-history";
import type { ReplayInfo } from "../types/generated/ReplayInfo";
import type { FeedSource } from "../lib/conversation-store";
import { useConversation } from "../pages/session/useConversation";
import { rowKey, useTurnWindow } from "../pages/session/useTurnWindow";
import { LaterTurns } from "../pages/session/LaterTurns";
import { showLater } from "../lib/conversation-store";
import { cliAppName } from "../lib/app-name";
import { byteSize } from "../lib/compact";
import { statusWords } from "../lib/status-words";
import { agoWords } from "../lib/time-words";
import { Turn } from "../pages/session/ConversationTurn";
import { speakerName } from "../pages/session/model";
import { Button } from "./primitives";
import { DialogFrame, DialogOverlay } from "./DialogFrame";

const LIFECYCLE: Record<string, string> = { reviewed: "Marked reviewed", archived: "Archived", unarchived: "Back from the archive", resumed: "Resumed", relaunched: "Relaunched" };

/** A step of its history in words ("Ended", "Archived"). */
function stepWords(event: { kind: string; what: string }): string {
  if (event.kind === "lifecycle") return LIFECYCLE[event.what] ?? event.what.charAt(0).toUpperCase() + event.what.slice(1).replace(/_/g, " ");
  return statusWords(event.what);
}

const CARRIED: Record<string, string> = {
  F0: "with handover notes",
  F1: "with the full story, fresh start",
  F2: "as the same conversation in another app",
  F3: "as the same conversation in another app",
  F4: "continuing exactly",
};

/** A switch it took part in ("Came from Codex CLI · Personal, with the
 * full story, fresh start"); one that didn't finish says so. */
function switchWords(step: ReplayInfo["lineage"][number]): string {
  const app = cliAppName(step.other_provider, step.other_account);
  const how = step.fidelity ? CARRIED[step.fidelity] : undefined;
  const head = `${step.direction === "in" ? "Came from" : "Went on to"} ${app}`;
  if (step.state === "failed") return `${head}: the switch didn't finish`;
  if (step.state === "rolled_back") return `${head}: the switch was undone`;
  return how ? `${head}, ${how}` : head;
}

/** A process it ran, in words ("The session's own process ended cleanly"). */
function processWords(process: ReplayInfo["processes"][number]): string {
  const who = process.role === "root" ? "The session's own process" : process.role === "helper" ? "A process the session started" : "A process";
  if (process.state === "running") return `${who} is running`;
  const how: Record<string, string> = { clean: "ended cleanly", reaped: "was cleaned up by AI Juggler", stopped: "was stopped", crashed: "crashed", killed: "was ended by the system" };
  return `${who} ${(process.exit_kind && how[process.exit_kind]) ?? "ended"}`;
}

/** When, in words; the date and time on hover. */
function When({ ms, now }: { ms: number; now: number }): JSX.Element {
  const date = new Date(ms);
  return (
    <time dateTime={date.toISOString()} title={date.toLocaleString([], { dateStyle: "medium", timeStyle: "short" })} className="shrink-0 tabular-nums text-muted">
      {agoWords(ms, now)}
    </time>
  );
}

function Facts({ id, title, children }: { id: string; title: string; children: ReactNode }): JSX.Element {
  return (
    <section aria-labelledby={id} className="flex flex-col gap-1.5">
      <h4 id={id} className="text-meta font-semibold text-ink">
        {title}
      </h4>
      {children}
    </section>
  );
}

export function ReplayDialog({ sessionId, tool = "", onClose }: { sessionId: string; /** Its tool: the agent's name and mark in the conversation. */ tool?: string; onClose: () => void }): JSX.Element {
  const [replay, setReplay] = useState<ReplayInfo | null>(null);
  const [error, setError] = useState<string | null>(null);
  const closeRef = useRef<HTMLButtonElement | null>(null);
  // Its times are read against when it opened.
  const [now] = useState(() => Date.now());
  useEffect(() => {
    instanceReplay(sessionId)
      .then(setReplay)
      .catch((cause) => setError(errorText(cause)));
  }, [sessionId]);
  useEffect(() => {
    closeRef.current?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);
  const speaker = tool ? speakerName(tool) : "Agent";
  return (
    <DialogOverlay className="fixed inset-0 z-50 flex items-stretch justify-center bg-black/60 p-4 backdrop-blur-sm">
      <DialogFrame
        role="dialog"
        aria-modal="true"
        aria-labelledby="replay-title"
        data-testid="replay-dialog"
        sheet
        className="h-full max-w-6xl rounded-xl bg-surface shadow-card"
        headerClassName="flex flex-wrap items-center gap-x-3 gap-y-1 px-5 pb-3 pt-4"
        header={
          <>
            <span className="flex min-w-0 flex-1 flex-col gap-0.5">
              <h3 id="replay-title" className="text-section font-semibold text-ink">
                Replay
              </h3>
              {replay && (
                <span className="text-meta text-muted" data-testid="replay-proof">
                  {replay.transcript_path ? `Read-only: the conversation as it was stored · ${byteSize(replay.bytes)}` : "Read-only: no conversation was stored for it"}
                </span>
              )}
            </span>
            {/* Its one way out, the kit's secondary; Escape closes it too. */}
            <Button ref={closeRef} size="sm" variant="secondary" onClick={onClose} aria-keyshortcuts="Escape" data-testid="replay-close">
              Close
            </Button>
          </>
        }
        bodyClassName="flex min-h-0 flex-col gap-3 px-5 pb-5"
      >
        {error && (
          <p role="alert" className="text-meta text-ink">
            {error}
          </p>
        )}
        {replay && (
          <div className="grid min-h-0 flex-1 grid-cols-1 gap-4 lg:grid-cols-[minmax(0,1fr)_17rem]">
            <ReplayTurns sessionId={sessionId} tool={tool} speaker={speaker} stored={replay.transcript_path !== null} />
            <div className="flex min-h-0 flex-col gap-5 overflow-y-auto text-meta">
              <Facts id="replay-history" title="What happened">
                <ol className="flex flex-col gap-1" data-testid="replay-history-list">
                  {/* Two steps that read the same ("Starting", then running: both "Working") are said once. */}
                  {replay.history.filter((event, index, all) => index === 0 || stepWords(event) !== stepWords(all[index - 1]!)).map((event, index) => (
                    <li key={index} className="flex justify-between gap-3">
                      <span className="text-ink">{stepWords(event)}</span>
                      <When ms={event.at_ms} now={now} />
                    </li>
                  ))}
                </ol>
              </Facts>
              <Facts id="replay-lineage" title="Switches">
                {replay.lineage.length === 0 ? (
                  <p className="text-ink-2">Never switched.</p>
                ) : (
                  <ul className="flex flex-col gap-1" data-testid="replay-lineage-list">
                    {replay.lineage.map((step, index) => (
                      <li key={index} className="text-ink">
                        {switchWords(step)}
                      </li>
                    ))}
                  </ul>
                )}
              </Facts>
              <Facts id="replay-processes" title="Processes">
                {replay.processes.length === 0 ? (
                  <p className="text-ink-2">No record: AI Juggler keeps one for 7 days after a process ends.</p>
                ) : (
                  <ul className="flex flex-col gap-1" data-testid="replay-process-list">
                    {replay.processes.map((process, index) => (
                      <li key={index} className="flex justify-between gap-3">
                        <span className="text-ink">{processWords(process)}</span>
                        <When ms={process.last_seen_ms} now={now} />
                      </li>
                    ))}
                  </ul>
                )}
              </Facts>
            </div>
          </div>
        )}
      </DialogFrame>
    </DialogOverlay>
  );
}

/** Turns kept between the store and the page (the session page's gap). */
const TURN_GAP = 24;

/** Replays opened in this window (each its own read). */
let replayOpens = 0;

/** J20: the stored conversation, a page at a time, windowed. */
function ReplayTurns({ sessionId, tool, speaker, stored }: { sessionId: string; tool: string; speaker: string; stored: boolean }): JSX.Element {
  // Each open reads afresh (a replay kept from an earlier open is never
  // merged into this one).
  const [opened] = useState(() => (replayOpens += 1));
  const source = useMemo<FeedSource>(
    () => ({
      key: `replay\u0000${sessionId}\u0000${opened}`,
      follow: async (max) => {
        const page = await instanceReplayPage(sessionId, null, max);
        // Stored, not followed: no subscription on the backend (0 here).
        return { state: page.state, subscription: page.state === "shown" ? 0 : null, generation: page.generation, revision: 0, layout: "stretches", turns: page.turns, earlier: page.earlier, status: null, skipped: 0 };
      },
      earlier: (before, max) => instanceReplayPage(sessionId, before, max),
    }),
    [sessionId, opened],
  );
  const { state: chat, showEarlier } = useConversation({ source: stored ? source : null, visible: true });
  const box = useRef<HTMLElement | null>(null);
  const list = useRef<HTMLOListElement | null>(null);
  const { rows, win } = useTurnWindow({ chat, feedKey: stored ? source.key : null, box, list, gap: TURN_GAP, lastKey: null });
  const shown: JSX.Element[] = [];
  for (let index = win.from; index < win.to; index += 1) {
    const row = rows[index]!;
    if (row.kind === "gap") shown.push(<LaterTurns key={rowKey(row)} rowKey={rowKey(row)} count={row.count} height={win.offsets[index + 1]! - win.offsets[index]! - TURN_GAP} loading={chat.loadingLater} onShow={() => void showLater(source.key)} />);
    else shown.push(<Turn key={row.turn.id} turn={row.turn} tool={tool} speaker={speaker} layout={chat.layout} asks={false} startedMs={row.before?.at_ms ?? null} working={false} />);
  }
  const empty = !stored || (chat.status !== "loading" && chat.turns.length === 0 && chat.earlier === null);
  return (
    <section ref={box} onScroll={win.onScroll} className="min-h-[240px] overflow-y-auto rounded-card bg-surface-2" aria-label="The conversation, read-only" data-testid="replay-transcript">
      {empty ? (
        <p className="p-5 text-body text-muted" data-testid="replay-empty">
          Nothing to replay: the conversation is empty or wasn't stored.
        </p>
      ) : (
        <div className="mx-auto flex w-full max-w-[760px] flex-col gap-6 px-5 py-5">
          {chat.earlier !== null ? (
            <div className="flex justify-center">
              <Button size="md" variant="secondary" onClick={showEarlier} disabled={chat.loadingEarlier} data-testid="replay-earlier">
                {chat.loadingEarlier ? "Loading earlier messages…" : "Show earlier messages"}
              </Button>
            </div>
          ) : (
            chat.turns.length > 0 && <p className="text-center text-meta text-muted">The start of the conversation</p>
          )}
          <ol ref={list} className="flex flex-col gap-6" style={{ paddingTop: win.padTop, paddingBottom: win.padBottom }} data-testid="replay-turns" data-turns-kept={chat.turns.length + chat.tail.length}>
            {shown}
          </ol>
        </div>
      )}
    </section>
  );
}
