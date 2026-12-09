/**
 * ADR-0021 — a limit window at a glance: a ring of what's left, the
 * window's name, and when it resets. Not measured is said in words, never
 * drawn as empty.
 *
 * D-117 (AJ-E3607; PAT-COLOR, DESIGN-SYSTEM §5.13): the ring's colour is
 * the room, as every runway meter draws it (`lib/runway-look`): green
 * with plenty, teal in between, amber when low, a full red ring when out
 * (never the accent, never an empty groove); credits carrying a used-up
 * window on are amber. The words' colour is the level (`attentionLevel`):
 * amber when an Account at 10 % or less has a session working on it, red
 * when it is out under live work; any other reading is ink. One rule on
 * Usage, the Accounts cards and the Account and App pages.
 */
import { READING_SHORT } from "../../lib/history-reading";
import { levelTone, type AttentionLevel } from "../../lib/attention";
import { runwayState } from "../../lib/runway-look";
import type { JSX } from "react";

/** `omitted`: the plan has no such limit; its note says so, alone. */
export type GaugeState = "measured" | "unmeasured" | "measuring" | "reading" | "stale" | "omitted";

/** The ring's colour for `left` % left (PAT-COLOR's runway look, the
 * strong step: it is a mark that must be seen); `credits`: a used-up
 * window its credits carry on (amber, not red). */
export function gaugeTone(left: number, credits = false): string {
  switch (runwayState(left, credits)) {
    case "out":
      return "var(--color-danger-strong)";
    case "low":
      return "var(--color-warning-strong)";
    case "mid":
      return "color-mix(in oklab, var(--color-live-strong) 50%, transparent)";
    default:
      return "var(--color-success-strong)";
  }
}

export function Ring({ left, size = 60, color, onCredits = false }: { left: number | null; size?: number; color?: string; onCredits?: boolean }): JSX.Element {
  const stroke = 7;
  const r = size / 2 - stroke / 2 - 1;
  const c = size / 2;
  const length = 2 * Math.PI * r;
  // Out is the whole ring in red (PAT-COLOR: a red bar the whole width);
  // used up on credits, the groove in amber, nothing filled.
  const out = left !== null && left <= 0 && !onCredits;
  const share = left === null ? 0 : out ? 1 : Math.max(0, Math.min(100, left)) / 100;
  return (
    <svg width={size} height={size} aria-hidden="true" className="shrink-0" data-tone={left === null ? "unknown" : runwayState(left, onCredits)}>
      <circle cx={c} cy={c} r={r} fill="none" stroke={left === 0 && onCredits ? "color-mix(in oklab, var(--color-warning) 45%, var(--color-surface-3))" : "var(--color-surface-3)"} strokeWidth={stroke} />
      {left !== null && share > 0 && (
        <circle
          cx={c}
          cy={c}
          r={r}
          fill="none"
          stroke={color ?? gaugeTone(left, onCredits)}
          strokeWidth={stroke}
          strokeLinecap="round"
          strokeDasharray={`${length * share} ${length}`}
          transform={`rotate(-90 ${c} ${c})`}
        />
      )}
      <text x={c} y={c + 5} textAnchor="middle" className="fill-ink text-[14px] font-bold tabular-nums">
        {left === null ? "—" : `${Math.round(left)}%`}
      </text>
    </svg>
  );
}

/** What a gauge says in place of a figure (`null`: it has one). */
function statusWords(state: GaugeState | undefined, left: number | null): string | null {
  if (state === "measuring") return "Measuring…";
  if (state === "reading") return READING_SHORT;
  if (state === "stale") return "Not read since its reset";
  return left === null ? "Not measured yet" : null;
}

/** A measured gauge in words: its figure, then what follows it (its
 * resets, and an old reading's note after its figure, D-181). */
function figureSaid(name: string, shown: string, after: Array<string | null | undefined>): string {
  const [resets, resetsIn, note] = after;
  return `${name}: ${shown}${resets ? `, ${resets}` : ""}${resetsIn ? `, ${resetsIn}` : ""}${note ? `. ${note}` : ""}`;
}

/** One window: its ring, its name and its reset. */
export function Gauge({
  name,
  left,
  resets,
  resetsIn,
  state = "measured",
  note,
  testId,
  onCredits = false,
  level = 0,
  figure,
}: {
  name: string;
  /** Percent left; null when not measured. */
  left: number | null;
  /** The reset in words ("resets at 4:20 PM", "resets Fri 9:00 AM"). */
  resets?: string | null;
  /** How long until then ("in 40 min"). */
  resetsIn?: string | null;
  state?: GaugeState;
  /** A line under it (the reading's age, an estimate's basis). */
  note?: string | null;
  testId?: string;
  /** Used up, but credits carry the work on (0.3.2): amber, not red. */
  onCredits?: boolean;
  /** D-117: the window's level (its room and the live work on its
   * Account): its words amber at L2, red at L3; calm otherwise. */
  level?: AttentionLevel;
  /** D-181: the figure in words in place of "N% left": an old reading's
   * ("29% left 1 day ago") or the estimate since one ("About 0% left now
   * (estimated)"). */
  figure?: string | null;
}): JSX.Element {
  // The 0.2 walk (F18): "Not measured yet · Codex reports no five-hour
  // limit" said two things; a limit the plan hasn't is said once.
  const omitted = state === "omitted" && !!note;
  const status = omitted ? note : statusWords(state, left);
  const shown = figure ?? `${Math.round(left ?? 0)}% left`;
  const said = status !== null ? `${name}: ${status}${note && !omitted ? `. ${note}` : ""}` : figureSaid(name, shown, [resets, resetsIn, figure ? note : null]);
  return (
    <div className="flex min-w-0 items-center gap-3" role="img" aria-label={said} data-testid={testId ?? "gauge"} data-state={state} data-level={status === null && level >= 2 ? level : undefined}>
      <Ring left={status === null ? left : null} onCredits={onCredits} />
      <span className="flex min-w-0 flex-col gap-0.5">
        <span className="text-body font-semibold text-ink">{name}</span>
        {status !== null ? (
          <span className="text-label text-muted">{status}</span>
        ) : (
          <>
            <span className={"text-label " + (level >= 2 ? `font-medium ${levelTone(level).text}` : "text-ink")} data-testid="gauge-left">
              {shown}
              {resets && <span className="font-normal text-muted"> · {resets}</span>}
            </span>
            {resetsIn && <span className="text-label text-muted">{resetsIn}</span>}
          </>
        )}
        {note && !omitted && <span className="text-label text-faint">{note}</span>}
      </span>
    </div>
  );
}
