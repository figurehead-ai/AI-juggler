/**
 * The update mark beside the version at the foot of the rail (0.5.4;
 * D-161): no update, no mark; an available update is a labelled L1 mark
 * whose popover says what, its channel and what's new, and installs only
 * on Install; only an explicit security severity raises it to L2; Restart
 * to update only once it is safe; hover and keyboard open and close it.
 */
import { act, cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { NotificationRegion } from "./NotificationRegion";
import { CLOSE_DELAY_MS, OPEN_DELAY_MS, UpdateMark } from "./UpdateMark";
import { updateSeams } from "../lib/ipc/updates";
import type { UpdateStatusInfo } from "../types/generated/UpdateStatusInfo";

const seams = updateSeams;
const calls = () => seams().__AIJ_UPDATE_CALLS__ ?? [];
const base: UpdateStatusInfo = {
  current_version: "0.1.0",
  channel: "beta",
  edition: "main",
  app_name: "AI Juggler",
  channels: ["stable", "beta"],
  configured: true,
  check_on_launch: true,
  state: "idle",
  available: null,
  progress: null,
  error: null,
  error_kind: null,
  error_detail: null,
  restart_wait: null,
  backup_path: null,
  checked_at_ms: null,
};
const available = { version: "0.2.0", notes: "## New\n- **History**: find any past session.", date_ms: 1_800_000_000_000, severity: "normal" };

afterEach(cleanup);
beforeEach(() => {
  delete seams().__AIJ_UPDATE_STATUS__;
  delete seams().__AIJ_UPDATE_CALLS__;
});

describe("the update mark beside the version (0.5.4; D-161)", () => {
  const mark = (root: HTMLElement) => root.querySelector<HTMLButtonElement>("[data-testid='update-mark']");
  const popover = () => document.querySelector("[data-testid='update-popover']");

  it("with no update there is no mark, and no banner across the page for one", async () => {
    seams().__AIJ_UPDATE_STATUS__ = { ...base, state: "up_to_date" };
    const { container } = render(<UpdateMark />);
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 30));
    });
    expect(mark(container)).toBeNull();
    seams().__AIJ_UPDATE_STATUS__ = { ...base, state: "available", available };
    const band = render(<NotificationRegion />);
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 30));
    });
    expect(band.container.textContent).not.toContain("is available");
  });

  it("an available update: a labelled L1 mark; its popover says what and where, and nothing installs until Install", async () => {
    seams().__AIJ_UPDATE_STATUS__ = { ...base, state: "available", available };
    const { container } = render(<UpdateMark />);
    await waitFor(() => expect(mark(container)).not.toBeNull());
    const button = mark(container)!;
    expect(button.getAttribute("aria-label")).toBe("AI Juggler 0.2.0 is available: review the update");
    expect(button.getAttribute("aria-haspopup")).toBe("dialog");
    expect(button.getAttribute("aria-expanded")).toBe("false");
    expect(button.dataset.level).toBe("1");
    fireEvent.click(button);
    expect(button.getAttribute("aria-expanded")).toBe("true");
    expect(popover()!.textContent).toContain("AI Juggler 0.2.0");
    expect(document.querySelector("[data-testid='update-popover-channel']")!.textContent).toBe("Beta");
    expect(document.querySelector("[data-testid='update-popover-whats-new']")!.textContent).toBe("History: find any past session.");
    expect(popover()!.textContent).toContain("Nothing is installed until you choose.");
    expect(document.querySelector("[data-testid='update-popover-security']")).toBeNull();
    expect(calls()).toEqual([]);
    // Review opens Settings on the update itself.
    const opened: unknown[] = [];
    const listen = (event: Event) => opened.push(event instanceof CustomEvent ? event.detail : null);
    window.addEventListener("aij:open-settings", listen);
    fireEvent.click(document.querySelector("[data-testid='update-popover-review']")!);
    window.removeEventListener("aij:open-settings", listen);
    expect(opened).toEqual([{ section: "updates" }]);
    expect(popover()).toBeNull();
    expect(calls()).toEqual([]);
    fireEvent.click(button);
    await act(async () => {
      fireEvent.click(document.querySelector("[data-testid='update-popover-install']")!);
    });
    expect(calls()).toEqual(["install"]);
  });

  it("only an explicit security severity raises the mark to L2; an unknown one reads as normal", async () => {
    seams().__AIJ_UPDATE_STATUS__ = { ...base, state: "available", available: { ...available, severity: "security" } };
    const security = render(<UpdateMark />);
    await waitFor(() => expect(mark(security.container)).not.toBeNull());
    expect(mark(security.container)!.dataset.level).toBe("2");
    expect(mark(security.container)!.getAttribute("aria-label")).toBe("AI Juggler 0.2.0 is a security fix: review the update");
    fireEvent.click(mark(security.container)!);
    expect(document.querySelector("[data-testid='update-popover-security']")!.textContent).toBe("Security fix: install soon.");
    expect(calls()).toEqual([]);
    security.unmount();
    seams().__AIJ_UPDATE_STATUS__ = { ...base, state: "available", available: { ...available, severity: "critical" } };
    const unknown = render(<UpdateMark />);
    await waitFor(() => expect(mark(unknown.container)).not.toBeNull());
    expect(mark(unknown.container)!.dataset.level).toBe("1");
  });

  it("Restart to update is offered only once it is safe, never by itself", async () => {
    seams().__AIJ_UPDATE_STATUS__ = {
      ...base,
      state: "installed",
      available,
      restart_wait: "Accounts are being brought in. Restart to update is offered once that's done.",
    };
    const held = render(<UpdateMark />);
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 30));
    });
    expect(mark(held.container)).toBeNull();
    held.unmount();
    seams().__AIJ_UPDATE_STATUS__ = { ...base, state: "installed", available };
    const safe = render(<UpdateMark />);
    await waitFor(() => expect(mark(safe.container)).not.toBeNull());
    expect(mark(safe.container)!.getAttribute("aria-label")).toBe("AI Juggler 0.2.0 is installed: restart to update");
    fireEvent.click(mark(safe.container)!);
    expect(popover()!.textContent).toContain("nothing restarts by itself");
    expect(calls()).toEqual([]);
    await act(async () => {
      fireEvent.click(document.querySelector("[data-testid='update-popover-restart']")!);
    });
    expect(calls()).toEqual(["restart"]);
  });

  it("hover opens it after a short wait and it closes a moment after the pointer leaves both; Esc closes it and keeps focus on the mark", async () => {
    seams().__AIJ_UPDATE_STATUS__ = { ...base, state: "available", available };
    const { container } = render(<UpdateMark />);
    await waitFor(() => expect(mark(container)).not.toBeNull());
    const button = mark(container)!;
    vi.useFakeTimers();
    try {
      fireEvent.pointerEnter(button);
      act(() => void vi.advanceTimersByTime(OPEN_DELAY_MS - 10));
      expect(popover()).toBeNull();
      act(() => void vi.advanceTimersByTime(20));
      expect(popover()).not.toBeNull();
      // From the mark onto the popover: it stays.
      fireEvent.pointerLeave(button);
      popover()!.dispatchEvent(new PointerEvent("pointerenter"));
      act(() => void vi.advanceTimersByTime(CLOSE_DELAY_MS + 50));
      expect(popover()).not.toBeNull();
      popover()!.dispatchEvent(new PointerEvent("pointerleave"));
      act(() => void vi.advanceTimersByTime(CLOSE_DELAY_MS - 10));
      expect(popover()).not.toBeNull();
      act(() => void vi.advanceTimersByTime(20));
      expect(popover()).toBeNull();
    } finally {
      vi.useRealTimers();
    }
    fireEvent.click(button);
    expect(popover()).not.toBeNull();
    fireEvent.keyDown(window, { key: "Escape" });
    expect(popover()).toBeNull();
    expect(document.activeElement).toBe(button);
  });
});
