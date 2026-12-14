/**
 * D-39 (SETTLED 2026-10-25, option A; on by default): asking the tool
 * itself for a profile's limits (Claude Code's own usage check, headless).
 * The preview and the tests read the seam `__AIJ_PROBE__` (per account);
 * without an entry it isn't offered, as when it is turned off everywhere.
 */
import { hasLiveBackend } from "../bridge";
import { call } from "./transport";
import type { ProbeStatusInfo } from "../../types/generated/ProbeStatusInfo";
import type { AppLaunchBlock } from "../../types/generated/AppLaunchBlock";

export type { ProbeStatusInfo };

type Seam = Record<string, ProbeStatusInfo>;

const seam = (): Seam => (window as unknown as { __AIJ_PROBE__?: Seam }).__AIJ_PROBE__ ?? {};
const OFF: ProbeStatusInfo = { offered: false, state: "off", last_run_ms: null, last_outcome: null };

function mock(accountId: string, change?: Partial<ProbeStatusInfo>): ProbeStatusInfo {
  const all = seam();
  const entry = { ...(all[accountId] ?? OFF), ...change };
  if (all[accountId]) all[accountId] = entry;
  return entry;
}

/** Where the profile's probe stands. */
export async function probeStatus(accountId: string): Promise<ProbeStatusInfo> {
  if (!hasLiveBackend()) return mock(accountId);
  return call("quota_probe_status", { accountId });
}

/** Turns it on for the profile (and asks once). */
export async function probeTurnOn(accountId: string): Promise<ProbeStatusInfo> {
  if (!hasLiveBackend()) return mock(accountId, { state: "on", last_run_ms: Date.now(), last_outcome: "refreshed" });
  return call("quota_probe_turn_on", { accountId });
}

/** Turns it off for the profile. */
export async function probeTurnOff(accountId: string): Promise<ProbeStatusInfo> {
  if (!hasLiveBackend()) return mock(accountId, { state: "off" });
  return call("quota_probe_turn_off", { accountId });
}

/** Asks now ("Measure now"). */
export async function probeRun(accountId: string): Promise<ProbeStatusInfo> {
  if (!hasLiveBackend()) return mock(accountId, { last_run_ms: Date.now(), last_outcome: "refreshed" });
  return call("quota_probe_run", { accountId });
}

/** AJ-E3876 (D-127 amended): why Usage readings' switch can't act on this
 * computer (`null`: it can). The preview and the tests read the seam
 * `__AIJ_APP_LAUNCH_BLOCK__` (none: it can). */
export async function appLaunchBlock(): Promise<AppLaunchBlock | null> {
  if (!hasLiveBackend()) {
    const seeded: AppLaunchBlock | null | undefined = Reflect.get(window, "__AIJ_APP_LAUNCH_BLOCK__");
    return seeded ?? null;
  }
  return call("quota_app_launch_block");
}
