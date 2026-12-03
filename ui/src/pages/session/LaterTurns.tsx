/**
 * 0.5.5 J20 — a conversation read far back: the pages let go below the
 * turns kept, as one row with their room (`useTurnWindow`), read again
 * as they come into view, or by its button (the keyboard's way).
 */
import type { JSX } from "react";
import { Button } from "../../components/primitives";

/** J20: pages let go below the turns kept (read far back): their room,
 * read again as they come into view, or by this button. */
export function LaterTurns({ rowKey: key, count, height, loading, onShow }: { rowKey: string; count: number; height: number; loading: boolean; onShow: () => void }): JSX.Element {
  return (
    <li data-turn-id={key} className="flex items-start justify-center" style={{ height: Math.max(48, height) }} data-testid="last-messages-later-gap">
      <Button size="md" variant="secondary" onClick={onShow} disabled={loading} data-testid="last-messages-later">
        {loading ? "Loading later messages…" : `Show ${count === 1 ? "1 later message" : `${count} later messages`}`}
      </Button>
    </li>
  );
}
