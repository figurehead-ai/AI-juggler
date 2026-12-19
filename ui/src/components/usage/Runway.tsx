/**
 * 0.1.5 — an account's limits at a glance: a gauge per window (what's
 * left, when it resets, how old the reading is), the windows over the last
 * week, and its usage in tokens either way. Every state is said in words:
 * a fresh reading, one whose window has reset since, a limit hit, being
 * measured, and never measured (which still shows the tokens used).
 */
import type { JSX } from "react";
import { asOfWords, headline, limitWindows, measured, tokenWords, usedTokensWords } from "../../lib/quotaWindow";
import { useCached } from "../../lib/usage/cached";
import { daysBetween } from "../../lib/usage/range";
import { usageLimits } from "../../lib/ipc/usageHistory";
import type { QuotaDisplayData, WindowDisplay } from "../../lib/ipc/quota";
import { Gauge } from "../charts/Gauge";
import { LimitHistory } from "../charts/LimitHistory";
import { Sparkline } from "../charts/StatTile";
import { GaugeBones, SparkSkeleton, TextBone } from "../skeleton";
import { resetsWords } from "../../lib/time-words";
import { creditsConsequence, creditsUntil, usingCredits, usingCreditsWords } from "../../lib/credits";
import { attentionLevel, type AttentionLevel } from "../../lib/attention";

/** How long until `at`, in words ("in 40 min", "in 2 h 10 min", "in 3 days"). */
export function inWords(at: number, now: number): string {
  const minutes = Math.round((at - now) / 60_000);
  if (minutes <= 0) return "now";
  if (minutes < 60) return `in ${minutes} min`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `in ${hours} h${minutes % 60 ? ` ${minutes % 60} min` : ""}`;
  const days = Math.round(hours / 24);
  return `in ${days} ${days === 1 ? "day" : "days"}`;
}

/** When the reading was taken, in words ("12 min ago", "13 h ago"). */
function readWords(at: number, now: number): string {
  const minutes = Math.max(0, Math.round((now - at) / 60_000));
  if (minutes < 1) return "just now";
  if (minutes < 60) return `${minutes} min ago`;
  const hours = Math.round(minutes / 60);
  return hours < 48 ? `${hours} h ago` : asOfWords(at, now).replace(/^as of /, "on ");
}

/** D-117: a window's level from its room and the sessions working on its
 * Account (`live`; `null` when the caller can't say: calm). Credits
 * carrying a used-up window on stop nothing (L1). `outSaid`: an Out line
 * beside it already says the Account is out (the Accounts card), so its
 * words stay calm and the need is loud once. */
export function windowLevel(left: number, live: number | null | undefined, credits = false, outSaid = false): AttentionLevel {
  if (live == null) return 0;
  if (credits && left <= 0) return 1;
  const level = attentionLevel({ need: "quota", left, liveSessions: live });
  return outSaid && level === 3 ? 1 : level;
}

/** D-181: an old reading's gauge, which never reads as current: the worse
 * estimate since leads (ring, figure and level) with the reading after it;
 * with none, the figure says its age. `null` for a fresh or used-up one. */
function oldGauge(name: string, window: WindowDisplay, now: number, at: { resets: string | null; until: string | null }, levelOf: (left: number) => AttentionLevel): JSX.Element | null {
  const head = measured(window) && window.percentage < 100 ? headline(window, now) : null;
  if (!head?.old) return null;
  return <Gauge name={name} left={head.left} figure={head.figure} resets={at.resets} resetsIn={at.until} note={head.last} level={levelOf(head.left)} testId="window-gauge" />;
}

/** One window's gauge, from the engine's display of it. */
function WindowGauge({ name, window, omitted, now, credits = false, live = null, outSaid = false }: { name: string; window: WindowDisplay | null | undefined; omitted?: string | null; now: number; credits?: boolean; live?: number | null; outSaid?: boolean }): JSX.Element {
  if (!window) return <Gauge name={name} left={null} state={omitted ? "omitted" : "unmeasured"} note={omitted ?? null} testId="window-gauge" />;
  if (window.state === "learning") return <Gauge name={name} left={null} state="measuring" testId="window-gauge" />;
  if (window.state === "reset") {
    const when = window.measured_at_ms != null ? `, ${readWords(window.measured_at_ms, now)}` : "";
    const used = window.last_used_pct ?? window.percentage;
    const last = used != null ? `Last read ${Math.round(used)}% used${when}; it has reset since` : "It has reset since the last reading";
    return <Gauge name={name} left={null} state="stale" note={last} testId="window-gauge" />;
  }
  const resets = window.resets_at_ms != null ? resetsWords(window.resets_at_ms, now) : null;
  const until = window.resets_at_ms != null ? inWords(window.resets_at_ms, now) : null;
  const old = oldGauge(name, window, now, { resets, until }, (left) => windowLevel(left, live, false, outSaid));
  if (old) return old;
  if (window.state === "exhausted" || (measured(window) && window.percentage >= 100)) {
    // 0.3.2: credits carry the work on: used up, not a stop.
    const hit = credits ? "Used up, on credits" : "Limit hit";
    return <Gauge name={name} left={0} resets={resets} resetsIn={until ? `${hit} · back ${until}` : hit} onCredits={credits} level={windowLevel(0, live, credits, outSaid)} testId="window-gauge" />;
  }
  if (!measured(window)) {
    const tokens = usedTokensWords([window]);
    const used = tokens ? `Used ${tokens} in it` : null;
    return <Gauge name={name} left={null} state="unmeasured" note={used} testId="window-gauge" />;
  }
  const left = 100 - window.percentage;
  return <Gauge name={name} left={left} resets={resets} resetsIn={until} note={window.state === "stale" ? "last known" : null} level={windowLevel(left, live, false, outSaid)} testId="window-gauge" />;
}

/** Whether a window has no reading at all (never read, not being read). */
function unread(window: WindowDisplay | null | undefined): boolean {
  if (!window) return true;
  if (window.state === "learning" || window.state === "reset" || window.state === "exhausted") return false;
  return !measured(window);
}

/** Nothing read at all: no window read, no first read under way, and no
 * reason it can't be (an Account card then says "Not measured yet" in
 * one line, with no dial). */
export function nothingRead(display: QuotaDisplayData | undefined): boolean {
  return !display?.unavailable_reason && !display?.history_reading && limitWindows(display).every((entry) => unread(entry.window));
}

/** Neither window read: one gauge for both, with the tokens used, so
 * "Not measured yet" is said once (the review of 0.1.5), not per window. */
export function BothUnread({ display }: { display: QuotaDisplayData | undefined }): JSX.Element {
  const week = usedTokensWords([display?.weekly]);
  const five = usedTokensWords([display?.five_hour]);
  const omitted = [display?.five_hour_omitted_reason, display?.weekly_omitted_reason].filter(Boolean);
  const note =
    week
      ? `Used ${week} this week`
      : five
        ? `Used ${five} in this 5-hour window`
        : omitted.length > 0 && omitted.every((reason) => reason === omitted[0])
          ? omitted[0]!
          : null;
  // The 0.2 walk (F6): while the first read runs, it isn't "not measured".
  if (display?.history_reading) return <Gauge name="5-hour window and this week" left={null} state="reading" note={note} testId="window-gauge" />;
  return <Gauge name="5-hour window and this week" left={null} state="unmeasured" note={note} testId="window-gauge" />;
}

/** The newest reading's age, for the line under the gauges. */
export function readingLine(display: QuotaDisplayData | undefined, now: number): string | null {
  const windows = limitWindows(display)
    .map((entry) => entry.window)
    .filter((window): window is WindowDisplay => window != null && window.measured_at_ms != null);
  const newest = windows.sort((a, b) => (b.measured_at_ms ?? 0) - (a.measured_at_ms ?? 0))[0];
  if (!newest) return null;
  const from = newest.source_words ? ` from ${newest.source_words}` : "";
  return `Limits read${from} ${readWords(newest.measured_at_ms!, now)}`;
}

/** The limits and usage of one account (or one profile). */
export function RunwayPanel({
  display,
  limitsProfile,
  usage,
  usageTotal,
  color,
  name,
  now,
  compact = false,
  unreadSaidAbove = false,
  live = null,
  outSaid = false,
  loading = false,
}: {
  display: QuotaDisplayData | undefined;
  /** The profile whose readings draw the week (the account's measured one). */
  limitsProfile: string | null;
  /** Tokens per bucket over the last 7 days. */
  usage: number[] | null;
  usageTotal: number | null;
  color: string;
  name: string;
  now: number;
  compact?: boolean;
  /** Nothing read, and the caller says so in its own line: no dial. */
  unreadSaidAbove?: boolean;
  /** D-117: the sessions working on its Account now (`null`: unknown,
   * the words stay calm); with `outSaid`, an Out line beside it says Out. */
  live?: number | null;
  outSaid?: boolean;
  /** Its limits' first read is under way: the gauges and the week are
   * their skeletons (the standing loading rule), never "Not measured". */
  loading?: boolean;
}): JSX.Element {
  const start = now - 7 * 86_400_000;
  const hour = Math.floor(now / 3_600_000);
  const limits = useCached(limitsProfile ? `limits:${limitsProfile}:${hour}` : null, () => usageLimits(limitsProfile!, start, now), 120_000);
  const week = limits.data?.weekly.points ?? [];
  const five = limits.data?.five_hour.windows ?? [];
  const hasHistory = week.length > 1 || five.length > 0;
  if (loading) {
    return (
      <div className="flex flex-col gap-3.5" aria-busy="true" data-testid="account-runway-skeleton">
        <span className="sr-only">Loading {name}'s limits</span>
        <div className="grid grid-cols-1 gap-3 @min-[500px]:grid-cols-2">
          <GaugeBones />
          <GaugeBones />
        </div>
        <UsageLine usage={null} usageTotal={null} name={name} color={color} reading />
      </div>
    );
  }
  if (display?.unavailable_reason) {
    return (
      <div className="flex flex-col gap-3">
        <p className="text-meta text-ink-2">{display.unavailable_reason}</p>
        <UsageLine usage={usage} usageTotal={usageTotal} name={name} color={color} reading={!!display?.history_reading} />
      </div>
    );
  }
  return (
    <div className="flex flex-col gap-3.5" data-testid="account-runway">
      {limitWindows(display).every((entry) => unread(entry.window)) ? (
        unreadSaidAbove && nothingRead(display) ? null : <BothUnread display={display} />
      ) : (
        <div className="grid grid-cols-1 gap-3 @min-[500px]:grid-cols-2">
          {limitWindows(display).map((entry) => (
            <WindowGauge key={entry.key} name={entry.label} window={entry.window} omitted={entry.omitted} now={now} credits={usingCredits(display) !== null} live={live} outSaid={outSaid} />
          ))}
        </div>
      )}
      {readingLine(display, now) && <p className="-mt-1 text-label text-muted">{readingLine(display, now)}</p>}
      <CreditsLine display={display} now={now} />
      {hasHistory && !compact ? (
        <div className="flex flex-col gap-1.5">
          <p className="flex flex-wrap items-center gap-x-3 gap-y-1 text-label text-muted" aria-hidden="true" data-chart>
            <span className="flex items-center gap-1.5">
              <span className="h-0.5 w-3 rounded-full bg-ink" />
              Week used
            </span>
            <span className="flex items-center gap-1.5">
              <span className="size-2.5 rounded-[3px] opacity-60" style={{ background: color }} />
              Each 5-hour window, at its peak
            </span>
          </p>
          <LimitHistory week={week} windows={five} start={start} end={now} color={color} label={`${name}: the week's limit used, and each 5-hour window, over the last 7 days`} dayWords={daysBetween(start, now)} />
        </div>
      ) : null}
      <UsageLine usage={usage} usageTotal={usageTotal} name={name} color={color} reading={!!display?.history_reading} />
    </div>
  );
}

/** A used-up window its credits carry on past (0.3.2): what's left, and
 * what that means for its sessions. */
function CreditsLine({ display, now }: { display: QuotaDisplayData | undefined; now: number }): JSX.Element | null {
  const using = usingCredits(display);
  if (!using) return null;
  return (
    <p className="-mt-1 flex flex-col gap-0.5 text-label" data-testid="runway-credits">
      <span className="font-medium text-ink">{usingCreditsWords(using)}</span>
      <span className="text-muted">{creditsConsequence(creditsUntil(display), now, "Sessions on it go on")}</span>
    </p>
  );
}

/** The account's tokens over the last 7 days: always shown, measured
 * limits or not; while the first read of the history runs, a zero is
 * "Reading your history…" (the 0.2 walk, F6). */
function UsageLine({ usage, usageTotal, name, color, reading }: { usage: number[] | null; usageTotal: number | null; name: string; color: string; reading: boolean }): JSX.Element {
  // Still being read (the week's first read, or the history's): the
  // figure and its trend are the kit's bones (the standing loading rule:
  // never a bare "—" or a "Reading…" in a figure's place).
  const waiting = usageTotal == null || (reading && usageTotal === 0);
  return (
    <div className="flex items-end gap-3" data-testid="runway-usage" aria-busy={waiting || undefined}>
      <span className="flex shrink-0 flex-col">
        <span className="text-label text-muted">Last 7 days, new tokens</span>
        {waiting ? (
          <TextBone size="section" width="w-24" />
        ) : (
          <span className="text-section tabular-nums text-ink" title={`${Math.round(usageTotal).toLocaleString("en-US")} tokens`}>
            {`${tokenWords(Math.round(usageTotal))} tokens`}
          </span>
        )}
      </span>
      <span className="min-w-0 flex-1">
        {waiting ? <SparkSkeleton height={34} seed={name.length} /> : <Sparkline values={usage ?? []} label={`${name}: tokens over the last 7 days`} color={color} height={34} />}
      </span>
    </div>
  );
}

