/**
 * AJ-E1538 — searching the words of every session, on unless the user
 * turned it off (0.5.7, D-176). The index is built in the background from the tools' own files
 * and deleted when it's turned off. The preview keeps its state in
 * `__AIJ_OUTSIDE_SEARCH__` and records turns of the switch in
 * `__AIJ_OUTSIDE_SEARCH_CALLS__`.
 */
import { hasLiveBackend } from "../bridge";
import { call } from "./transport";
import type { OutsideSearchInfo } from "../../types/generated/OutsideSearchInfo";
import type { OutsideSearchEstimateInfo } from "../../types/generated/OutsideSearchEstimateInfo";

export type { OutsideSearchInfo, OutsideSearchEstimateInfo };

type Preview = {
  __AIJ_OUTSIDE_SEARCH__?: OutsideSearchInfo;
  __AIJ_OUTSIDE_SEARCH_ESTIMATE__?: OutsideSearchEstimateInfo;
  __AIJ_OUTSIDE_SEARCH_CALLS__?: boolean[];
};
const preview = () => window as unknown as Preview;
/** The preview's default, as the app's: on. */
const ON: OutsideSearchInfo = { enabled: true, size_bytes: 0, sessions: 0, indexed: 0 };

/** Whether it's on, and how far the index has got. */
export async function outsideSearchStatus(): Promise<OutsideSearchInfo> {
  if (!hasLiveBackend()) return preview().__AIJ_OUTSIDE_SEARCH__ ?? ON;
  return call("outside_search_status");
}

/** The index's likely size before it's turned on. */
export async function outsideSearchEstimate(): Promise<OutsideSearchEstimateInfo> {
  if (!hasLiveBackend()) return preview().__AIJ_OUTSIDE_SEARCH_ESTIMATE__ ?? { size_bytes: 0, sessions: 0 };
  return call("outside_search_estimate");
}

/** Turns it on (building starts) or off (the index is deleted). */
export async function outsideSearchSet(on: boolean): Promise<OutsideSearchInfo> {
  if (!hasLiveBackend()) {
    (preview().__AIJ_OUTSIDE_SEARCH_CALLS__ ??= []).push(on);
    const now = preview().__AIJ_OUTSIDE_SEARCH__ ?? ON;
    const next: OutsideSearchInfo = on
      ? { ...now, enabled: true, size_bytes: now.size_bytes ?? 0 }
      : { ...now, enabled: false, size_bytes: null, indexed: 0 };
    preview().__AIJ_OUTSIDE_SEARCH__ = next;
    return next;
  }
  return call("outside_search_set", { on });
}

