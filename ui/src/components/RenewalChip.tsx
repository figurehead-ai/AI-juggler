/**
 * AJ-E411 — a renewal 7 days off or fewer, as a chip: a calendar glyph
 * and its date ("Renews in 6 days", "Renewal date passed"). Nothing for a
 * date further off: the line beside it says that in words. The Accounts
 * card, the Account page's header and an App's Settings show it.
 *
 * D-117 (AJ-E3607): a renewal is a note (L1, `attentionLevel`'s NOTES):
 * nothing stops on its date, so it is the neutral chip with its glyph
 * quiet, never amber or red (COL-4); the words carry the date. H35
 * (0.5.4): the passed date's ⛔ was a colour emoji, red whatever its
 * class, so an L1 note drew a red icon; one muted svg glyph for both.
 */
import type { JSX } from "react";
import { Chip } from "./primitives";
import { IconCalendar } from "./icons-controls";
import { renewalRowVisible, type RenewalLabel } from "../lib/renewal";

export function RenewalChip({ renewal }: { renewal: RenewalLabel | null }): JSX.Element | null {
  if (!renewal || !renewalRowVisible(renewal)) return null;
  return (
    <span data-testid="renewal-chip" data-tier={renewal.tier}>
      <Chip tone="neutral">
        <IconCalendar aria-hidden="true" width={12} height={12} className="shrink-0 text-muted" data-testid="renewal-glyph" />
        {renewal.text}
      </Chip>
    </span>
  );
}
