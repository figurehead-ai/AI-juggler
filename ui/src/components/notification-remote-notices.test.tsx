/**
 * AJ-E2023 R2 — the signed file's notices in the app-wide band: drawn as
 * the shared D-126 Banner at their level (D-117: calm words, the body
 * quieter), dismissible only when the app says so, "Read more" opened by
 * the app from the notice's id, and nothing when there are none.
 */
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { RemoteNoticeInfo } from "../types/generated/RemoteNoticeInfo";

/** A fresh band: the notices' shared read is kept for the app's life. */
async function band() {
  vi.resetModules();
  const { NotificationRegion } = await import("./NotificationRegion");
  return render(<NotificationRegion />);
}

const notice = (id: string, over: Partial<RemoteNoticeInfo> = {}): RemoteNoticeInfo => ({
  id,
  level: "info",
  title: "Tool A 2.3 changed how sessions resume",
  body: "Switching back into Tool A may take a second try.",
  link: "https://figurehead.ai/docs/known-issues#tool-a-2-3",
  link_label: null,
  dismissable: true,
  ...over,
});

/** What the preview's browser hand-off recorded (`trustOpen`). */
const opened = (): unknown => {
  const asked: unknown = Reflect.get(window, "__AIJ_OPENED__");
  return Array.isArray(asked) ? asked : [];
};

afterEach(() => {
  cleanup();
  Reflect.deleteProperty(window, "__AIJ_REMOTE__");
  Reflect.deleteProperty(window, "__AIJ_OPENED__");
});

describe("AJ-E2023 R2 remote notices in the band", () => {
  it("shows a notice as a calm banner: its title, its body quieter, Read more, and a close", async () => {
    window.__AIJ_REMOTE__ = { notices: [notice("tool-a-2-3")] };
    await band();
    const banner = await screen.findByTestId("remote-notice-info");
    expect(banner.textContent).toContain("Tool A 2.3 changed how sessions resume");
    expect(banner.textContent).toContain("Switching back into Tool A may take a second try.");
    // D-117: calm, never shouting.
    expect(banner.textContent).not.toMatch(/!|[A-Z]{6,}/);
    expect(banner.getAttribute("data-tone")).toBe("neutral");
    fireEvent.click(screen.getByRole("button", { name: "Read more" }));
    // The app opens it from the notice's id: the page hands over no address.
    expect(opened()).toEqual([{ kind: "notice", id: "tool-a-2-3" }]);
    fireEvent.click(screen.getByRole("button", { name: "Hide the notice: Tool A 2.3 changed how sessions resume" }));
    await waitFor(() => expect(screen.queryByTestId("remote-notice-info")).toBeNull());
    expect(window.__AIJ_REMOTE__?.notices).toEqual([]);
  });

  it("uses the file's link words, and shows no link when there is none", async () => {
    window.__AIJ_REMOTE__ = { notices: [notice("a", { link_label: "What changed" }), notice("b", { link: null, level: "needs_you" })] };
    await band();
    // Needs you comes first; the note waits behind "1 more notice".
    const first = await screen.findByTestId("remote-notice-needs_you");
    expect(first.getAttribute("data-tone")).toBe("warning");
    expect(screen.queryByTestId("remote-notice-link")).toBeNull();
    fireEvent.click(screen.getByTestId("banners-more"));
    expect(await screen.findByRole("button", { name: "What changed" })).toBeTruthy();
  });

  it("a notice the app keeps (broken, not dismissable) has no close", async () => {
    window.__AIJ_REMOTE__ = { notices: [notice("stays", { level: "broken", dismissable: false })] };
    await band();
    const banner = await screen.findByTestId("remote-notice-broken");
    expect(banner.getAttribute("data-tone")).toBe("danger");
    expect(screen.queryByRole("button", { name: /Hide the notice/ })).toBeNull();
  });

  it("no notices, nothing in the band", async () => {
    window.__AIJ_REMOTE__ = { notices: [] };
    await band();
    await waitFor(() => expect(screen.getByTestId("notification-region").children.length).toBe(0));
  });
});
