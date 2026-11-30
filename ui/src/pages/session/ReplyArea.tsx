/**
 * AJ-E3403 — the reply area under a conversation: where the input would
 * be, the composer for a session AI Juggler can answer (driven, its own
 * terminal, or continued here). Nothing for any other session: AJ-E3404
 * puts its choice (Go to app and respond, Continue here as CLI) in this
 * same spot, keyed by the same caps (`route: null`).
 *
 * The caps are read again when the session's state changes (its
 * `stateKey`: working, asking, ended) and when a driven runtime changes.
 */
import { useEffect, useState, type JSX } from "react";
import { onRuntimeChanged } from "../../lib/ipc/runtime";
import { replyCaps, type ReplyCapsInfo, type ReplySentInfo } from "../../lib/ipc/reply";
import { Composer } from "./Composer";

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

export function ReplyArea({
  sessionId,
  speaker,
  stateKey,
  onSent,
  className = "",
}: {
  sessionId: string | null;
  speaker: string;
  /** Changes when the session's state does (caps read again). */
  stateKey: string;
  onSent?: (sent: ReplySentInfo) => void;
  className?: string;
}): JSX.Element | null {
  const caps = useReplyCaps(sessionId, stateKey);
  if (!sessionId || !caps?.route) return null;
  return (
    <div className={className} data-testid="reply-area" data-route={caps.route}>
      <Composer key={sessionId} sessionId={sessionId} caps={caps} speaker={speaker} onSent={onSent} />
    </div>
  );
}
