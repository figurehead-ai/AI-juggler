import { cleanup, fireEvent, render, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as bridge from "../types/generated/AccountInfo";
import * as bridgeAccounts from "../lib/ipc/accounts";
import * as copy from "../lib/ipc/accountSettings";
import type { SetupCheckInfo } from "../lib/ipc/switchSetup";
import { FreshAccountStep } from "./FreshAccountStep";
import { pick } from "../test/pick";

/**
 * AJ-E1508: Add a fresh app starts with the user's usual settings from
 * an App of the same tool: one row, ticked, what comes with it as Copied
 * · Never copied (AJ-E3619), each item behind Choose which; copied once
 * the App is made.
 */

type Seams = { __AIJ_ACCOUNT_SETTINGS__?: Record<string, SetupCheckInfo> };

const WORK = { id: "acc-work", label: "Work", provider: "claude-code" } as unknown as bridge.AccountInfo;
const CODEX = { id: "acc-codex", label: "Codex", provider: "codex" } as unknown as bridge.AccountInfo;
const NEW = { id: "acc-new", label: "Side project", login_state: "signed_out" } as unknown as bridge.AccountInfo;

const OFFERS: SetupCheckInfo = {
  from: "Work",
  to: "the new account",
  already_there: 0,
  offers: [
    { id: "o-docs", kind: "mcp-server", name: "docs", scope: "user", verdict: "copy", note: null, suggested: true, about: null, used: null, origin: "own", provided_by: null, get_it: null, can_copy: false },
    { id: "o-perm", kind: "permissions", name: "permissions", scope: "user", verdict: "copy", note: null, suggested: true, about: null, used: null, origin: "own", provided_by: null, get_it: null, can_copy: false },
    { id: "o-line", kind: "status-line", name: "status line", scope: "user", verdict: "copy", note: null, suggested: true, about: null, used: null, origin: "own", provided_by: null, get_it: null, can_copy: false },
    {
      id: "o-tidy",
      kind: "plugin",
      name: "tidy@market",
      scope: "user",
      verdict: "needs-you",
      note: "install it in this account with `claude plugin install tidy@market`",
      suggested: false,
      about: null, used: null, origin: "own", provided_by: null, get_it: null, can_copy: false,
    },
  ],
};

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  delete (window as never as Seams).__AIJ_ACCOUNT_SETTINGS__;
});

function step(accounts: bridge.AccountInfo[], onCreated = vi.fn()) {
  (window as never as Seams).__AIJ_ACCOUNT_SETTINGS__ = { "acc-work": structuredClone(OFFERS) };
  const view = render(
    <FreshAccountStep
      toolName="Claude Code"
      provider="claude-code"
      taken={accounts.map((a) => a.label)}
      accounts={accounts}
      canGoBack={false}
      onBack={() => undefined}
      onImportFolder={() => undefined}
      onCreated={onCreated}
    />,
  );
  return { view, onCreated };
}

describe("adding a fresh App without signing in (rc31: P8 step 4, FL1 step 6)", () => {
  it("Add, sign in later adds it signed out and goes on with no sign-in", async () => {
    const create = vi.spyOn(bridgeAccounts, "createAccount").mockResolvedValue(NEW);
    const { view, onCreated } = step([CODEX]);
    const later = await view.findByTestId("first-run-fresh-later");
    expect(later.textContent).toBe("Add, sign in later");
    fireEvent.click(later);
    await waitFor(() => expect(onCreated).toHaveBeenCalled());
    expect(create).toHaveBeenCalledWith("claude-code", "Claude Code", null);
    expect(onCreated).toHaveBeenCalledWith(null);
  });

  it("Create and sign in still queues its sign-in", async () => {
    vi.spyOn(bridgeAccounts, "createAccount").mockResolvedValue(NEW);
    const { view, onCreated } = step([CODEX]);
    fireEvent.click(await view.findByTestId("first-run-fresh-create"));
    await waitFor(() => expect(onCreated).toHaveBeenCalled());
    expect(onCreated.mock.calls[0]![0]).toMatchObject({ accountId: "acc-new" });
  });
});

describe("a fresh account's usual settings", () => {
  it("offers nothing without another account of the same tool", async () => {
    const { view } = step([CODEX]);
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(view.queryByTestId("start-with-settings")).toBeNull();
  });

  it("starts ticked, says what comes with it, and opens to the list", async () => {
    const { view } = step([WORK, CODEX]);
    const line = await view.findByTestId("start-with-settings");
    expect((line.querySelector('input[type="checkbox"]') as HTMLInputElement).checked).toBe(true);
    expect(line.textContent).toContain("Start with the same settings as");
    expect(line.textContent).toContain("Work");
    // AJ-E3619: Copied · Never copied (the kit's CarryList), each item behind Choose which.
    const carry = await view.findByTestId("fresh-carry");
    expect(within(carry).getByRole("list", { name: "Copied" }).textContent).toBe("MCP serversPermissionsStatus line");
    expect(within(carry).getByRole("list", { name: "Never copied" }).textContent).toBe("Sign-inHistoryCaches");
    const more = view.getByRole("button", { name: /Choose which · 3 of 4 ticked/ });
    expect(more.getAttribute("aria-expanded")).toBe("false");
    fireEvent.click(more);
    expect(more.getAttribute("aria-expanded")).toBe("true");
    expect(view.getByText(/claude plugin install tidy@market/)).toBeTruthy();
  });

  it("copies what's ticked once the account is made", async () => {
    vi.spyOn(bridgeAccounts, "createAccount").mockResolvedValue(NEW);
    const apply = vi.spyOn(copy, "accountSettingsApply");
    const { view, onCreated } = step([WORK]);
    fireEvent.click(await view.findByTestId("fresh-choose-which"));
    // The user unticks the status line.
    fireEvent.click(view.getByRole("checkbox", { name: /Status line/ }));
    fireEvent.click(view.getByTestId("first-run-fresh-create"));
    await waitFor(() => expect(onCreated).toHaveBeenCalled());
    expect(apply).toHaveBeenCalledWith("acc-new", "acc-work", ["o-docs", "o-perm"]);
    expect(onCreated.mock.calls[0]![0]).toMatchObject({ accountId: "acc-new" });
  });

  it("copies nothing when the line is unticked", async () => {
    vi.spyOn(bridgeAccounts, "createAccount").mockResolvedValue(NEW);
    const apply = vi.spyOn(copy, "accountSettingsApply");
    const { view, onCreated } = step([WORK]);
    const line = await view.findByTestId("start-with-settings");
    await view.findByTestId("fresh-choose-which");
    fireEvent.click(line.querySelector('input[type="checkbox"]')!);
    fireEvent.click(view.getByTestId("first-run-fresh-create"));
    await waitFor(() => expect(onCreated).toHaveBeenCalled());
    expect(apply).not.toHaveBeenCalled();
  });

  it("says what couldn't be copied before moving on", async () => {
    vi.spyOn(bridgeAccounts, "createAccount").mockResolvedValue(NEW);
    vi.spyOn(copy, "accountSettingsApply").mockResolvedValue([
      { offer: "o-docs", record: "r1", message: "Set up the MCP server docs", note: null },
      { offer: "o-perm", record: null, message: "it has its own permissions already", note: null },
    ]);
    const { view, onCreated } = step([WORK]);
    await view.findByTestId("fresh-choose-which");
    fireEvent.click(view.getByTestId("first-run-fresh-create"));
    expect(await view.findByTestId("first-run-fresh-settings")).toBeTruthy();
    expect(view.getByText(/it has its own permissions already/)).toBeTruthy();
    expect(onCreated).not.toHaveBeenCalled();
    fireEvent.click(view.getByRole("button", { name: "Continue" }));
    expect(onCreated).toHaveBeenCalled();
  });

  it("waits for what the account offers before Create", async () => {
    // Review of AJ-E1508 (M3): a quick Create copied nothing.
    let answer: (check: SetupCheckInfo) => void = () => undefined;
    vi.spyOn(copy, "accountSettingsCheck").mockReturnValue(new Promise((resolve) => (answer = resolve)));
    const { view } = step([WORK]);
    const create = view.getByTestId("first-run-fresh-create") as HTMLButtonElement;
    expect(create.disabled).toBe(true);
    answer(structuredClone(OFFERS));
    await waitFor(() => expect(create.disabled).toBe(false));
  });

  it("never carries one account's ticks over to another", async () => {
    const PERSONAL = { id: "acc-personal", label: "Personal", provider: "claude-code" } as unknown as bridge.AccountInfo;
    (window as never as Seams).__AIJ_ACCOUNT_SETTINGS__ = {
      "acc-work": structuredClone(OFFERS),
      "acc-personal": { ...structuredClone(OFFERS), from: "Personal", offers: [{ ...OFFERS.offers[1]!, suggested: false }] },
    };
    vi.spyOn(bridgeAccounts, "createAccount").mockResolvedValue(NEW);
    const apply = vi.spyOn(copy, "accountSettingsApply");
    const view = render(
      <FreshAccountStep
        toolName="Claude Code"
        provider="claude-code"
        taken={["Work", "Personal"]}
        accounts={[WORK, PERSONAL]}
        canGoBack={false}
        onBack={() => undefined}
        onImportFolder={() => undefined}
        onCreated={() => undefined}
      />,
    );
    await view.findByTestId("fresh-choose-which");
    pick(view.getByRole("button", { name: /^App to copy the settings from/ }), "Personal");
    // Personal's permissions aren't ticked for the user: Work's ticks don't
    // come with the change.
    await view.findByRole("button", { name: /Choose which · 0 of 1 ticked/ });
    fireEvent.click(view.getByTestId("first-run-fresh-create"));
    await waitFor(() => expect(bridgeAccounts.createAccount).toHaveBeenCalled());
    expect(apply).not.toHaveBeenCalled();
  });

  it("shows the line when the accounts arrive after it first draws", async () => {
    // Review of AJ-E1508 (M4).
    (window as never as Seams).__AIJ_ACCOUNT_SETTINGS__ = { "acc-work": structuredClone(OFFERS) };
    const props = {
      toolName: "Claude Code",
      provider: "claude-code",
      taken: null,
      canGoBack: false,
      onBack: () => undefined,
      onImportFolder: () => undefined,
      onCreated: () => undefined,
    };
    const view = render(<FreshAccountStep {...props} accounts={[]} />);
    expect(view.queryByTestId("start-with-settings")).toBeNull();
    view.rerender(<FreshAccountStep {...props} taken={["Work"]} accounts={[WORK]} />);
    expect(await view.findByTestId("start-with-settings")).toBeTruthy();
  });

  it("says what the user should know about what was copied", async () => {
    vi.spyOn(bridgeAccounts, "createAccount").mockResolvedValue(NEW);
    vi.spyOn(copy, "accountSettingsApply").mockResolvedValue([
      {
        offer: "o-line",
        record: "r1",
        message: "Set up the status line (it runs a script from the other account's folder)",
        note: "it runs a script from the other account's folder",
      },
    ]);
    const { view, onCreated } = step([WORK]);
    await view.findByTestId("fresh-choose-which");
    fireEvent.click(view.getByTestId("first-run-fresh-create"));
    expect(await view.findByText(/runs a script from the other account's folder/)).toBeTruthy();
    expect(onCreated).not.toHaveBeenCalled();
  });

  it("Enter waits for what the account offers too", async () => {
    // Re-review of AJ-E1508: Enter in the name field skipped the wait.
    let answer: (check: SetupCheckInfo) => void = () => undefined;
    vi.spyOn(copy, "accountSettingsCheck").mockReturnValue(new Promise((resolve) => (answer = resolve)));
    const made = vi.spyOn(bridgeAccounts, "createAccount").mockResolvedValue(NEW);
    const { view } = step([WORK]);
    fireEvent.submit(view.getByTestId("first-run-fresh"));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(made).not.toHaveBeenCalled();
    answer(structuredClone(OFFERS));
    await view.findByTestId("fresh-choose-which");
    fireEvent.submit(view.getByTestId("first-run-fresh"));
    await waitFor(() => expect(made).toHaveBeenCalled());
  });
});
