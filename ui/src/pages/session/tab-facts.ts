/**
 * 0.3.4 — what a session's page last learned about its Messages and
 * Tasks tabs, per session, while the app runs: a page opened again has
 * the same tabs in its first frame (they popped in a read later, and the
 * tab it was left on was lost). Each fact is read again whenever its
 * page opens and when its messages or tasks change (the hooks that keep
 * it); at most `KEEP` sessions are remembered.
 */
import { useEffect, useState } from "react";
import { whenForgotten } from "../../lib/shared-read";

const KEEP = 200;
const facts = new Map<string, boolean>();

/** The kept answer of `what` for a session (`undefined`: never read). */
function keptFact(what: string, sessionId: string | null): boolean | undefined {
  return sessionId === null ? undefined : facts.get(`${what}:${sessionId}`);
}

function keepFact(what: string, sessionId: string, value: boolean): void {
  const key = `${what}:${sessionId}`;
  facts.delete(key);
  facts.set(key, value);
  while (facts.size > KEEP) facts.delete(facts.keys().next().value as string);
}

whenForgotten(() => facts.clear());

/** A session's fact of `what` (`undefined` until read or kept): its kept
 * answer at once, read by `has` as the page opens and whenever `onChange`
 * says it may have changed (a read that fails keeps what was known, or
 * says none). */
export function useTabFact(what: string, sessionId: string | null, has: (sessionId: string) => Promise<boolean>, onChange: (read: () => void) => () => void): boolean | undefined {
  const [fact, setFact] = useState<{ sessionId: string | null; has: boolean | undefined }>(() => ({ sessionId, has: keptFact(what, sessionId) }));
  // Another session: its own kept answer at once.
  const current = fact.sessionId === sessionId ? fact : { sessionId, has: keptFact(what, sessionId) };
  if (current !== fact) setFact(current);
  useEffect(() => {
    if (!sessionId) return undefined;
    let alive = true;
    const read = () =>
      void has(sessionId).then(
        (value) => {
          keepFact(what, sessionId, value);
          if (alive) setFact({ sessionId, has: value });
        },
        () => alive && setFact((now) => (now.has === undefined ? { sessionId, has: false } : now)),
      );
    read();
    const off = onChange(read);
    return () => {
      alive = false;
      off();
    };
    // `has` and `onChange` are module functions: the session is the read.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [sessionId, what]);
  return current.has;
}
