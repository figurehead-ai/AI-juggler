/**
 * 0.5.5 J26 (D-171) — "Not linked to an account": limits hit in a
 * conversation that two accounts held, where no record says whose it was.
 * Each is kept once and counts toward no account (no card, runway, notice
 * or Bot answer); here they are listed, newest first, a page at a time
 * (`useWindowedPages`, the rows around the view drawn, the next page read
 * as the end nears). Hidden while there are none (PAT-HIDE), and until
 * the first page is read (it never flashes empty).
 */
import type { JSX } from "react";
import { Card } from "../primitives";
import { Section } from "../Section";
import { WindowedRows } from "../WindowedRows";
import { useWindowedPages } from "../../lib/paged";
import { limitHitsUnlinked } from "../../lib/ipc/quota";
import type { UnlinkedHitInfo } from "../../types/generated/UnlinkedHitInfo";

/** Rows a page reads. */
const PAGE = 20;
/** A row's height before it's drawn (one line, px). */
const ROW_HEIGHT = 28;
const hitKey = (hit: UnlinkedHitInfo) => `${hit.window}:${hit.at_ms}`;

/** Which limit, in words. */
function limitWords(window: string): string {
  if (window === "five_hour") return "a 5-hour limit was hit";
  if (window === "weekly") return "a weekly limit was hit";
  return "a limit was hit";
}

/** When, as the row says it: "Nov 20, 3:14 PM" (the year when not this one). */
function hitWhen(at: number, now: number): string {
  const sameYear = new Date(at).getFullYear() === new Date(now).getFullYear();
  return new Date(at).toLocaleString([], {
    ...(sameYear ? {} : { year: "numeric" as const }),
    month: "short",
    day: "numeric",
    hour: "numeric",
    minute: "2-digit",
  });
}

/** One row's words: "Nov 20, 3:14 PM · a 5-hour limit was hit · account unknown". */
export function unlinkedHitWords(hit: UnlinkedHitInfo, now: number = Date.now()): string {
  return `${hitWhen(hit.at_ms, now)} · ${limitWords(hit.window)} · account unknown`;
}

export function UnlinkedHits({ className = "", hidden = false }: { className?: string; hidden?: boolean }): JSX.Element | null {
  const list = useWindowedPages<UnlinkedHitInfo>(hidden ? null : "unlinked-hits", limitHitsUnlinked, { pageSize: PAGE, keyOf: hitKey });
  if (hidden || list.items.length === 0) return null;
  return (
    <Section
      title="Not linked to an account"
      help="Limits hit in a conversation that two accounts held, where no record says whose it was. They count toward no account."
      className={className}
      testId="unlinked-hits"
    >
      <Card className="p-card">
        <WindowedRows
          list={list}
          keyOf={hitKey}
          rowHeight={ROW_HEIGHT}
          className="flex flex-col"
          label="Limits not linked to an account"
          render={(hit, rowKey) => (
            <li key={rowKey} data-row-key={rowKey} className="py-1 text-body tabular-nums text-ink-2" data-testid="unlinked-hit">
              {unlinkedHitWords(hit)}
            </li>
          )}
        />
      </Card>
    </Section>
  );
}
