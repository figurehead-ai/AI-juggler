/**
 * AJ-E3206 R3: Settings › Accounts › "Tools on this computer": each tool's
 * row opens that Tool's page (AJ-E3104), with the action's own words.
 */
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { AccountsPane } from "./AccountsPane";
import { APP_LAUNCH_KEY, BLOCK_WORDS } from "./UsageReadingsSwitch";
import { appSettingGet, appSettingSet } from "../../lib/ipc/settings";
import { ActionHostProvider } from "../../components/ItemMenu";

type Host = Parameters<typeof ActionHostProvider>[0]["host"];

afterEach(cleanup);

describe("Settings › Accounts › Tools on this computer", () => {
  it("each tool's row opens that Tool's page", async () => {
    const openTool = vi.fn();
    const host: Partial<Host> = { openTool };
    render(
      <ActionHostProvider host={host as Host}>
        <AccountsPane />
      </ActionHostProvider>,
    );
    const rows = await screen.findAllByTestId("settings-tool");
    expect(rows.length).toBeGreaterThan(0);
    const open = await screen.findAllByTestId("settings-tool-open");
    expect(open).toHaveLength(rows.length);
    expect(open[0]!.textContent).toBe("Open its page");
    // WCAG 2.5.3: the name starts with the words on the button.
    expect(open[0]!.getAttribute("aria-label")).toMatch(/^Open its page: .+$/);
    fireEvent.click(open[0]!);
    expect(openTool).toHaveBeenCalledTimes(1);
    expect(openTool.mock.calls[0]![0]).toHaveProperty("id");
  });
});

describe("Settings › Accounts › Usage readings", () => {
  afterEach(() => appSettingSet(APP_LAUNCH_KEY, ""));

  it("opening a closed Claude app profile while you're away is on by default, says what on does, and turns off", async () => {
    render(<AccountsPane />);
    const row = await screen.findByTestId("usage-app-launch");
    expect(row.textContent).toContain("may be opened for up to 30 seconds while you're away (screen locked or idle 5 minutes)");
    expect(row.textContent).toContain("It's quit as soon as the usage arrives or you come back, normally within about 30 seconds, and an app you may have opened yourself is never closed.");
    const box = row.querySelector<HTMLInputElement>("input[type=checkbox], [role=switch]")!;
    await vi.waitFor(() => expect(box.getAttribute("aria-checked") ?? String(box.checked)).toBe("true"));
    fireEvent.click(box);
    await vi.waitFor(async () => expect(await appSettingGet(APP_LAUNCH_KEY)).toBe("off"));
  });

  it("with no Claude app profile it's disabled, says why and offers the step that clears it (D-127)", async () => {
    Reflect.set(window, "__AIJ_APP_LAUNCH_BLOCK__", "no_profile");
    try {
      render(<AccountsPane />);
      const why = await screen.findByTestId("usage-app-launch-why");
      expect(why.textContent).toContain(BLOCK_WORDS.no_profile.why);
      const row = screen.getByTestId("usage-app-launch");
      const box = row.querySelector<HTMLElement>("[role=switch], input[type=checkbox]")!;
      expect(box.hasAttribute("disabled") || box.getAttribute("aria-disabled") === "true").toBe(true);
      // The hint still says what on does.
      expect(row.textContent).toContain("When on, a closed Claude app profile may be opened");
      const opened = vi.fn();
      const listen = (event: Event) => opened(event instanceof CustomEvent ? Reflect.get(event.detail ?? {}, "section") : undefined);
      window.addEventListener("aij:open-settings", listen);
      fireEvent.click(screen.getByTestId("usage-app-launch-fix"));
      window.removeEventListener("aij:open-settings", listen);
      expect(screen.getByTestId("usage-app-launch-fix").textContent).toBe("Add apps");
      expect(opened).toHaveBeenCalledWith("found");
    } finally {
      Reflect.deleteProperty(window, "__AIJ_APP_LAUNCH_BLOCK__");
    }
  });

  it("with every profile kept alive it's disabled with the plain reason and no step", async () => {
    Reflect.set(window, "__AIJ_APP_LAUNCH_BLOCK__", "all_kept_alive");
    try {
      render(<AccountsPane />);
      const why = await screen.findByTestId("usage-app-launch-why");
      expect(why.textContent).toBe(BLOCK_WORDS.all_kept_alive.why);
      expect(screen.queryByTestId("usage-app-launch-fix")).toBeNull();
    } finally {
      Reflect.deleteProperty(window, "__AIJ_APP_LAUNCH_BLOCK__");
    }
  });

  it("when it can act there is no reason line and it isn't disabled", async () => {
    render(<AccountsPane />);
    const row = await screen.findByTestId("usage-app-launch");
    const box = row.querySelector<HTMLElement>("[role=switch], input[type=checkbox]")!;
    await vi.waitFor(() => expect(box.hasAttribute("disabled")).toBe(false));
    expect(screen.queryByTestId("usage-app-launch-why")).toBeNull();
  });
});
