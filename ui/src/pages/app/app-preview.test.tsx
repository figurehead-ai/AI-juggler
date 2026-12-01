/**
 * H48: live preview's switch is on a desktop App's Settings (the preview
 * mirrors desktop windows only), never on a CLI App's; it sets the
 * config folder's `preview_opt_in`, and names the other desktop Apps
 * that share that folder, since the one switch covers them too.
 */
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { AppPage } from "./AppPage";
import { AppPreviewSection, sharingApps } from "./AppPreview";
import { ActionHostProvider } from "../../components/ItemMenu";
import { ConversationsProvider } from "../../lib/conversations";
import { knownPlacesPreview, placesConversations } from "../../preview/places";
import type { AppModel } from "../../lib/apps";
import type { AccountInfo } from "../../types/generated/AccountInfo";
import * as desktop from "../../lib/ipc/desktop";

const NOW = Date.now();
const WORK = "app:claude-app:/Users/you/Profiles/Work";
const folder = (id: string, label: string, preview = false): AccountInfo => ({ id, label, provider: "claude-code", plan: null, login_state: "logged_in", renewal_date: null, cleanup_opt_in: false, preview_opt_in: preview, in_place: false });
const folders = [folder("claude-work", "Work Max"), folder("claude-personal", "Personal")];

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  Reflect.deleteProperty(window, "__AIJ_FIXTURE__");
  Reflect.deleteProperty(window, "__AIJ_PLACES__");
  localStorage.clear();
});

async function page(id: string, onChanged?: () => void) {
  Reflect.set(window, "__AIJ_FIXTURE__", { conversations: placesConversations(NOW) });
  Reflect.set(window, "__AIJ_PLACES__", knownPlacesPreview(NOW));
  render(
    <ConversationsProvider>
      <ActionHostProvider host={{}}>
        <AppPage id={id} sessions={[]} projects={[]} accounts={folders} now={NOW} onOpenSession={() => {}} onOpenProject={() => {}} onChanged={onChanged} />
      </ActionHostProvider>
    </ConversationsProvider>,
  );
  fireEvent.click((await screen.findAllByRole("tab")).find((tab) => tab.textContent === "Settings")!);
}

const app = (id: string, kind: "cli" | "desktop", name: string, on: AccountInfo | null): AppModel => ({ id, kind, name, folder: on, tool: "claude-code", appId: null, app: "Claude app", profile: null, defaultName: name, named: false, railKey: id, accountId: null, place: null, slot: 0 });

describe("H48 live preview's switch", () => {
  it("a desktop App's Settings has it; turning it on sets its folder's opt-in and reads the lists again", async () => {
    const set = vi.spyOn(desktop, "accountSetPreviewOptIn");
    const changed = vi.fn();
    await page(WORK, changed);
    const row = await screen.findByTestId("app-preview-toggle");
    expect(row.textContent).toContain("Live preview of its sessions");
    const toggle = screen.getByTestId("app-preview-toggle-switch");
    expect(toggle.getAttribute("aria-checked")).toBe("false");
    fireEvent.click(toggle);
    await waitFor(() => expect(set).toHaveBeenCalledWith("claude-work", true));
    await waitFor(() => expect(changed).toHaveBeenCalled());
    expect(toggle.getAttribute("aria-checked")).toBe("true");
    // One App on its folder: nothing more to say.
    expect(row.textContent).not.toContain("covers");
  });

  it("a CLI App's Settings has none (D-127: its sessions have no window to mirror)", async () => {
    await page("cli:claude-work");
    expect(await screen.findByTestId("account-cleanup-toggle")).toBeTruthy();
    expect(screen.queryByTestId("app-preview-toggle")).toBeNull();
    expect(screen.queryByText(/Live preview/)).toBeNull();
  });

  it("a desktop App whose sessions named no folder yet shows none (nothing to preview)", () => {
    render(<AppPreviewSection app={app("app:x", "desktop", "Claude app · Lab", null)} />);
    expect(screen.queryByTestId("app-preview-toggle")).toBeNull();
  });

  it("when desktop Apps share its folder, the row says the one switch covers them too", () => {
    const work = folder("claude-work", "Work Max", true);
    const mine = app("app:a", "desktop", "Claude app · Default", work);
    const apps = [mine, app("app:b", "desktop", "Claude app · Test", work), app("cli:claude-work", "cli", "Claude Code CLI · Work Max", work), app("app:c", "desktop", "Claude app · Side", folder("side", "Side"))];
    // CLI Apps and other folders' Apps aren't covered.
    expect(sharingApps(mine, apps)).toEqual(["Claude app · Test"]);
    render(<AppPreviewSection app={mine} apps={apps} />);
    expect(screen.getByTestId("app-preview-toggle-switch").getAttribute("aria-checked")).toBe("true");
    expect(screen.getByTestId("app-preview-toggle").textContent).toContain("The switch is its config folder's, so it covers Claude app · Test too.");
  });

  it("a failed save turns the switch back and says so", async () => {
    vi.spyOn(desktop, "accountSetPreviewOptIn").mockRejectedValue(new Error("gone"));
    render(<AppPreviewSection app={app("app:a", "desktop", "Claude app · Default", folder("claude-work", "Work Max"))} />);
    const toggle = screen.getByTestId("app-preview-toggle-switch");
    fireEvent.click(toggle);
    await waitFor(() => expect(screen.getByTestId("app-preview-toggle").textContent).toContain("Couldn't save that. Try again."));
    expect(toggle.getAttribute("aria-checked")).toBe("false");
  });
});
