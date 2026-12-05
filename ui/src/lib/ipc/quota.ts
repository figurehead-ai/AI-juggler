/**
 * AJ-E610, #120 — the quota display: each account's window clocks,
 * renewal, forecast and credits, as every quota surface reads them
 * (ENGINEERING-GUIDE U3: the feature's calls; the backend's
 * `features::quota`). Moved from bridge.ts (the size budget).
 */
import { call } from "./transport";
import { hasLiveBackend } from "../bridge";
import type { Page } from "../../types/generated/Page";
import type { PageRequest } from "../../types/generated/PageRequest";
import type { UnlinkedHitInfo } from "../../types/generated/UnlinkedHitInfo";

/** AJ-E610: one window clock's typed rendered state. */
export interface WindowDisplay {
  /** `unmeasured`: use seen, no percentage (no sample, no confirmed cap). */
  /** `reset`: the window the last reading described has reset since;
   * nothing is known about the new one. */
  state: "unknown" | "learning" | "unmeasured" | "tracking" | "stale" | "exhausted" | "reset";
  /** The vendor's own reading, as of `measured_at_ms`, when the badge is
   * Measured. */
  percentage: number | null;
  /** An estimate of the percent used now, from the calls made since the
   * reading (0.3.7): shown apart, as an estimate; absent when it would
   * read the same. */
  projected_pct?: number | null;
  badge: string | null;
  stale_note_ms: number | null;
  resets_at_ms: number | null;
  /** Where `resets_at_ms` came from; null with it (a reset time is
   * known or absent, never estimated). */
  reset_basis: "measured" | "calendar" | null;
  /** When the vendor's reading was taken: the "as of" beside a measured
   * percentage. */
  measured_at_ms: number | null;
  burned_tokens: number;
  /** The window's new tokens, as Usage counts them (the 0.2 walk, F15;
   * 0.3.7: input, cache writes, output and reasoning); absent from a
   * reading that predates it. */
  burned_io_tokens?: number;
  burned_credits: number | null;
  headroom_tokens: number | null;
  /** AJ-E1512: sessions left and the burn-down (absent without a measured
   * reading of a window that hasn't reset). */
  runway?: RunwayDisplay | null;
  /** Where the reading behind it came from (`statusline`, `rollout`,
   * `desktop_app`, `usage_cache`, `api_retry`, `driven`), when known. */
  source?: string | null;
  /** That source in words, from the tool's spec ("the Claude app"). */
  source_words?: string | null;
  /** In `reset` only: what the last reading said, as history. */
  last_used_pct?: number | null;
}

/** AJ-E1512: a window's runway — worked out from the vendor's readings of
 * it and the account's typical session (`juggler_core::quota_runway`). */
export interface RunwayDisplay {
  /** The window's readings so far, oldest first: `[epoch ms, percent used]`. */
  series: [number, number][];
  starts_ms: number;
  resets_at_ms: number;
  used_pct: number;
  /** The recent pace, percent of the window per hour. */
  pct_per_hour: number | null;
  /** When it runs out at that pace — only when before the reset. */
  exhausts_at_ms: number | null;
  /** A typical session's cost, percent of the window. */
  session_pct: number | null;
  sessions_left: number | null;
  sessions_counted: number;
  /** `measured|computed|estimated`: the lowest of what went in. */
  badge: string;
}

/** AJ-E610: the subscription clock's typed state (calendar line, D-12). */
interface RenewalDisplay {
  state: "none" | "set" | "approaching" | "overdue";
  label: string;
  entered_by_user: boolean;
}

/** AJ-E610: the forecast pill data. */
export interface ForecastDisplay {
  state: "learning" | "wont-exhaust" | "exhausts" | "no-headroom";
  tte_min: number | null;
  range_min: number | null;
  range_max: number | null;
  badge: string;
}

/** AJ-E610: the two-clock display for one account. */
export interface QuotaDisplayData {
  /** The first read of the tools' history is still running: what isn't
   * measured may only not be read yet (the 0.2 walk, F6). */
  history_reading?: boolean;
  /** F-rc3c-1: this start's first read of the tools' records hasn't
   * finished: an old reading may be about to be replaced, and says so
   * ("as of 2 days ago, refreshing…"). Absent from an older backend. */
  refreshing?: boolean;
  account: string;
  /** AJ-E3210 (D-135): the Account its readings were read under: the
   * folder's own (its CLI's), or another Account's App on the folder (a
   * Claude app profile on its own sign-in); absent or null: the folder's,
   * read before readings were tagged. */
  signed_in_as?: string | null;
  five_hour: WindowDisplay | null;
  five_hour_omitted_reason: string | null;
  weekly: WindowDisplay | null;
  weekly_omitted_reason: string | null;
  renewal: RenewalDisplay;
  forecast: ForecastDisplay;
  unavailable_reason: string | null;
  /** Codex's credits, from its own rollouts. */
  credits: CreditsDisplay | null;
  /** Weekly limits on one model only ("This week · Fable only"), each a
   * real limit shown beside the all-models windows; it limits that model
   * alone, so it never ranks the account. */
  model_weeks?: ModelWeekDisplay[];
  /** AJ-E1603 R3: the month, for a tool whose service reports one (Kimi
   * Code's); shown only, it doesn't rank the account. Absent or `null`
   * when none is read. */
  monthly?: WindowDisplay | null;
  /** 0.4.4: out of room, when it has room again: the latest reset among
   * its used-up windows (`juggler_core::quota::room_back`), the one time
   * every surface gives; `null` when no window is used up. */
  room_back?: RoomBack | null;
}

/** When an account out of room has room again, and the window that keeps
 * it out longest. `at_ms` is `null` only when a used-up window's reset
 * truly isn't known. */
export interface RoomBack {
  window: "five_hour" | "weekly";
  at_ms: number | null;
}

/** A weekly limit on one model only, by the model's name ("Fable"). */
interface ModelWeekDisplay {
  model: string;
  window: WindowDisplay;
}

/** An account's credits, as its tool reports them. */
export interface CreditsDisplay {
  has_credits: boolean;
  unlimited: boolean;
  balance: string | null;
  as_of_ms: number;
  /** Who reported it: the tool's name ("Codex"). */
  source: string;
  /** 0.3.2: read over 6 hours ago; its balance is no longer trusted. */
  stale?: boolean;
}

/** AJ-E610: one account's two clocks (engine-evaluated). */
export async function quotaDisplay(account: string): Promise<QuotaDisplayData> {
  if (!hasLiveBackend()) {
    const all = await quotaDisplayAll();
    return (
      all.find((entry) => entry.account === account) ?? {
        // What serde sends for an account with nothing measured: nulls.
        account,
        five_hour: null,
        five_hour_omitted_reason: null,
        weekly: null,
        weekly_omitted_reason: null,
        renewal: { state: "none", label: "Renewal: unknown — add date", entered_by_user: false },
        forecast: { state: "learning", tte_min: null, range_min: null, range_max: null, badge: "estimated" },
        unavailable_reason: null,
        credits: null,
        model_weeks: [],
      }
    );
  }
  return call("quota_display", { account });
}

/** AJ-E610: every account's two clocks (rail/row source; one query). */
export async function quotaDisplayAll(): Promise<QuotaDisplayData[]> {
  if (!hasLiveBackend()) {
    return (window as unknown as { __AIJ_QUOTA_DISPLAY__?: QuotaDisplayData[] })
      .__AIJ_QUOTA_DISPLAY__ ?? [];
  }
  return call("quota_display_all");
}

declare global {
  interface Window {
    /** The preview's limit hits linked to no Account (none by default). */
    __AIJ_UNLINKED_HITS__?: UnlinkedHitInfo[];
  }
}

/** 0.5.5 J26 (D-171): a page of the limit hits linked to no Account
 * (History and Usage's "Not linked to an account"), newest first. The
 * preview reads `__AIJ_UNLINKED_HITS__`, none by default. */
export async function limitHitsUnlinked(page: PageRequest): Promise<Page<UnlinkedHitInfo>> {
  if (!hasLiveBackend()) {
    const items = window.__AIJ_UNLINKED_HITS__ ?? [];
    const from = page.cursor ? Number(page.cursor) : 0;
    const size = page.limit ?? 20;
    const shown = items.slice(from, from + size);
    return { items: shown, next_cursor: from + size < items.length ? String(from + size) : null, total: items.length };
  }
  return call("quota_unlinked_hits", { page });
}
