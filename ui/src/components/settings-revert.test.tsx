import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { saveOptimistic } from "../lib/optimistic";

/**
 * §4.15, §8 (the 2026-10-27 audit): a setting whose save fails goes back
 * to what it was and says why — it never keeps showing a value that was
 * never saved.
 */

const failing = vi.hoisted(() => ({ prefs: false, kinds: false }));

vi.mock("../lib/ipc/settings", async (original) => {
  const real = await original<typeof import("../lib/ipc/settings")>();
  return {
    ...real,
    notificationPrefsGet: async () => ({ quiet_start: 22, quiet_end: 7, digest_excluded: [], wait_after_min: 5, quota_first_pct: 80, quota_last_pct: 95 }),
    notificationPrefsSet: async (next: unknown) => {
      if (failing.prefs) throw { code: "io", retryable: true, user_message: "AI Juggler couldn't read or save its data. Try again." };
      return next;
    },
  };
});

vi.mock("../lib/ipc/notifications", async (original) => {
  const real = await original<typeof import("../lib/ipc/notifications")>();
  return {
    ...real,
    notificationsGet: async () => ({ waiting: false, stuck: false, limit: false, finished: false, this_mac: false }),
    notificationsSet: async (next: unknown) => {
      if (failing.kinds) throw { code: "io", retryable: true, user_message: "AI Juggler couldn't read or save its data. Try again." };
      return next;
    },
  };
});

afterEach(() => {
  cleanup();
  failing.prefs = false;
  failing.kinds = false;
});

describe("a failed settings save", () => {
  it("puts the quiet hours back and says why", async () => {
    failing.prefs = true;
    const { NotificationSettingsCard } = await import("./NotificationSettings");
    const view = render(<NotificationSettingsCard accounts={[]} />);
    const start = await view.findByTestId("quiet-start");
    expect(start.getAttribute("data-value")).toBe("22");
    fireEvent.click(start);
    fireEvent.click(screen.getByTestId("quiet-start-20"));
    await waitFor(() => expect(view.getByRole("alert").textContent).toContain("The setting is back to what it was"));
    expect(view.getByTestId("quiet-start").getAttribute("data-value")).toBe("22");
  });

  it("puts a notification switch back and says why", async () => {
    failing.kinds = true;
    const { NotificationSettingsCard } = await import("./NotificationSettings");
    const view = render(<NotificationSettingsCard accounts={[]} />);
    const waiting = await view.findByLabelText(/A session waits for you/);
    expect(waiting.getAttribute("aria-checked")).toBe("false");
    fireEvent.click(waiting);
    await waitFor(() => expect(view.getByText(/The setting is back to what it was/)).toBeTruthy());
    expect(view.getByLabelText(/A session waits for you/).getAttribute("aria-checked")).toBe("false");
  });

  it("AJ-E2904 R4: puts a wait's threshold back and says why", async () => {
    failing.prefs = true;
    const { NotificationSettingsCard } = await import("./NotificationSettings");
    const view = render(<NotificationSettingsCard accounts={[]} />);
    const wait = await view.findByTestId("wait-after");
    expect(wait.getAttribute("data-value")).toBe("5");
    fireEvent.click(wait);
    fireEvent.click(screen.getByTestId("wait-after-0"));
    await waitFor(() => expect(view.getByRole("alert").textContent).toContain("The setting is back to what it was"));
    expect(view.getByRole("alert").textContent).toContain("AI Juggler couldn't read or save its data. Try again.");
    expect(view.getByTestId("wait-after").getAttribute("data-value")).toBe("5");
  });

  it("AJ-E2904 R4: puts a warning level back and says why", async () => {
    failing.prefs = true;
    const { NotificationSettingsCard } = await import("./NotificationSettings");
    const view = render(<NotificationSettingsCard accounts={[]} />);
    for (const [picker, from, to] of [["quota-first", "80", "70"], ["quota-last", "95", "99"]] as const) {
      const control = await view.findByTestId(picker);
      expect(control.getAttribute("data-value")).toBe(from);
      fireEvent.click(control);
      fireEvent.click(screen.getByTestId(`${picker}-${to}`));
      await waitFor(() => expect(view.getByRole("alert").textContent).toContain("The setting is back to what it was"));
      expect(view.getByTestId(picker).getAttribute("data-value")).toBe(from);
    }
  });

  it("the helper shows the new value at once, and the old one after a failure", async () => {
    const shown: number[] = [];
    let said = "";
    await saveOptimistic({ previous: 1, next: 2, show: (v) => shown.push(v), save: async () => Promise.reject(new Error("disk full")), onFailed: (w) => (said = w) });
    expect(shown).toEqual([2, 1]);
    expect(said).toBe("Couldn't save that: disk full. The setting is back to what it was.");
  });
});
