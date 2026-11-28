/**
 * AJ-E805 R3 (idle CPU, 0.5.3): what other Macs report is read only while
 * one is paired. With none paired (most Macs) the notification region and
 * the remote Macs' board read it every 2 and 5 s for an empty list: 42
 * reads a minute in the window, 10 with it in the background (the probe
 * of the 0.5.3 build).
 */
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { NotificationRegion } from "../components/NotificationRegion";
import { forgetSharedReads } from "./shared-read";

const calls = vi.hoisted(() => ({ remote: 0, peers: [] as unknown[] }));
vi.mock("./ipc/fleet-remote", async (original) => {
  const real = await original<typeof import("./ipc/fleet-remote")>();
  return {
    ...real,
    fleetRemote: () => {
      calls.remote += 1;
      return Promise.resolve([]);
    },
  };
});
vi.mock("./ipc/fleet", async (original) => {
  const real = await original<typeof import("./ipc/fleet")>();
  return { ...real, fleetPeers: () => Promise.resolve(calls.peers) };
});

beforeEach(() => {
  vi.useFakeTimers();
  forgetSharedReads();
  calls.remote = 0;
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe("AJ-E805 R3 — the paired Macs' reports are read only while one is paired", () => {
  it("with no other Mac paired, nothing is read however long the window shows", async () => {
    calls.peers = [];
    render(<NotificationRegion />);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(60_000);
    });
    expect(calls.remote).toBe(0);
  });

  it("with one paired, its reports are read on their cadence", async () => {
    calls.peers = [{ machine_id: "m-2" }];
    render(<NotificationRegion />);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(10_000);
    });
    expect(calls.remote).toBeGreaterThan(1);
  });
});
