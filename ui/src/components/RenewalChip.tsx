/**
 * AJ-E411 — a renewal 7 days off or fewer, as a chip: ⚠ and its date, ⛔
 * once the date has passed. Nothing for a date further off: the line
 * beside it says that in words. The Accounts card and the Account page's
 * header both show it.
 *
 * D-117 (AJ-E3607): a renewal is a note (L1, `attentionLevel`'s NOTES):
 * nothing stops on its date, so it is the neutral chip with its glyph
 * quiet, never amber or red (COL-4). The glyph and the words carry it.
 */
import type { JSX } from "react";
import { Chip } from "./primitives";
import { renewalRowVisible, type RenewalLabel } from "../lib/renewal";

export function RenewalChip({ renewal }: { renewal: RenewalLabel | null }): JSX.Element | null {
  if (!renewal || !renewalRowVisible(renewal)) return null;
  return (
    <span data-testid="renewal-chip" data-tier={renewal.tier}>
      <Chip tone="neutral">
        <span aria-hidden="true" className="text-muted">
          {renewal.tier === "danger" ? "⛔" : "⚠"}
        </span>{" "}
        {renewal.text}
      </Chip>
    </span>
  );
}
