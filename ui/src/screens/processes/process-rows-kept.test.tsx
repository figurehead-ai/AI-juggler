/**
 * 0.5.5 J20 vitest (W14) — Processes keeps at most 10 pages (2,000 rows)
 * around the view: read far down, the top pages are let go and read again
 * by their cursor; a change reads again only the kept pages, never every
 * page read from the start.
 */
import { act, renderHook, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as ipc from "../../lib/ipc/processes";
import { forgetProcessRows, useProcessRows } from "./useProcessRows";
import { mac, previewCounts, previewRows, previewStatus } from "../../preview/processes";

afterEach(() => {
  vi.restoreAllMocks();
  forgetProcessRows();
});

const BASE = previewRows(mac(), ipc.processQuery({ view: "running" }))[0]!;
const ALL = Array.from({ length: 3_000 }, (_, index) => ({ ...BASE, key: `p${index}` }));

describe("J20 Processes, kept around the view", () => {
  it("keeps at most 2,000 rows read down to 3,000, reads a page let go again by its cursor, and a change reads only the kept pages", async () => {
    vi.spyOn(ipc, "processesStatus").mockResolvedValue(previewStatus());
    const page = vi.spyOn(ipc, "processesPage").mockImplementation(async (_query, request) => {
      const start = request.cursor === null ? 0 : Number(request.cursor);
      const items = ALL.slice(start, start + (request.limit ?? 200));
      const end = start + items.length;
      return { items, next_cursor: end < ALL.length ? String(end) : null, total: ALL.length };
    });
    let changed: () => void = () => {};
    vi.spyOn(ipc, "onProcessesChanged").mockImplementation((on) => {
      changed = () => on(previewCounts());
      return () => {};
    });
    const { result } = renderHook(() => useProcessRows(ipc.processQuery({ view: "running" })));
    await waitFor(() => expect(result.current.rows).toHaveLength(200));
    for (let read = 1; read < 15; read += 1) {
      act(() => result.current.loadMore());
      await waitFor(() => expect(page).toHaveBeenCalledTimes(read + 1));
      await waitFor(() => expect(result.current.rows.length + result.current.skipped).toBe(Math.min(3_000, (read + 1) * 200)));
      expect(result.current.rows.length).toBeLessThanOrEqual(2_000);
    }
    expect(result.current.skipped).toBe(1_000);
    expect(result.current.rows[0]!.key).toBe("p1000");
    // A change: only the kept pages, from the first kept one's cursor.
    const before = page.mock.calls.length;
    act(() => changed());
    await waitFor(() => expect(page.mock.calls.length).toBe(before + 10));
    expect(page.mock.calls[before]![1].cursor).toBe("1000");
    // Back up: the page let go just above, by its cursor.
    act(() => result.current.loadBefore());
    await waitFor(() => expect(result.current.rows[0]!.key).toBe("p800"));
    expect(result.current.rows.length).toBeLessThanOrEqual(2_000);
  });
});
