/**
 * AJ-E3206 R3: Settings › Accounts › "Tools on this computer": each tool's
 * row opens that Tool's page (AJ-E3104), with the action's own words.
 */
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { APP_LAUNCH_KEY, AccountsPane } from "./AccountsPane";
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

  it("opening a closed Claude app profile is on by default, says what on does, and turns off", async () => {
    render(<AccountsPane />);
    const row = await screen.findByTestId("usage-app-launch");
    expect(row.textContent).toContain("opened hidden for up to 30 seconds, at most every 30 minutes");
    expect(row.textContent).toContain("when AI Juggler can't read its usage any other way");
    expect(row.textContent).toContain("Never while you have it open, on low battery or with the lid closed");
    const box = row.querySelector<HTMLInputElement>("input[type=checkbox], [role=switch]")!;
    await vi.waitFor(() => expect(box.getAttribute("aria-checked") ?? String(box.checked)).toBe("true"));
    fireEvent.click(box);
    await vi.waitFor(async () => expect(await appSettingGet(APP_LAUNCH_KEY)).toBe("off"));
  });
});
