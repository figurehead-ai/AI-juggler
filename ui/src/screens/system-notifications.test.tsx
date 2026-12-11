/**
 * AJ-E1510 vitest — Settings › Notifications' system notifications: five
 * kinds, every one off until chosen, each saved on its own and said in
 * words; the quiet hours and Accounts say they apply to notifications
 * too; and a clicked notification reaches the app (the preview's
 * stand-in event) as its session or This Mac.
 */
import { act, cleanup, fireEvent, render, renderHook, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { SettingsScreen } from "./Settings";
import { useOutsideRequests } from "../lib/outside";
import { NOTIFICATION_CLICK_EVENT } from "../lib/ipc/notifications";

const w = () => window as unknown as Record<string, unknown>;

afterEach(cleanup);
beforeEach(() => {
  for (const key of ["__AIJ_NOTIFY__", "__AIJ_NOTIFICATION_PREFS__", "__AIJ_APP_SETTINGS__"]) delete w()[key];
});

const LABELS = [
  "A session waits for you",
  "A session looks stuck",
  "A session hits its usage limit",
  "A session finishes its work",
  "A session leaves something running",
  "This Mac is running short",
];

describe("AJ-E1510 — Settings › Notifications", () => {
  it("offers six kinds, all off until chosen", async () => {
    const { findByTestId } = render(<SettingsScreen focusSection="notifications" />);
    const group = await findByTestId("system-notifications");
    for (const label of LABELS) {
      expect(within(group).getByLabelText(label).getAttribute("aria-checked")).toBe("false");
    }
    expect(group.textContent).toContain("None come while AI Juggler is the window in front");
  });

  it("saves each kind on its own and says what changed", async () => {
    const { findByTestId, getByTestId } = render(<SettingsScreen focusSection="notifications" />);
    const group = await findByTestId("system-notifications");
    await act(async () => {
      fireEvent.click(within(group).getByLabelText("A session finishes its work"));
    });
    expect(w().__AIJ_NOTIFY__).toEqual({ waiting: false, stuck: false, limit: false, finished: true, this_mac: false, left_behind: false, quota: false, crash: false, reset: false, watch: true, digest: false });
    await waitFor(() =>
      expect(getByTestId("settings-notifications").textContent).toContain("You'll get a notification when a session finishes its work."),
    );
    await act(async () => {
      fireEvent.click(within(group).getByLabelText("A session finishes its work"));
    });
    expect(w().__AIJ_NOTIFY__).toMatchObject({ finished: false });
    await waitFor(() => expect(getByTestId("settings-notifications").textContent).toContain("No notification when a session finishes its work."));
  });

  it("AJ-E2501 R7: offers the model's three kinds too, off until chosen, each saved on its own", async () => {
    const { findByTestId, getByTestId } = render(<SettingsScreen focusSection="notifications" />);
    const group = await findByTestId("system-notifications");
    const kinds: [string, string, string][] = [
      ["An account is running low", "quota", "an account is running low"],
      ["A session crashes or stops with an error", "crash", "a session crashes or stops with an error"],
      ["An account has room again", "reset", "an account has room again"],
    ];
    for (const [label] of kinds) expect(within(group).getByLabelText(label).getAttribute("aria-checked")).toBe("false");
    for (const [label, id, when] of kinds) {
      await act(async () => {
        fireEvent.click(within(group).getByLabelText(label));
      });
      expect(w().__AIJ_NOTIFY__).toMatchObject({ [id]: true });
      await waitFor(() => expect(getByTestId("settings-notifications").textContent).toContain(`You'll get a notification when ${when}.`));
    }
    expect(w().__AIJ_NOTIFY__).toEqual({ waiting: false, stuck: false, limit: false, finished: false, this_mac: false, left_behind: false, quota: true, crash: true, reset: true, watch: true, digest: false });
  });

  it("AJ-E3817, AJ-E3712: Watches and reminders is on by default, the digest off, each saved on its own", async () => {
    const { findByTestId, getByTestId } = render(<SettingsScreen focusSection="notifications" />);
    const group = await findByTestId("system-notifications");
    expect(within(group).getByLabelText("Watches and reminders").getAttribute("aria-checked")).toBe("true");
    expect(within(group).getByLabelText("A Bot report is ready").getAttribute("aria-checked")).toBe("false");
    await act(async () => {
      fireEvent.click(within(group).getByLabelText("Watches and reminders"));
    });
    expect(w().__AIJ_NOTIFY__).toMatchObject({ watch: false, digest: false });
    await waitFor(() => expect(getByTestId("settings-notifications").textContent).toContain("No notification when something you asked to be told about happens or a reminder comes due."));
    await act(async () => {
      fireEvent.click(within(group).getByLabelText("A Bot report is ready"));
    });
    expect(w().__AIJ_NOTIFY__).toMatchObject({ watch: false, digest: true });
    expect(group.textContent).toContain("several within a minute arrive as one");
  });

  it("AJ-E3712 R7: the agent digest has its own switch, on until turned off", async () => {
    const { findByTestId, getByTestId } = render(<SettingsScreen focusSection="notifications" />);
    const group = await findByTestId("agent-digest");
    const toggle = within(group).getByLabelText("Write Bot reports");
    expect(toggle.getAttribute("aria-checked")).toBe("true");
    await act(async () => {
      fireEvent.click(toggle);
    });
    expect(w().__AIJ_APP_SETTINGS__).toMatchObject({ "digest.on": "false" });
    await waitFor(() => expect(getByTestId("settings-notifications").textContent).toContain("No Bot reports"));
  });

  it("says what quiet hours hold and what an App left out stops", async () => {
    const { findByTestId } = render(<SettingsScreen focusSection="notifications" />);
    // 0.5.8 (#22): held, and sent only if still true; (#24) an App off stops notifications, not Bot reports.
    expect((await findByTestId("quiet-hours")).textContent).toContain("arrive together when quiet hours end, if they still apply");
    const apps = await findByTestId("digest-accounts");
    expect(apps.textContent).toContain("An app that's off sends no notifications");
    expect(apps.textContent).not.toMatch(/digest/i);
  });

  it("the stuck hint says the real Stuck after minutes from Settings › Sessions", async () => {
    w().__AIJ_SESSION_PREFS__ = { stuck_after_minutes: 12 };
    const { findByTestId } = render(<SettingsScreen focusSection="notifications" />);
    const group = await findByTestId("system-notifications");
    await waitFor(() => expect(group.textContent).toContain("for 12 minutes (Stuck after, in Settings › Sessions)"));
    delete w().__AIJ_SESSION_PREFS__;
  });

  it("every kind's hint says what you're notified about, with no inside words", async () => {
    const { findByTestId } = render(<SettingsScreen focusSection="notifications" />);
    const group = await findByTestId("system-notifications");
    expect(group.textContent).toContain("for 5 minutes (Stuck after, in Settings › Sessions)");
    expect(group.textContent).toContain("under 20 GB free");
    expect(group.textContent).toContain("within about 45 minutes");
    expect(group.textContent).not.toMatch(/getting tight|out of room|told in it|was met/);
  });
});

describe("AJ-E1510 — a clicked notification", () => {
  it("opens its session, or This Mac", () => {
    const open = vi.fn();
    const { unmount } = renderHook(() => useOutsideRequests({ hotkey: () => {}, goTo: () => {}, open }));
    const click = (detail: unknown) => window.dispatchEvent(new CustomEvent(NOTIFICATION_CLICK_EVENT, { detail }));
    click({ session_id: "sess-live-1", page: null });
    click({ session_id: null, page: "this_mac" });
    expect(open.mock.calls).toEqual([[{ session_id: "sess-live-1", page: null }], [{ session_id: null, page: "this_mac" }]]);
    unmount();
    click({ session_id: "sess-live-1", page: null });
    expect(open).toHaveBeenCalledTimes(2);
  });
});
