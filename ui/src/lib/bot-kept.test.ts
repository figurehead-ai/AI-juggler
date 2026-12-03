/**
 * 0.5.5 J20 vitest — Bot's thread keeps at most BOT_KEPT turns around the
 * reader: 1,000 turns read back to the first and down again to the
 * newest, never more kept, every page let go read back the same, no turn
 * twice, in order.
 */
import { describe, expect, it } from "vitest";
import { BOT_KEPT, BOT_PAGE, laterBefore, trimmedBot, withLater, type BotKept, type BotKey } from "./bot-kept";

const T0 = 1_800_000_000_000;
/** 1,000 turns, oldest first, a minute apart. */
type Turn = { id: string; at_ms: number; cursor: string };
const ALL: Turn[] = Array.from({ length: 1_000 }, (_, index) => ({ id: `t${String(index).padStart(4, "0")}`, at_ms: T0 + index * 60_000, cursor: `c${index}` }));

/** `bot_page`: the `limit` turns before `before` (the newest when null), newest first. */
function botPage(before: BotKey | null, limit = BOT_PAGE): Turn[] {
  const end = before === null ? ALL.length : ALL.findIndex((turn) => turn.cursor === before.cursor);
  return ALL.slice(Math.max(0, end - limit), end).reverse();
}

describe("J20 Bot's thread, kept around the reader", () => {
  it(`reads 1,000 turns back to the first and down again, never keeping more than ${BOT_KEPT}`, () => {
    let kept: BotKept<Turn> = { turns: botPage(null).reverse(), above: 0, gap: [] };
    let most = kept.turns.length;
    // Up: each page above, the reader at its oldest turn.
    for (let guard = 0; guard < 100; guard += 1) {
      const oldest = kept.turns[0]!;
      const older = botPage({ atMs: oldest.at_ms, id: oldest.id, cursor: oldest.cursor }).reverse();
      if (older.length === 0) break;
      kept = trimmedBot({ turns: [...older, ...kept.turns], above: Math.max(0, kept.above - older.length), gap: kept.gap }, older[0]!.id);
      most = Math.max(most, kept.turns.length);
    }
    expect(kept.turns[0]!.id).toBe("t0000");
    expect(kept.gap.length).toBeGreaterThan(0);
    // Down: each page let go below, read before the next one's first turn.
    for (let guard = 0; guard < 100 && kept.gap.length > 0; guard += 1) {
      const page = botPage(laterBefore(kept.gap), kept.gap[0]!.count);
      kept = withLater(kept, page, null);
      most = Math.max(most, kept.turns.length);
    }
    expect(most).toBeLessThanOrEqual(BOT_KEPT);
    expect(kept.gap).toEqual([]);
    expect(kept.turns.at(-1)!.id).toBe("t0999");
    const ids = kept.turns.map((turn) => turn.id);
    expect(ids).toEqual([...ids].sort());
    expect(new Set(ids).size).toBe(ids.length);
    // Contiguous: no turn missing between the first kept and the newest.
    const first = ALL.findIndex((turn) => turn.id === ids[0]);
    expect(ids).toEqual(ALL.slice(first).map((turn) => turn.id));
  });
});
