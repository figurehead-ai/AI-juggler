/**
 * AJ-E3707 R1 (the W3C feed pattern): where each article of Home's feed
 * stands, for its `aria-posinset`. Pure, so the feed's render computes
 * places instead of counting as it draws.
 */

/** AJ-E3707 R1: each article's place in the feed (`aria-posinset`), in the
 * order drawn: a row's away digest, its cards, then its folded line (while
 * folded), and the digest at the end when it falls past every row. 0: not
 * an article. */
export function feedPlaces(rows: readonly { room: boolean; cards: readonly unknown[]; shown: number; section: { key: string; folded: readonly unknown[] } }[], hasAway: boolean, awayAt: number, sectionCount: number, left: number, unfolded: ReadonlySet<string>): { rows: { away: number; cards: number[]; folded: number }[]; end: number } {
  let next = 0;
  const placed = rows.map((row, index) => {
    const away = hasAway && index === awayAt && row.room ? ++next : 0;
    const cards = row.cards.map(() => ++next);
    const folded = row.shown > 0 && row.section.folded.length > 0 && !unfolded.has(row.section.key) ? ++next : 0;
    return { away, cards, folded };
  });
  const end = hasAway && awayAt === sectionCount && left > 0 ? ++next : 0;
  return { rows: placed, end };
}
