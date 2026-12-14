/**
 * 0.5.10 (the 0.5.9 NA1 walk: "Nothing under Needs you yet." right below
 * "Needs you now ×3"): a filtered feed's empty line. The Needs you lens
 * alone (no state chip), while Home lists needs above the feed, points to
 * them; every other filter says nothing is under it yet.
 */

/** The Needs you lens alone while Home lists needs above the feed. */
export function needsListedAbove(tab: string, state: unknown, shown: number | undefined): boolean {
  return tab === "needs" && !state && (shown ?? 0) > 0;
}

/** A filtered feed's empty line. */
export function filteredEmptyWords(filteredAs: string, needsAbove: boolean): string {
  return needsAbove ? "Everything that needs you is listed above, under Needs you now." : `Nothing under ${filteredAs} yet.`;
}
