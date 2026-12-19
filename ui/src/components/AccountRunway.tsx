/**
 * D-25 — one Account's runway, in words: how much is left in the 5-hour
 * window and this week, when each resets, and (only when it is coming)
 * when this pace runs out. Unmeasured says so; with no account reading
 * yet, the newest session's own quota line is shown and named as such.
 *
 * The one runway: Home's one-line summary (`runwayOf`), the Accounts and
 * Usage cards and the limit dialog (`runwayLines`) all come from here, on
 * `lib/quotaWindow`'s rule. Home kept a copy once, and item A's fix for
 * "100% left" never reached it (ADR-0019: no duplicate logic).
 */
import type { SideMark } from "./SidePanelToggle";
import type { JSX } from "react";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { QuotaDisplayData, WindowDisplay } from "../lib/ipc/quota";
import { READING_LIMITS } from "../lib/history-reading";
import { agoWords, asOfWords, headline, limitWindows, measured, oldReadingWords, usedTokensWords, windowNow, windowView } from "../lib/quotaWindow";
import { resetsLead, resetsWords } from "../lib/time-words";
import { LOW_LEFT, rankByRoom } from "../lib/room";
import { usingCredits, usingCreditsWords, type CreditsCover } from "../lib/credits";
import { RUNWAY_FILL, runwayState, runwayTrack, runwayWidth } from "../lib/runway-look";
import { Bone } from "./skeleton";

export type RunwayLine = {
  label: string;
  left: number | null;
  words: string;
  tone: "ok" | "low" | "out" | "none";
};

/** One window, in words (the one rule: `lib/quotaWindow`). A missing
 * percentage is never "% left" or a filled bar (the 0.0.12 report). */
export function windowLine(label: string, window: WindowDisplay | null | undefined, omitted?: string | null, now: number = Date.now(), refreshing = false): RunwayLine {
  const view = windowView(window, omitted, now, refreshing);
  return { label, left: view.left, words: view.words, tone: view.tone };
}

/** Every limit (the 5 hours, the week, each model's own week), plus the
 * session fallback when none is measured. */
/** AJ-E2114 R3: a side column's loudest need from the accounts' runway it
 * shows, for its slim edge when folded: a window used up (red) or nearly
 * (amber), as the runway draws it. */
export function runwayMark(...displays: Array<QuotaDisplayData | undefined>): SideMark {
  const tones = displays.flatMap((display) => (!display || display.unavailable_reason ? [] : runwayLines(display).map((line) => line.tone)));
  if (tones.includes("out")) return "danger";
  return tones.includes("low") ? "warning" : null;
}

/** The fallback line's label: the room as its newest session last read it. */
export const SESSION_READING = "Last read in a session";

export function runwayLines(display: QuotaDisplayData | undefined, sessions: InstanceInfo[] = [], now: number = Date.now()): RunwayLine[] {
  // 0.3.2: a used-up window its credits carry on past isn't a stop: amber,
  // not red (the credits line says why).
  const credits = usingCredits(display) !== null;
  const lines = limitWindows(display)
    .map((entry) => windowLine(entry.label, entry.window, entry.omitted, now, display?.refreshing === true))
    .map((line) => (credits && line.tone === "out" ? { ...line, tone: "low" as const } : line));
  if (lines.some((line) => line.left !== null)) return lines;
  const reading = sessionFallback([windowNow(display?.five_hour, now), windowNow(display?.weekly, now)], sessions, now);
  if (!reading) return lines;
  const left = Math.max(0, Math.round(100 - reading.used_percentage));
  return [
    {
      label: SESSION_READING,
      left,
      words: `${left}% left${reading.resets_at_ms ? ` · ${resetsWords(reading.resets_at_ms)}` : ""}`,
      tone: left === 0 ? "out" : left <= 25 ? "low" : "ok",
    },
  ];
}

/** The newest session's own quota reading, when the account has none: a
 * real reading (the newest one wins), never a guess. None once a window
 * (`windows`: the account's two, as they stand now, `windowNow`) has
 * reset since the vendor's last reading, or when the session's own
 * reading has passed its reset: an old window's "% left" must not come
 * back as the new one's (review of #120). */
function sessionFallback(
  windows: ReadonlyArray<WindowDisplay | null | undefined>,
  sessions: InstanceInfo[],
  now: number,
): NonNullable<InstanceInfo["quota"]> | undefined {
  if (windows.some((window) => window?.state === "reset")) return undefined;
  const reading = sessions
    .filter((s) => s.quota != null)
    .sort((a, b) => (b.last_activity_ms ?? b.started_at_ms) - (a.last_activity_ms ?? a.started_at_ms))[0]?.quota;
  if (reading == null || (reading.resets_at_ms != null && reading.resets_at_ms <= now)) return undefined;
  return reading;
}

/** One of an account's two windows, as the runway names it. */
type Slot = { key: "five_hour" | "weekly"; label: string; phrase: string; window: WindowDisplay | null | undefined };
/** The runway's line, and the window its figure and reset come from.
 * `age` is how old its reading is, when it's old ("as of 2 days ago",
 * F-rc3c-1): already in `words`; a line that shows `resets` in their
 * place says it after them (`runwayDetail`). D-181: `estimated`, the
 * figure is the estimate since an old reading (its `age` is then that
 * reading, "last reading 29% left, from the Claude app, 1 day ago"); `ago`,
 * an old reading's age for a figure shown on its own ("29% left 1 day
 * ago"). */
export type Runway = { left: number | null; words: string; resets: string | null; resetsAtMs?: number | null; credits?: CreditsCover | null; window?: WindowDisplay; age?: string | null; estimated?: boolean; ago?: string | null };

/** The runway from the measured windows (`known`, at least one): the
 * tighter one's figure. 0.4.4: out on more than one window, it has room
 * again only when the last of them resets. The backend's one answer
 * (`room_back`) says which and when (a lab's tiles said 7:06 PM, its
 * notice Sun 5:06 PM); a reading without it (an older one), or one whose
 * window has reset since (`windowNow`), goes by the tighter window.
 * F-rc3c-1: an old reading says how old (`oldReadingWords`), the older of
 * the two the line draws on. */
function measuredRun(display: QuotaDisplayData | undefined, known: Array<Slot & { window: WindowDisplay & { percentage: number } }>, now: number): Runway {
  // D-181: each window by its headline (an old reading's worse estimate
  // since leads), so the tighter one and its figure never come from a
  // stale reading that reads as current.
  const refreshing = display?.refreshing === true;
  const heads = known.map((entry) => ({ entry, head: headline(entry.window, now, refreshing) }));
  const tight = heads.reduce((a, b) => (a.head.left <= b.head.left ? a : b));
  const tightest = tight.entry;
  const left = tight.head.left;
  if (tight.head.estimated && usingCredits(display) === null) {
    const resetsAtMs = tightest.window.resets_at_ms ?? null;
    const words = resetsAtMs != null ? resetsWords(resetsAtMs, now) : null;
    return {
      left,
      words: `About ${left}% left ${tightest.phrase} now (estimated) · ${tight.head.last}${modelWeekNote(display, left, now)}`,
      resets: words ? `${tightest.label} ${words}` : null,
      resetsAtMs,
      credits: null,
      window: tightest.window,
      age: tight.head.last,
      estimated: true,
    };
  }
  const back = left === 0 ? display?.room_back : undefined;
  const backed = back ? known.find((entry) => entry.key === back.window) : undefined;
  const holding = backed ?? tightest;
  const resetsAtMs = back && backed ? back.at_ms : (holding.window.resets_at_ms ?? null);
  const words = resetsAtMs != null ? resetsWords(resetsAtMs, now) : null;
  const credits = usingCredits(display);
  const read = [tightest, holding].map((entry) => entry.window.measured_at_ms).filter((ms): ms is number => ms != null);
  const age = credits || read.length === 0 ? null : oldReadingWords(Math.min(...read), display?.refreshing === true, now);
  // D-181: a figure shown on its own ("29% left") carries the age too.
  const ago = age ? agoWords(Math.min(...read), now) : null;
  return {
    left,
    words: credits ? usingCreditsWords(credits, display?.credits?.as_of_ms) : `${left}% left ${holding.phrase}${age ? ` · ${age}` : ""}${modelWeekNote(display, left, now)}`,
    resets: words ? `${holding.label} ${words}` : null,
    resetsAtMs,
    credits,
    window: holding.window,
    age,
    ago,
  };
}

/** The line under a runway's figure: when it resets, with how old its
 * reading is when it's old ("Week resets Fri 12:00 PM · as of 2 days
 * ago"); without a reset, its words (which say the age themselves). */
export function runwayDetail(run: Pick<Runway, "words" | "resets" | "age">): string {
  if (!run.resets) return run.words;
  return run.age ? `${run.resets} · ${run.age}` : run.resets;
}

/** Home's one line for an account: % left of the tighter measured window,
 * else the newest session's own reading, else why there is none. A window
 * used up while its credits carry the work on says so ("Using credits ·
 * 14,150 left", 0.3.2), never only "0% left". Out of room, its reset is
 * when it has room again (`measuredRun`). Each window as it stands at
 * `now` (`windowNow`): one whose reset has passed is history, never Out. */
export function runwayOf(display: QuotaDisplayData | undefined, sessions: InstanceInfo[] = [], now: number = Date.now()): Runway {
  // A tool that doesn't report its limits, or has no source: its reason,
  // never a window's numbers.
  if (display?.unavailable_reason) return { left: null, words: display.unavailable_reason, resets: null };
  const windows: Slot[] = [
    { key: "five_hour", label: "5-hour window", phrase: "in the 5-hour window", window: windowNow(display?.five_hour, now) },
    { key: "weekly", label: "Week", phrase: "this week", window: windowNow(display?.weekly, now) },
  ];
  const known = windows.filter((entry): entry is Slot & { window: WindowDisplay & { percentage: number } } => measured(entry.window));
  if (known.length > 0) return measuredRun(display, known, now);
  const reading = sessionFallback(
    windows.map((entry) => entry.window),
    sessions,
    now,
  );
  if (reading) {
    const left = Math.max(0, Math.round(100 - reading.used_percentage));
    return {
      left,
      words: `${left}% left, from its latest session`,
      resets: reading.resets_at_ms != null ? resetsLead(reading.resets_at_ms, now) : null,
      resetsAtMs: reading.resets_at_ms ?? null,
    };
  }
  if (windows.some((entry) => entry.window?.state === "learning")) {
    return { left: null, words: "Measuring — shows after a little use", resets: null };
  }
  const reset = windows.find((entry) => entry.window?.state === "reset");
  if (reset) {
    // The last reading, as history ("Last reading 13 h ago: 40% used; …").
    return { left: null, words: windowView(reset.window, null, now).words, resets: null };
  }
  // The 0.2 walk (F6): while the first read runs, not measured may only
  // be not read yet.
  if (display?.history_reading) return { left: null, words: READING_LIMITS, resets: null };
  const used = usedTokensWords(windows.map((entry) => entry.window));
  return { left: null, words: `Not measured yet${used ? ` · used ${used}` : ""}`, resets: null };
}

/** A week on one model only limits that model alone, so it never sets an
 * account's room (a session on another model doesn't touch it, and which
 * model new work will use isn't known). Only when it's tighter than the
 * account's own figure and low does the line say so ("· Fable: 10% left
 * this week"), so a pick for new work is never blind to it. */
function modelWeekNote(display: QuotaDisplayData | undefined, accountLeft: number, now: number): string {
  const low = (display?.model_weeks ?? [])
    .map((entry) => ({ ...entry, window: windowNow(entry.window, now) }))
    .filter((entry): entry is typeof entry & { window: WindowDisplay & { percentage: number } } => measured(entry.window))
    .map((entry) => ({ model: entry.model, left: Math.max(0, Math.round(100 - entry.window.percentage)) }))
    .filter((entry) => entry.left <= LOW_LEFT && entry.left < accountLeft)
    .sort((a, b) => a.left - b.left)[0];
  return low ? ` · ${low.model}: ${low.left}% left this week` : "";
}

/** Where to start new work, in words, from the one runway (QA batch 8:
 * Home recommended an account with 6% left because the others weren't
 * measured). `rows` are the Accounts, one runway each (D-62: named as
 * Accounts, never by an App; `accountAdvice` builds them), the
 * signed-in ones only: a signed-out account can't take work. `best` is
 * one with room, never a low one; `words` says so, or why it can't tell. */
export function newWorkAdvice<T extends { name: string; run: { left: number | null; credits?: CreditsCover | null } }>(rows: T[]): { best: { row: T; left: number } | null; words: string | null } {
  const runs = rows.map((row) => ({ row, left: row.run.left, credits: row.run.credits ?? null }));
  // The one order by room (`lib/room`): the switch and New session rank
  // and suggest by the same rule.
  const ranked = rankByRoom(runs, (run) => run.left, undefined, (run) => run.credits !== null);
  const first = ranked.find((run) => run.left !== null);
  if (!first) return { best: null, words: null };
  const top = { row: first.item.row, left: first.left! };
  const unmeasured = ranked.filter((run) => run.left === null).map((run) => run.item.row.name);
  // Who isn't measured, by name when it's one ("Claude Pro isn't measured yet").
  const unknown =
    unmeasured.length === 1 ? `${unmeasured[0]} isn't measured yet` : `${unmeasured.length} others aren't measured yet`;
  const name = top.row.name;
  if (first.suggested) {
    return {
      best: top,
      words: unmeasured.length === 0 ? `Best for new work: ${name}, ${top.left}% left.` : `${name} has ${top.left}% left; ${unknown}.`,
    };
  }
  // 0.3.2: none has room in its window; the first goes on with credits.
  if (first.kind === "credits" && unmeasured.length === 0) {
    return { best: null, words: `No account has room in its window: ${name} is using its credits.` };
  }
  return {
    best: null,
    words:
      unmeasured.length === 0
        ? `Every account is low: ${name} has the most, ${top.left}% left.`
        : `${name} has ${top.left}% left, and ${unknown}, so AI Juggler can't tell which has room.`,
  };
}

/** The account's credits in words, with who reported them and when,
 * when its tool reports them ("Credits: 16.25 · reported by Codex, as of
 * 12 min ago"); while they carry a used-up window on, it says so ("Using
 * credits · 14,150 left · reported by …", 0.3.2). */
export function creditsWords(display: QuotaDisplayData | undefined): string | null {
  const credits = display?.credits;
  if (credits == null) return null;
  const by = `reported by ${credits.source}, ${asOfWords(credits.as_of_ms)}`;
  const using = usingCredits(display);
  if (using) return `${usingCreditsWords(using)} · ${by}`;
  const number = credits.balance != null && credits.balance.trim() !== "" ? Number(credits.balance) : NaN;
  const amount = credits.unlimited ? "unlimited" : Number.isFinite(number) ? number.toLocaleString("en-US", { maximumFractionDigits: 2 }) : credits.balance;
  if (amount == null) return null;
  return `Credits: ${amount} · ${by}`;
}

/** "At this pace it runs out in about 40 min" — only when it will. */
export function paceWords(display: QuotaDisplayData | undefined): string | null {
  const forecast = display?.forecast;
  if (!forecast || forecast.state !== "exhausts" || forecast.tte_min == null) return null;
  const minutes = Math.round(forecast.tte_min);
  const span = minutes >= 90 ? `${Math.round(minutes / 60)} h` : `${minutes} min`;
  return `At this pace it runs out in about ${span}`;
}

const WORDS: Record<RunwayLine["tone"], string> = {
  ok: "text-muted",
  low: "text-warning",
  out: "text-danger",
  none: "text-muted",
};

export function AccountRunway({
  display,
  sessions = [],
}: {
  display: QuotaDisplayData | undefined;
  sessions?: InstanceInfo[];
}): JSX.Element {
  if (display?.unavailable_reason) {
    return (
      <p className="text-xs text-ink-2" data-testid="account-runway">
        {display.unavailable_reason}
      </p>
    );
  }
  const lines = runwayLines(display, sessions);
  const pace = paceWords(display);
  const credits = creditsWords(display);
  return (
    <div className="flex flex-col gap-2.5" data-testid="account-runway">
      <div className="grid gap-x-6 gap-y-2.5 sm:grid-cols-2">
        {lines.map((line) => {
          // PAT-COLOR: the bar's colour follows its state (lib/runway-look).
          const state = runwayState(line.left, line.tone !== "out");
          return (
            <div key={line.label} className="flex min-w-0 flex-col gap-1">
              <span className="text-label font-medium text-ink">{line.label}</span>
              <span aria-hidden="true" className={"h-1.5 overflow-hidden rounded-full " + runwayTrack(state)} data-state={state}>
                <span className={"block h-full rounded-full " + RUNWAY_FILL[state]} style={{ width: `${runwayWidth(line.left, state)}%` }} />
              </span>
              <span className={"text-label " + WORDS[line.tone]}>{line.words}</span>
            </div>
          );
        })}
      </div>
      {credits && (
        <p className={"text-label " + (usingCredits(display) ? "text-ink" : "text-muted")} data-testid="account-runway-credits">
          {credits}
        </p>
      )}
      {pace && (
        <p className="text-label text-warning" data-testid="account-runway-pace">
          {pace}
        </p>
      )}
    </div>
  );
}

/** The account's room in the one runway's words (`runwayOf`): the same
 * sentence Home shows, never a bare or defaulted number. */
export function RunwayWords({ display, sessions = [], loading = false }: { display?: QuotaDisplayData; sessions?: InstanceInfo[]; loading?: boolean }): JSX.Element {
  // The same words as Home for the same account: its sessions' newest
  // reading when the account has none, else "Not measured yet" (AJ-E1535);
  // never "Not measured yet" before the readings have answered.
  return (
    <span className="text-label text-muted" data-testid="launch-runway" aria-busy={loading || undefined}>
      {loading ? (
        // Its room's line as it lands (the standing loading rule).
        <>
          <span className="sr-only">Checking its room</span>
          <Bone className="inline-block h-2 w-40 rounded align-middle" />
        </>
      ) : (
        runwayOf(display, sessions).words
      )}
    </span>
  );
}
