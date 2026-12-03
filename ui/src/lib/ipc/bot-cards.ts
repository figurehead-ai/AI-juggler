/**
 * ADR-0042 §6.2 and §7.4 — the report-preferences card's calls: Save
 * (`reports_prefs_save`, the only write: every field checked again by
 * code) and Make it a rule (`bot_report_rule`: the card filled from one
 * of What Bot noticed's items).
 *
 * Without a backend (the preview and tests) `window.__AIJ_BOT_CARDS__`
 * holds the rules by key and notes the calls.
 */
import { call } from "./transport";
import { hasLiveBackend } from "../bridge";
import type { BotCard } from "../../types/generated/BotCard";
import type { ReportPrefChange } from "../../types/generated/ReportPrefChange";
import type { ReportPrefInfo } from "../../types/generated/ReportPrefInfo";

export type { BotCard, ReportPrefChange, ReportPrefInfo };

interface BotCardsSeam {
  rules?: Record<string, BotCard>;
  saved?: ReportPrefInfo[];
  calls?: [string, unknown][];
}

declare global {
  interface Window {
    __AIJ_BOT_CARDS__?: BotCardsSeam;
  }
}

function seam(): BotCardsSeam {
  window.__AIJ_BOT_CARDS__ ??= {};
  return window.__AIJ_BOT_CARDS__;
}

/** Saves report preferences (the user's Save on the card). */
export async function reportPrefsSave(changes: ReportPrefChange[]): Promise<ReportPrefInfo[]> {
  if (!hasLiveBackend()) {
    (seam().calls ??= []).push(["reports_prefs_save", changes]);
    return seam().saved ?? [];
  }
  return call("reports_prefs_save", { changes });
}

/** Make it a rule: the card filled from What Bot noticed's item `key`
 * (none when it says nothing a report preference can hold). */
export async function botReportRule(key: string): Promise<BotCard | null> {
  if (!hasLiveBackend()) return seam().rules?.[key] ?? null;
  return call("bot_report_rule", { key });
}
