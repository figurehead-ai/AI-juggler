/**
 * 0.5.6, 0.5.10 — one memory opened (a list row, or a node on the map):
 * where it came from, why it's kept, the dated events it rests on (each
 * with what its record says while it is kept), its tier and how it moves,
 * when Bot used it, older versions, and what it's connected to (one step
 * out, the closest six, drawn small; each opens on the map). Read only
 * when opened.
 */
import { LoadingState } from "../../LoadingState";
import type { LoadState } from "../../../lib/loading";
import { useEffect, useState, type JSX } from "react";
import { memoryDetail, type BotMemoryDetailInfo, type BotMemoryMapInfo } from "../../../lib/ipc/bot-memory-screen";
import { agoWords, clock, dayWords, pastWhen } from "../../../lib/time-words";
import { kindWord, MEMORY } from "./memory-words";
import { chipRow } from "../../../lib/bot-memory-items";
import { opens, useBotNav } from "../bot-nav";
import type { BotMemoryChipInfo } from "../../../types/generated/BotMemoryChipInfo";

const LABEL = "section-label mt-2.5 first:mt-0";
const LINK = "rounded text-meta font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60";

/** "Today 09:12", "Yesterday 17:40", "Thursday 23 October 14:05". */
export function whenAt(ms: number, now: number): string {
  return `${dayWords(ms, now)} ${clock(ms)}`;
}

/** The detail's small map: the item in the middle, its neighbours round
 * it, each link's words on its line. A picture for the eye; the list
 * under it is what the keyboard and a screen reader use. */
function MiniMap({ map, onOpen }: { map: BotMemoryMapInfo; onOpen?: (key: string) => void }): JSX.Element {
  const centre = map.nodes[0];
  const around = map.nodes.slice(1, 7);
  if (!centre || around.length === 0) return <p className="text-meta text-muted">{MEMORY.connectedNone}</p>;
  const W = 360;
  const H = 170;
  const at = (n: number) => {
    const angle = (n / around.length) * Math.PI * 2 - Math.PI / 2 + Math.PI / around.length;
    return { x: W / 2 + Math.cos(angle) * 128, y: H / 2 + Math.sin(angle) * 58 };
  };
  const words = (key: string) => map.edges.find((e) => e.from === key || e.to === key)?.words ?? "";
  const named = (name: string) => (name.length > 16 ? `${name.slice(0, 15)}…` : name);
  return (
    <div className="flex flex-col gap-2">
      <div className="rounded-xl bg-surface p-2">
        <svg viewBox={`0 0 ${W} ${H}`} width="100%" height={H} aria-hidden="true">
          {around.map((n, i) => {
            const p = at(i);
            return <line key={n.key} x1={W / 2} y1={H / 2} x2={p.x} y2={p.y} stroke="var(--color-border-subtle)" strokeWidth={1.5} />;
          })}
          {around.map((n, i) => {
            const p = at(i);
            return (
              <text key={`w-${n.key}`} x={(W / 2 + p.x) / 2} y={(H / 2 + p.y) / 2 - 4} textAnchor="middle" fontSize={12} fill="var(--color-muted)">
                {words(n.key)}
              </text>
            );
          })}
          <rect x={W / 2 - 52} y={H / 2 - 15} width={104} height={30} rx={9} fill="var(--color-accent-soft)" />
          <text x={W / 2} y={H / 2 + 4} textAnchor="middle" fontSize={12} fill="var(--color-ink)">
            this memory
          </text>
          {around.map((n, i) => {
            const p = at(i);
            return (
              <g key={`n-${n.key}`}>
                <rect x={p.x - 52} y={p.y - 14} width={104} height={28} rx={8} fill="var(--color-surface-3)" />
                <text x={p.x} y={p.y + 4} textAnchor="middle" fontSize={12} fill="var(--color-ink-2)">
                  {named(n.name)}
                </text>
              </g>
            );
          })}
        </svg>
      </div>
      <ul className="flex flex-wrap gap-1.5" aria-label={MEMORY.connected}>
        {around.map((n) => (
          <li key={n.key}>
            <button type="button" className="inline-flex h-7 items-center gap-1.5 rounded-lg bg-surface-2 px-2 text-label text-ink-2 outline-none hover:bg-surface-3 focus-visible:ring-2 focus-visible:ring-accent/60" onClick={() => onOpen?.(n.key)} aria-label={`${kindWord(n.kind)} ${n.name} (${words(n.key)}): ${MEMORY.onMap}`}>
              <span className="text-muted">{kindWord(n.kind)}</span>{" "}
              {named(n.name)}
            </button>
          </li>
        ))}
      </ul>
      {map.more > 0 && <p className="text-label text-muted">{MEMORY.connectedMore(map.more)}</p>}
    </div>
  );
}

export function DetailBody({ detail, now, onMap, narrow = false }: { detail: BotMemoryDetailInfo; now: number; onMap?: (key: string) => void; narrow?: boolean }): JSX.Element {
  return (
    <div className={"grid gap-5 " + (narrow ? "grid-cols-1" : "grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)] max-[1100px]:grid-cols-1")} data-testid="bot-memory-detail">
      <dl className="flex flex-col gap-0.5">
        <dt className={LABEL}>{MEMORY.cameFrom}</dt>
        <dd className="text-body text-ink-2">
          {detail.from_words}
          {detail.from && (
            <>
              {" "}
              on {whenAt(detail.from.at_ms, now)}
              {detail.from.question ? `: “${detail.from.question}”` : ""}
            </>
          )}
        </dd>
        <dt className={LABEL}>{MEMORY.whyKept}</dt>
        <dd className="text-body text-ink-2">{detail.why_kept}</dd>
        {detail.item.events > 0 && (
          <>
            <dt className={LABEL}>{MEMORY.evidence}</dt>
            <dd className="text-body text-ink-2">
              <ul className="flex flex-col gap-0.5" data-testid="bot-memory-evidence">
                {detail.evidence.map((e, i) => (
                  <li key={`${e.at_ms}-${i}`}>
                    <span className="tabular-nums">{pastWhen(e.at_ms, now)}</span>
                    {e.kept ? <>, {e.words}</> : <span className="text-muted">, {MEMORY.evidenceGone}</span>}
                    <EvidenceSource source={e.source} />
                  </li>
                ))}
                {detail.evidence_more > 0 && <li className="text-meta text-muted">{MEMORY.evidenceMore(detail.evidence_more)}</li>}
              </ul>
            </dd>
          </>
        )}
        <dt className={LABEL}>{MEMORY.howItMoves}</dt>
        <dd className="text-body text-ink-2">{detail.moves}</dd>
        <dt className={LABEL}>{MEMORY.usedIn}</dt>
        <dd className="text-body text-ink-2">
          {detail.uses.length === 0 ? (
            <span className="text-muted">{MEMORY.notUsed}</span>
          ) : (
            <ul className="flex flex-col gap-0.5">
              {detail.uses.map((u) => (
                <li key={u.turn}>
                  {whenAt(u.at_ms, now)}, {u.question ? `“${u.question}”` : MEMORY.cleared}
                </li>
              ))}
              {detail.uses_more > 0 && <li className="text-meta text-muted">{MEMORY.earlier(detail.uses_more)}</li>}
            </ul>
          )}
        </dd>
        {detail.versions.length > 0 && (
          <>
            <dt className={LABEL}>{MEMORY.versions}</dt>
            <dd className="text-body text-ink-2">
              <ul className="flex flex-col gap-0.5">
                {detail.versions.map((v) => (
                  <li key={`${v.at_ms}-${v.text}`}>
                    “{v.text}”, <span className="text-muted">{agoWords(v.at_ms, now)}</span>
                  </li>
                ))}
              </ul>
            </dd>
          </>
        )}
      </dl>
      <div className="flex flex-col gap-1.5">
        <div className="flex items-center">
          <span className="section-label grow">{MEMORY.connected}</span>
          {onMap && (
            <button type="button" className={LINK} onClick={() => onMap(detail.item.key)} data-testid="bot-memory-on-map">
              {MEMORY.onMap} <span aria-hidden="true">›</span>
            </button>
          )}
        </div>
        <MiniMap map={detail.map} onOpen={onMap} />
      </div>
    </div>
  );
}

/** Reads an item's detail when it opens; a skeleton meanwhile. */
export function MemoryDetail({ itemKey, now, onMap, narrow = false }: { itemKey: string; now: number; onMap?: (key: string) => void; narrow?: boolean }): JSX.Element {
  // What was read, with the key it was read for (another key: opening).
  const [read, setRead] = useState<{ key: string; detail: BotMemoryDetailInfo | null } | null>(null);
  // Retry reads again: each round is its own read, keyed with the item.
  const [round, setRound] = useState(0);
  const want = `${itemKey}#${round}`;
  useEffect(() => {
    let live = true;
    void memoryDetail(itemKey)
      .then((detail) => live && setRead({ key: want, detail }))
      .catch(() => live && setRead({ key: want, detail: null }));
    return () => {
      live = false;
    };
  }, [itemKey, want]);
  const detail = read?.key === want ? read.detail : undefined;
  // Unread: loading; read and failed (null): the error with Retry.
  const state: LoadState = detail === undefined ? "loading" : detail === null ? "error" : "ready";
  return (
    <LoadingState
      state={state}
      what="this memory"
      skeleton={
        <output className={"grid gap-5 " + (narrow ? "grid-cols-1" : "grid-cols-2")} aria-label="Opening">
          <span className="h-28 rounded-lg bg-skeleton motion-safe:animate-pulse" />
          <span className="h-28 rounded-lg bg-skeleton motion-safe:animate-pulse" />
        </output>
      }
      empty={null}
      onRetry={() => setRound((was) => was + 1)}
    >
      {detail && <DetailBody detail={detail} now={now} onMap={onMap} narrow={narrow} />}
    </LoadingState>
  );
}

/** §9: an event's line opens what its record is from, while that has a page. */
function EvidenceSource({ source }: { source: BotMemoryChipInfo | null }): JSX.Element | null {
  const nav = useBotNav();
  const row = source ? chipRow(source) : null;
  if (!source || !row || !opens(row)) return null;
  return (
    <>
      {" · "}
      <button type="button" className={LINK} onClick={() => nav.openRow(row)} aria-label={MEMORY.openAs(source.word, source.name)} data-testid="bot-memory-evidence-source">
        {source.name}
      </button>
    </>
  );
}
