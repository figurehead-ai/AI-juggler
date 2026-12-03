/**
 * AJ-E3619 (D-126, the d126 `notif` mock) vitest — Settings ›
 * Notifications on the kit: "Tell me outside AI Juggler" with its count
 * and its switches in groups, the preview of the row in hand, quiet
 * hours as a switch with its two hours (the system's clock, 0.5.2 G52),
 * and no "macOS" or "parked".
 */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { NotificationSettingsCard } from "./NotificationSettings";
import { hourWords } from "../lib/time-words";
import { quietHours } from "./watches/watches-view";

const prefs = () => Reflect.get(window, "__AIJ_NOTIFICATION_PREFS__");

afterEach(cleanup);
beforeEach(() => {
  for (const key of ["__AIJ_NOTIFY__", "__AIJ_NOTIFICATION_PREFS__", "__AIJ_APP_SETTINGS__"]) Reflect.deleteProperty(window, key);
});

const twelveHour = new Intl.DateTimeFormat([], { hour: "numeric" }).resolvedOptions().hourCycle?.startsWith("h1");

describe("AJ-E3619 Settings › Notifications", () => {
  it("one section of switches in four named groups, with how many are on, all on the kit", async () => {
    render(<NotificationSettingsCard accounts={[]} />);
    const section = await screen.findByTestId("system-notifications");
    expect(section.getAttribute("data-kit")).toBe("section");
    expect(within(section).getByRole("heading", { name: "Tell me outside AI Juggler" })).toBeTruthy();
    expect(screen.getByTestId("notify-count").textContent).toBe("1 of 11 on");
    const groups = within(screen.getByTestId("notify-kinds")).getAllByRole("group").map((group) => group.getAttribute("aria-label"));
    expect(groups).toEqual(["Sessions", "Accounts", "This Mac", "Watches and Bot reports"]);
    expect(within(screen.getByTestId("notify-kinds")).getAllByRole("switch")).toHaveLength(11);
    expect(section.querySelectorAll("[data-kit='toggle-row']")).toHaveLength(11);
    expect(screen.getByTestId("settings-notifications").textContent).not.toMatch(/macOS|parked/);
  });

  it("the preview shows the row in hand, in the backend's words, and its count follows", async () => {
    render(<NotificationSettingsCard accounts={[]} />);
    const card = await screen.findByTestId("notify-preview-card");
    expect(card.getAttribute("aria-label")).toBe("Looks like this");
    // Before a row is touched: the first kind on (Watches and reminders).
    expect(card.textContent).toContain("Finished · your watch");
    await act(async () => {
      fireEvent.click(screen.getByTestId("pref-notify-quota"));
    });
    expect(card.textContent).toContain("Work is almost out of room");
    expect(card.textContent).toContain("7% of its 5-hour window left");
    expect(screen.getByTestId("notify-count").textContent).toBe("2 of 11 on");
    act(() => screen.getByTestId("pref-notify-stuck").focus());
    expect(card.textContent).toContain("No output for a while · in web · Work");
  });

  it("the warning pickers say the level once", async () => {
    render(<NotificationSettingsCard accounts={[]} />);
    expect((await screen.findByTestId("quota-first")).textContent).toMatch(/^\d+ %$/);
  });

  it("quiet hours: a switch, its hours in the system's clock, never the other's hour, and off writes the same hour twice", async () => {
    const form = quietHours({ quiet_start: 22, quiet_end: 7 });
    expect(hourWords(22)).toBe(form?.from);
    expect(hourWords(7)).toBe(form?.to);
    if (twelveHour) expect(hourWords(0)).toMatch(/^12:00\s?AM$/u);
    render(<NotificationSettingsCard accounts={[]} />);
    const from = await screen.findByTestId("quiet-start");
    expect(from.textContent).toContain(hourWords(22));
    expect(screen.getByTestId("quiet-end").textContent).toContain(hourWords(7));
    if (twelveHour) expect(from.textContent).not.toContain("22:00");
    fireEvent.click(screen.getByTestId("quiet-end"));
    expect(screen.queryByTestId("quiet-end-22")).toBeNull();
    fireEvent.keyDown(document.activeElement!, { key: "Escape" });
    await act(async () => {
      fireEvent.click(screen.getByTestId("quiet-on"));
    });
    expect(prefs()).toMatchObject({ quiet_start: 22, quiet_end: 22 });
    await waitFor(() => expect(screen.getByTestId("quiet-hours").textContent).toContain("No quiet hours"));
    expect(screen.queryByTestId("quiet-start")).toBeNull();
    await act(async () => {
      fireEvent.click(screen.getByTestId("quiet-on"));
    });
    expect(prefs()).toMatchObject({ quiet_start: 22, quiet_end: 7 });
  });
});
