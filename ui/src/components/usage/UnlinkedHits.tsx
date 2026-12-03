/**
 * 0.5.5 J26 (D-171) — "Not linked to an account": limits hit in a
 * conversation that two accounts held, where no record says whose it was.
 * Each is kept once and counts toward no account (no card, runway, notice
 * or Bot answer); here they are listed, newest first, a page at a time
 * with Show more. Hidden while there are none (PAT-HIDE), and until the
 * first page is read (it never flashes empty).
 */
import { useEffect, useState, type JSX } from "react";
import { Button, Card } from "../primitives";
import { Section } from "../Section";
import { limitHitsUnlinked } from "../../lib/ipc/quota";
import type { UnlinkedHitInfo } from "../../types/generated/UnlinkedHitInfo";

/** Rows a page reads. */
const PAGE = 20;

/** Which limit, in words. */
function limitWords(window: string): string {
  if (window === "five_hour") return "a 5-hour limit was hit";
  if (window === "weekly") return "a weekly limit was hit";
  return "a limit was hit";
}

/** When, as the row says it: "Nov 20, 3:14 PM" (the year when not this one). */
export function hitWhen(at: number, now: number = Date.now()): string {
  const sameYear = new Date(at).getFullYear() === new Date(now).getFullYear();
  return new Date(at).toLocaleString([], {
    ...(sameYear ? {} : { year: "numeric" as const }),
    month: "short",
    day: "numeric",
    hour: "numeric",
    minute: "2-digit",
  });
}

/** One row's words: "Nov 20, 3:14 PM · a limit was hit · account unknown". */
export function unlinkedHitWords(hit: UnlinkedHitInfo, now: number = Date.now()): string {
  return `${hitWhen(hit.at_ms, now)} · ${limitWords(hit.window)} · account unknown`;
}

export function UnlinkedHits({ className = "", hidden = false }: { className?: string; hidden?: boolean }): JSX.Element | null {
  const [hits, setHits] = useState<UnlinkedHitInfo[] | null>(null);
  const [next, setNext] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    let live = true;
    limitHitsUnlinked({ cursor: null, limit: PAGE }).then(
      (page) => {
        if (!live) return;
        setHits(page.items);
        setNext(page.next_cursor);
      },
      () => live && setHits([]),
    );
    return () => {
      live = false;
    };
  }, []);
  if (hidden || !hits || hits.length === 0) return null;
  const more = () => {
    if (!next || busy) return;
    setBusy(true);
    limitHitsUnlinked({ cursor: next, limit: PAGE })
      .then((page) => {
        setHits((shown) => [...(shown ?? []), ...page.items]);
        setNext(page.next_cursor);
      })
      .catch(() => setNext(null))
      .finally(() => setBusy(false));
  };
  return (
    <Section
      title="Not linked to an account"
      help="Limits hit in a conversation that two accounts held, where no record says whose it was. They count toward no account."
      className={className}
      testId="unlinked-hits"
    >
      <Card className="flex flex-col gap-1 p-card">
        <ul className="flex flex-col" aria-label="Limits not linked to an account">
          {hits.map((hit) => (
            <li key={`${hit.window}:${hit.at_ms}`} className="py-1 text-body tabular-nums text-ink-2" data-testid="unlinked-hit">
              {unlinkedHitWords(hit)}
            </li>
          ))}
        </ul>
        {next && (
          <div>
            <Button size="sm" variant="secondary" onClick={more} disabled={busy} data-testid="unlinked-hits-more">
              Show more
            </Button>
          </div>
        )}
      </Card>
    </Section>
  );
}
