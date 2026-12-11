/**
 * One window clock (5-hour or weekly), in words — the single rule every
 * surface uses: Home's runway, the Accounts cards, Usage, the inspector's
 * rings and the limit dialog.
 *
 * The 0.0.12 report: every actively used account read "100% left · resets
 * Wed 03:07 PM". The window had use but no measured sample, and a missing
 * percentage was read as 0% used. Now:
 * - "% left" and a filled bar come only from a percentage the backend
 *   sent (Measured, or Computed from a cap the user confirmed);
 * - without one, it says "Not measured yet", with the tokens it measured
 *   in the window when there are any;
 * - a reset time shows only when it is known: the vendor's, or a known
 *   weekly schedule. The backend sends none otherwise (P12: a time guessed
 *   from local use read "now" under steady use);
 * - a measured percentage says when it was read ("as of 12 min ago"); once
 *   the window it describes has reset with no newer reading, the window
 *   says "Not measured since the reset" — never 0%, never the old number.
 */
import type { QuotaDisplayData, WindowDisplay } from "./ipc/quota";
import { compactCount } from "./compact";
import { clock, pastWhen, resetsWords, whenWords } from "./time-words";

export type WindowTone = "ok" | "low" | "out" | "none";

/** One limit an account shows, with its name on screen. `model` is set for
 * a week on one model only. */
export interface LimitWindow {
  key: string;
  label: string;
  window: WindowDisplay | null | undefined;
  omitted: string | null | undefined;
  model: string | null;
}

/** Every limit of an account, in the order every surface shows them: the
 * 5 hours, the week, then each week on one model only ("This week · Fable
 * only", the maintainer's report on 0.1.6: a team seat's only week read
 * as "no weekly limit"). With no all-models week but a model's, the
 * model's weeks stand alone: its line would only say why it's absent. */
export function limitWindows(display: QuotaDisplayData | undefined): LimitWindow[] {
  const models = display?.model_weeks ?? [];
  const week: LimitWindow = { key: "weekly", label: "This week", window: display?.weekly, omitted: display?.weekly_omitted_reason, model: null };
  return [
    { key: "five_hour", label: "5-hour window", window: display?.five_hour, omitted: display?.five_hour_omitted_reason, model: null },
    ...(display?.weekly == null && models.length > 0 ? [] : [week]),
    ...models.map((entry) => ({ key: `model:${entry.model}`, label: `This week · ${entry.model} only`, window: entry.window, omitted: null, model: entry.model })),
    // AJ-E1603 R3: a month, only where the tool's service reports one
    // (Kimi Code's); a tool with none shows no month (D-127).
    ...(display?.monthly ? [{ key: "monthly", label: "This month", window: display.monthly, omitted: null, model: null }] : []),
  ];
}

export interface WindowView {
  /** Percent left — ONLY when a percentage was measured or computed. */
  left: number | null;
  /** The line, in words. */
  words: string;
  tone: WindowTone;
  /** The reset, in words ("resets at 3:07 PM", "resets Wed 3:07 PM"); null
   * when none is known. */
  resets: string | null;
}

/** "as of 12 min ago" under an hour, "as of 3:12 PM" under a day, then
 * "as of Oct 19": when a vendor's reading was taken. */
export function asOfWords(ms: number, now: number = Date.now()): string {
  const age = now - ms;
  if (age < 60_000) return "as of just now";
  if (age < 3_600_000) return `as of ${Math.round(age / 60_000)} min ago`;
  if (age < 86_400_000) return `as of ${clock(ms)}`;
  return `as of ${new Date(ms).toLocaleDateString([], { month: "short", day: "numeric" })}`;
}

/** "just now", "12 min ago", "13 h ago", "3 days ago": how old a reading is. */
export function agoWords(ms: number, now: number = Date.now()): string {
  const age = Math.max(0, now - ms);
  if (age < 60_000) return "just now";
  if (age < 3_600_000) return `${Math.round(age / 60_000)} min ago`;
  if (age < 86_400_000) return `${Math.round(age / 3_600_000)} h ago`;
  const days = Math.round(age / 86_400_000);
  return `${days} day${days === 1 ? "" : "s"} ago`;
}

/** When a reading was taken, with its source when the backend named one:
 * "from the Claude app, 55 min ago", else "as of 12 min ago". While this
 * start's first read runs (`refreshing`), an old one says so too ("from
 * the Claude app, 2 days ago, refreshing…"). */
export function readingWords(window: WindowDisplay, now: number = Date.now(), refreshing = false): string | null {
  if (window.measured_at_ms == null) return null;
  const words = window.source_words ? `from ${window.source_words}, ${agoWords(window.measured_at_ms, now)}` : asOfWords(window.measured_at_ms, now);
  return refreshing && isOld(window.measured_at_ms, now) ? `${words}, ${REFRESHING}` : words;
}

/** F-rc3c-1 (the 0.4.6 rc3c walk: two days after the Dev build last ran,
 * Home's runway, the app cards and the rail's marks showed two-day-old
 * readings as current; one account read "34% left this week" though it
 * was out, two read "Out" with room): a reading older than this says how
 * old it is wherever a runway line or an Out mark shows it.
 *
 * Fifteen minutes (0.5.9, D-197; it was an hour): every Account's
 * reading is kept younger than that, so one older has missed its refresh
 * and says how old it is wherever it shows. A reading can't be counted on to stay that young, though:
 * the Claude app writes its meter only after its own usage check, which
 * it pauses unless its menu-bar icon was opened in the last day (the
 * maintainer's report on 0.5.6: a day-old "29% left" while the week was
 * nearly used up); Claude Code's own `/usage`, asked every 15 minutes
 * while a profile is in use, and a status line or a rollout at every
 * turn bring newer ones when they can. Older, use since (here, another
 * Mac, the web) may have moved it a long way: a 5-hour window can be a
 * fifth through. So the figure says how old it is and, with an estimate
 * of the calls since, leads with the estimate (D-181, `headline`). It's
 * also where "as of" stops counting minutes. */
export const READING_OLD_MS = 15 * 60_000;

/** Said after an old reading's age while this start's first read of the
 * tools' records runs (`QuotaDisplayData.refreshing`): a newer reading
 * may be on its way. */
const REFRESHING = "refreshing…";

function isOld(measuredAtMs: number, now: number): boolean {
  return now - measuredAtMs >= READING_OLD_MS;
}

/** How old a reading is, said beside its figure only when it's old
 * (`READING_OLD_MS`): "as of 2 days ago", and while this start's first
 * read runs, "as of 2 days ago, refreshing…". `null` for a fresh one, or
 * one with no time: a fresh reading's line reads as before. */
export function oldReadingWords(measuredAtMs: number | null | undefined, refreshing = false, now: number = Date.now()): string | null {
  if (measuredAtMs == null || !isOld(measuredAtMs, now)) return null;
  return `as of ${agoWords(measuredAtMs, now)}${refreshing ? `, ${REFRESHING}` : ""}`;
}

/** A window as it stands at `now`: a reading whose window's reset has
 * passed describes a window that's over, so it's history ("reset"), never
 * the window now, never Out (F-rc3c-1). The backend makes the same call
 * when it reads (`ResetSinceReading`); a screen makes it again because it
 * keeps a reading and shows it later (a screen's first frame, between two
 * reads). */
export function windowNow(window: WindowDisplay | null | undefined, now: number = Date.now()): WindowDisplay | null | undefined {
  if (window == null || window.resets_at_ms == null || window.resets_at_ms > now) return window;
  if (window.state !== "tracking" && window.state !== "stale" && window.state !== "exhausted") return window;
  return {
    ...window,
    state: "reset",
    percentage: null,
    projected_pct: null,
    resets_at_ms: null,
    reset_basis: null,
    runway: null,
    last_used_pct: window.state === "exhausted" ? 100 : window.percentage,
  };
}

/** When an account runs out at this pace, with its basis — or that there
 * isn't enough use to say, never "≈0 min" (QA, P26: a null forecast read
 * as "exhausts ≈0 min · Estimate" on every row). */
export function forecastWords(tteMin: number | null, confidence: string): string {
  return tteMin != null ? `exhausts ≈${Math.round(tteMin)} min · ${confidence}` : "Not enough use to forecast";
}

/** The reset in words, when one is known (`resetsWords`' one rule). */
export function resetWords(window: WindowDisplay | null | undefined, now: number = Date.now()): string | null {
  if (window?.resets_at_ms == null) return null;
  return resetsWords(window.resets_at_ms, now);
}

/** 12,345 → "12k", 1,234,567 → "1.2M", 10,329,000,000 → "10.3B" (tokens used in the window). */
export function tokenWords(tokens: number): string {
  // No decimal for thousands, nor from 10M (or 100B) on.
  return compactCount(tokens, (value, suffix) => (suffix === "k" || (suffix === "M" ? value >= 10 : value >= 100) ? 0 : 1));
}

/** A window's tokens as every screen counts them: new tokens, like
 * Usage's "New tokens" (the 0.2 walk, F15: 7.7B on a session page
 * against 4.4M on Usage for one account; 0.3.7: input, cache writes,
 * output and reasoning). A reading without that split
 * counts cache too, and says so. `null` when it used none. */
export function usedTokensWords(windows: ReadonlyArray<WindowDisplay | null | undefined>): string | null {
  const io = windows.filter((w): w is WindowDisplay => w != null);
  if (io.length === 0) return null;
  if (io.every((w) => w.burned_io_tokens != null)) {
    const most = Math.max(...io.map((w) => w.burned_io_tokens!));
    return most > 0 ? `${tokenWords(most)} new tokens` : null;
  }
  const most = Math.max(...io.map((w) => w.burned_tokens));
  return most > 0 ? `${tokenWords(most)} tokens, cache included` : null;
}

/** The estimate of "left now" from the calls made since the vendor's
 * reading (0.3.7, the usage audit: it was added to the reading and still
 * said Measured): apart, and called an estimate. `null` without one. */
export function projectedWords(window: WindowDisplay): string | null {
  if (window.projected_pct == null) return null;
  return `estimated ${Math.max(0, Math.round(100 - window.projected_pct))}% left now`;
}

/** What a window's figure leads with (D-181, `headline`). */
export interface Headline {
  /** Percent left to show, draw and rank by: the estimate when it leads. */
  left: number;
  /** The figure in words: "71% left", "About 0% left now (estimated)",
   * "29% left 1 day ago". */
  figure: string;
  /** The reading behind an estimate ("last reading 29% left, from the
   * Claude app, 1 day ago"), or an old reading's source ("from the Claude
   * app"); `null` for a fresh reading. */
  last: string | null;
  /** The figure is the estimate since an old reading, not the reading. */
  estimated: boolean;
  /** The reading is old (`READING_OLD_MS`). */
  old: boolean;
}

/** D-181 (the maintainer's report on 0.5.6: the Runway said "29% left"
 * from a day-old reading while the week was nearly used up, and only a
 * trailing "estimated 0% left now" hinted otherwise): a measured window's
 * figure. A fresh reading leads as it is. An old one never reads as
 * current: with an estimate of the calls since that's worse, the estimate
 * leads (figure, tone and bar) and the reading follows as history, "About
 * 0% left now (estimated) · last reading 29% left, from the Claude app, 1
 * day ago"; without one, the figure carries its age, "29% left 1 day
 * ago". */
export function headline(window: WindowDisplay & { percentage: number }, now: number = Date.now(), refreshing = false): Headline {
  const read = Math.max(0, Math.round(100 - window.percentage));
  const at = window.measured_at_ms;
  if (at == null || !isOld(at, now)) return { left: read, figure: `${read}% left`, last: null, estimated: false, old: false };
  const ago = agoWords(at, now);
  const more = refreshing ? `, ${REFRESHING}` : "";
  const projected = window.projected_pct;
  if (projected != null && Number.isFinite(projected) && projected > window.percentage) {
    const left = Math.max(0, Math.round(100 - projected));
    const from = window.source_words ? `from ${window.source_words}, ` : "";
    return { left, figure: `About ${left}% left now (estimated)`, last: `last reading ${read}% left, ${from}${ago}${more}`, estimated: true, old: true };
  }
  const from = window.source_words ? `from ${window.source_words}${more}` : refreshing ? REFRESHING : null;
  return { left: read, figure: `${read}% left ${ago}`, last: from, estimated: false, old: true };
}

/** True when the window carries a real percentage (never a default). */
export function measured(window: WindowDisplay | null | undefined): window is WindowDisplay & { percentage: number } {
  return (
    window != null &&
    typeof window.percentage === "number" &&
    Number.isFinite(window.percentage) &&
    window.state !== "unknown" &&
    window.state !== "learning" &&
    window.state !== "unmeasured" &&
    window.state !== "reset"
  );
}

/** When a limit was hit: "Hit its limit at 7:41 PM" today, and on another
 * day its day too ("Hit its limit Sat 7:41 PM"), never a bare clock that
 * reads as today's (0.5.5 J24: a five-day-old hit read "at 7:41 PM"). */
function hitWords(hitMs: number, now: number = Date.now()): string {
  const when = pastWhen(hitMs, now);
  return `Hit its limit ${when === clock(hitMs) ? `at ${when}` : when}`;
}

/** One window, in words. `omitted` is the backend's reason when this
 * plan has no such window; `refreshing`, this start's first read runs
 * (an old reading says so). */
export function windowView(held: WindowDisplay | null | undefined, omitted?: string | null, now: number = Date.now(), refreshing = false): WindowView {
  const window = windowNow(held, now);
  if (!window) return { left: null, words: omitted ?? "Not measured yet", tone: "none", resets: null };
  if (window.state === "learning") {
    return { left: null, words: "Measuring — shows after a little use", tone: "none", resets: null };
  }
  if (window.state === "reset") {
    // The last reading stays as history only, never as the window now.
    if (window.last_used_pct != null && window.measured_at_ms != null) {
      const from = window.source_words ? ` (${window.source_words})` : "";
      return {
        left: null,
        words: `Last reading ${agoWords(window.measured_at_ms, now)}${from}: ${Math.round(window.last_used_pct)}% used; that window has reset since`,
        tone: "none",
        resets: null,
      };
    }
    return { left: null, words: "Not measured since the reset", tone: "none", resets: null };
  }
  const resets = resetWords(window, now);
  const reading = readingWords(window, now, refreshing);
  const asOf = reading ? ` · ${reading}` : "";
  if (window.state === "exhausted") {
    // Claude Code's own record of hitting the limit: when, and the reset.
    if (window.source === "api_retry" && window.measured_at_ms != null) {
      return { left: 0, words: `${hitWords(window.measured_at_ms, now)}${resets ? ` · ${resets}` : ""}`, tone: "out", resets };
    }
    const until = window.resets_at_ms != null ? ` until ${whenWords(window.resets_at_ms, now)}` : "";
    return { left: 0, words: `Used up${until}${asOf}`, tone: "out", resets };
  }
  if (!measured(window)) {
    const tokens = usedTokensWords([window]);
    const used = tokens ? ` · used ${tokens}` : "";
    const when = window.state === "unknown" ? "" : resets ? ` · ${resets}` : "";
    return { left: null, words: `Not measured yet${used}${when}`, tone: "none", resets };
  }
  const head = headline(window, now, refreshing);
  const left = head.left;
  const tone: WindowTone = left === 0 ? "out" : left <= 25 ? "low" : "ok";
  const reset = resets ? ` · ${resets}` : "";
  // D-181: an estimate since an old reading leads; the reading follows.
  if (head.estimated) return { left, words: `${head.figure} · ${head.last}${reset}`, tone, resets };
  if (left === 0) {
    return { left: 0, words: `Used up${window.resets_at_ms != null ? ` until ${whenWords(window.resets_at_ms, now)}` : ""}${asOf}`, tone: "out", resets };
  }
  // D-181: an old reading's figure says its age ("29% left 1 day ago").
  if (head.old) return { left, words: `${head.figure}${head.last ? `, ${head.last}` : ""}${reset}`, tone, resets };
  // The "as of" says how old a reading is; without one, stale says so.
  const stale = !asOf && window.state === "stale" ? " · last known" : "";
  const now_ = projectedWords(window);
  return { left, words: `${left}% left${reset}${asOf}${stale}${now_ ? ` · ${now_}` : ""}`, tone, resets };
}
