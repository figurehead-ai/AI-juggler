/**
 * 0.5.6 — the memory screen's tier tiles, as Bot's world model holds
 * them: Now (immediate: the question being answered, read fresh, never
 * stored, so no count), Short-term, Mid-term, Long-term, and Put away.
 * A tile with a count filters the list to its tier (pressed again: every
 * tier). The counts come from one read, shown at once when kept.
 */
import type { JSX } from "react";
import type { BotMemorySummaryInfo, MemoryTier } from "../../../lib/ipc/bot-memory-screen";
import type { LoadState } from "../../../lib/loading";
import { LoadingState } from "../../LoadingState";
import { MEMORY } from "./memory-words";
import { Bone } from "../../skeleton";

const TILE = "flex min-w-0 flex-col gap-0.5 rounded-[14px] bg-surface px-3.5 py-3 text-left inset-ring-1 inset-ring-hairline/75";

const COUNTS = "grid grid-cols-4 gap-3 max-[1180px]:grid-cols-2";

/** The counts read with their state: a skeleton per count only while
 * they load, an error with Retry if the read fails (AJ-E1552). */
export function MemoryTiles({ summary, state, onRetry, tier, onTier }: { summary: BotMemorySummaryInfo | null; state: LoadState; onRetry: () => void; tier: MemoryTier | null; onTier: (tier: MemoryTier | null) => void }): JSX.Element {
  const tiles: { tier: MemoryTier; title: string; help: string; n: number | undefined }[] = [
    { tier: "short", title: MEMORY.short, help: MEMORY.shortHelp, n: summary?.short },
    { tier: "mid", title: MEMORY.mid, help: MEMORY.midHelp, n: summary?.mid },
    { tier: "long", title: MEMORY.long, help: MEMORY.longHelp, n: summary?.long },
    { tier: "away", title: MEMORY.away, help: MEMORY.awayHelp, n: summary?.away },
  ];
  const counts = <div className={COUNTS}>
    {tiles.map((t) => {
      const on = tier === t.tier;
      return (
        <button
          key={t.tier}
          type="button"
          className={TILE + " outline-none hover:bg-hover focus-visible:ring-2 focus-visible:ring-accent/60" + (on ? " bg-selected" : "")}
          aria-pressed={on}
          onClick={() => onTier(on ? null : t.tier)}
          title={on ? MEMORY.allTiers : undefined}
          data-testid={`bot-memory-tier-${t.tier}`}
        >
          <span className="section-label">{t.title}</span>
          <span className="text-stat leading-tight font-semibold tabular-nums text-ink">{t.n}</span>
          <span className="text-meta text-muted">{t.help}</span>
        </button>
      );
    })}
  </div>;
  return (
    <section className="mb-5 grid grid-cols-[1.25fr_4fr] gap-3 max-[1180px]:grid-cols-1" aria-label={MEMORY.tiers} data-testid="bot-memory-tiers">
      <div className={TILE + " bg-surface-2 inset-ring-0"}>
        <span className="section-label">{MEMORY.now}</span>
        <span className="text-body font-medium text-ink">{MEMORY.nowTitle}</span>
        <span className="text-meta text-muted">{MEMORY.nowHelp}</span>
      </div>
      <LoadingState
        state={state}
        what="Bot's memory counts"
        skeleton={
          <div className={COUNTS} aria-busy="true">
            {tiles.map((t) => (
              <div key={t.tier} className={TILE}>
                <span className="section-label">{t.title}</span>
                <Bone className="my-1 h-6 w-8 rounded" />
                <span className="text-meta text-muted">{t.help}</span>
              </div>
            ))}
          </div>
        }
        empty={counts}
        onRetry={onRetry}
      >
        {counts}
      </LoadingState>
    </section>
  );
}
