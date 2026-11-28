/**
 * AJ-E805 R3 (idle CPU, 0.5.3): how many other Macs are paired, one read
 * for every part that asks (the shell's Fleet entry, the notification
 * region's Fleet alerts, the remote Macs' board), on one 30 s timer while
 * the window is shown. What the paired Macs report is read on its 2-5 s
 * cadence only while one is paired: with none (most Macs) that read ran
 * 42 times a minute for an empty list (the probe of the 0.5.3 build: 10 a
 * minute even with the window in the background).
 */
import { fleetPeers } from "./ipc/fleet";
import { sharedRead, useSharedRead } from "./shared-read";

/** How often the paired Macs are counted while shown. */
export const PAIRED_EVERY_MS = 30_000;

const PEERS = sharedRead(() => fleetPeers(), "the paired Macs");

/** The paired Macs' count (0 until the first answer). */
export function usePairedMacs(): number {
  return useSharedRead(PEERS, { pollMs: PAIRED_EVERY_MS })?.length ?? 0;
}

/** Counts them again now (after pairing or unpairing one). */
export function refreshPairedMacs(): void {
  void PEERS.refresh();
}
