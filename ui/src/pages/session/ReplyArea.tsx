/**
 * AJ-E3403 — the reply area under a conversation: where the input would
 * be, the composer for a session AI Juggler can answer (driven, its own
 * terminal, or continued here), whatever route its caps name: a route an
 * adapter declares for a desktop app (D-66) arrives the same way, with no
 * branch per app here. AJ-E3404: any other session (`route: null`, or one
 * AI Juggler didn't start) gets its choice in this same spot
 * (`ReplyHeld`: why, Go to, Continue here…). AJ-E3405's quick-reply sheet
 * holds this same area: one composer, one answer path.
 *
 * The caps are read again when the session's state changes (its
 * `stateKey`: working, asking, ended) and when a driven runtime changes.
 * What was typed stays while the route comes and goes: Go to copies it.
 */
import { useEffect, useState, type JSX } from "react";
import { onRuntimeChanged } from "../../lib/ipc/runtime";
import { replyCaps, type ReplyCapsInfo, type ReplySentInfo } from "../../lib/ipc/reply";
import { focusHandover } from "../../lib/handover-focus";
import { Composer } from "./Composer";
import { ReplyHeld } from "./ReplyHeld";
import type { SessionModel } from "./model";

/** How `sessionId` can be answered now (null while read, or none). */
function useReplyCaps(sessionId: string | null, stateKey: string): ReplyCapsInfo | null {
  const [caps, setCaps] = useState<{ id: string; caps: ReplyCapsInfo; read: string } | null>(null);
  const [bump, setBump] = useState(0);
  // What it was read for: the session, its state, the runtime's changes.
  const read = `${stateKey}:${bump}`;
  useEffect(() => {
    if (!sessionId) return undefined;
    let live = true;
    void replyCaps(sessionId).then(
      (found) => live && setCaps({ id: sessionId, caps: found, read }),
      () => undefined,
    );
    return () => {
      live = false;
    };
  }, [sessionId, read]);
  useEffect(() => {
    if (!sessionId) return undefined;
    return onRuntimeChanged((ids) => {
      if (ids === null || ids.includes(sessionId)) setBump((n) => n + 1);
    });
  }, [sessionId]);
  return caps && caps.id === sessionId ? caps.caps : null;
}

/** What was typed for `key`, kept while its route comes and goes. */
function useDraft(key: string): [string, (text: string) => void] {
  const [draft, setDraft] = useState<{ key: string; text: string }>({ key, text: "" });
  return [draft.key === key ? draft.text : "", (text) => setDraft((now) => (now.key === key && now.text === text ? now : { key, text }))];
}

export function ReplyArea({
  sessionId,
  speaker,
  stateKey,
  onSent,
  className = "",
  model,
  onGoTo,
  onContinue,
  answeredAbove = false,
  focusOnOpen = false,
}: {
  sessionId: string | null;
  speaker: string;
  /** Changes when the session's state does (caps read again). */
  stateKey: string;
  onSent?: (sent: ReplySentInfo) => void;
  className?: string;
  /** AJ-E3404: the session, for the choice when it has no route; none:
   * nothing in that case (the driven panel, whose session always has one). */
  model?: SessionModel;
  /** AJ-E3404: the page's own Go to, by the session's id. */
  onGoTo?: () => void;
  /** AJ-E3404: Continue here…; by default the page's own Switch account…
   * (its switch list, by the session's switch key), CLI Apps first. */
  onContinue?: () => void;
  /** AJ-E3404: the question card above already says where to answer it
   * and has Go to it: the choice keeps only Continue here…. */
  answeredAbove?: boolean;
  /** AJ-E3405: the quick-reply sheet puts the keyboard in the box. */
  focusOnOpen?: boolean;
}): JSX.Element | null {
  const caps = useReplyCaps(sessionId, stateKey);
  const [draft, setDraft] = useDraft(sessionId ?? model?.switchSource ?? "");
  if (sessionId && caps?.route) {
    return (
      <div className={className} data-testid="reply-area" data-route={caps.route}>
        <Composer key={sessionId} sessionId={sessionId} caps={caps} speaker={speaker} onSent={onSent} initial={draft} onDraft={setDraft} focusOnOpen={focusOnOpen} />
      </div>
    );
  }
  // Still reading how it can be answered: nothing yet (no flash of the choice).
  if (!model || (sessionId && caps === null)) return null;
  const switchKey = model.switchSource;
  return (
    // Empty when the choice folds to nothing (the question card above has it all).
    <div className={`${className} empty:hidden`} data-testid="reply-area" data-route="none">
      <ReplyHeld model={model} draft={draft} onGoTo={onGoTo} answeredAbove={answeredAbove} onContinue={onContinue ?? (() => void focusHandover(switchKey, { cliFirst: true }))} />
    </div>
  );
}
