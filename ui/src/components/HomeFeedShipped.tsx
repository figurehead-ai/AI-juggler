/**
 * AJ-E3706 — a pull request card's own actions, before Open (the review's
 * place on a finished post): its link (↗ PR #142, opens its own `https`
 * page) and, when no record keeps its state, "Check its state", which
 * asks the user's own `gh` only on that click and says what it found, or
 * why it couldn't, in place. Nothing is looked up by itself.
 */
import { useState, type JSX } from "react";
import { feedPrLookUp } from "../lib/ipc/feed";
import { lookedUpWords, prLink } from "../lib/feed-shipped";
import type { FeedItemInfo } from "../lib/ipc/feed";

const ACTION = "inline-flex h-7 items-center rounded-[7px] px-2 text-label outline-none hover:bg-surface-3 hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60";

function errorWords(error: unknown): string {
  return error instanceof Error ? error.message : typeof error === "string" ? error : "Couldn't look it up";
}

/** A `pr` card's link and its look-up; nothing for another post. */
export function PrActions({ item }: { item: FeedItemInfo }): JSX.Element | null {
  const link = prLink(item);
  const [said, setSaid] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  if (!link) return null;
  const known = item.facts.pr?.state ?? null;
  const check = () => {
    setBusy(true);
    void feedPrLookUp(link.url).then(
      (found) => setSaid(lookedUpWords(found)),
      (error: unknown) => setSaid(errorWords(error)),
    ).finally(() => setBusy(false));
  };
  return (
    <>
      {said && <output className="mr-1 max-w-48 truncate text-label text-muted" title={said} data-testid="feed-pr-state">{said}</output>}
      {known === null && !said && (
        <button type="button" data-home-action onClick={check} disabled={busy} aria-busy={busy} className={ACTION} data-testid="feed-pr-check">
          {busy ? "Checking…" : "Check its state"}
          <span className="sr-only"> through your own gh</span>
        </button>
      )}
      <a href={link.url} target="_blank" rel="noreferrer" title={link.spoken} className={ACTION} data-testid="feed-pr-link">
        <span aria-hidden="true">↗&nbsp;</span>{link.label}
        <span className="sr-only">: {link.spoken}</span>
      </a>
    </>
  );
}
