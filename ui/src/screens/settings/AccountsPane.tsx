/**
 * AJ-E2110 — Settings › Accounts: renewal reminders (D-12), and the way
 * to the Accounts page, where each subscription is shown with the
 * profiles that use it (D-35).
 */
import { useEffect, useState, type JSX } from "react";
import { Button } from "../../components/primitives";
import { RenewalSettingsCard } from "../../components/SettingsSections";
import { ToolLogo } from "../../components/ToolLogo";
import { ToolNewerLine, ToolUpdateChecks, useToolUpdates } from "../../components/ToolUpdateLine";
import { accountsList } from "../../lib/ipc/accounts";
import { providersDiscover, type ProviderInstallData } from "../../lib/ipc/providers";
import type { AccountInfo } from "../../types/generated/AccountInfo";
import { installWords } from "../../lib/providers";
import { useTools } from "../../lib/tools";
import { Pane, PaneSection, SettingRow, SwitchRow } from "./parts";
import { appSettingGet, appSettingSet } from "../../lib/ipc/settings";
import { IconGauge } from "../../components/bot/bot-icons";
import { useActionHost } from "../../components/ItemMenu";
import { IconProfiles } from "../../components/icons";
import { THIS_MACHINE_IN_TEXT } from "../../lib/machine-words";

/** What this Mac has of each tool, read once (null while reading). */
function useInstalls(): ProviderInstallData[] | null {
  const [rows, setRows] = useState<ProviderInstallData[] | null>(null);
  useEffect(() => {
    void providersDiscover().then(setRows, () => setRows([]));
  }, []);
  return rows;
}

/** 0.1.5: the tools you have accounts on — what's installed and how many
 * accounts each has (the tool page folded in here: the review of 0.1.4
 * found it added nothing Accounts didn't show). */
function ToolsSection({ accounts }: { accounts: AccountInfo[] }): JSX.Element | null {
  const installs = useInstalls();
  const tools = useTools().filter((tool) => accounts.some((account) => account.provider === tool.id));
  const [updates, setChecks] = useToolUpdates(tools.map((tool) => tool.id));
  const host = useActionHost();
  if (tools.length === 0) return null;
  return (
    <PaneSection id="tools" title="Tools on this computer" footer={`Versions as installed on ${THIS_MACHINE_IN_TEXT}. AI Juggler never updates them.`}>
      {tools.map((tool) => {
        const install = installs?.find((row) => row.provider === tool.id);
        const count = accounts.filter((account) => account.provider === tool.id).length;
        return (
          <SettingRow
            key={tool.id}
            testId="settings-tool"
            // AJ-E3619 rank 21 (D-126 batch 3): the tool's own logo (RC-2), not a muted letter.
            icon={<ToolLogo tool={tool.id} kind="cli" size={24} />}
            title={tool.display_name}
            description={`${count === 1 ? "1 app" : `${count} apps`} · ${installs === null ? "checking what's installed…" : install ? installWords(install) : "Couldn't check what's installed"}`}
            // AJ-E3206 R3: each tool's row opens its Tool page (AJ-E3104),
            // with the action's own words, as the tool's menu says it. Its
            // name starts with those words (WCAG 2.5.3, Label in Name), then
            // says which tool.
            control={
              host.openTool && (
                <Button size="sm" variant="secondary" onClick={() => host.openTool!(tool)} aria-label={`Open its page: ${tool.display_name}`} data-testid="settings-tool-open">
                  Open its page
                </Button>
              )
            }
          >
            <ToolNewerLine info={updates[tool.id]} name={tool.display_name} />
          </SettingRow>
        );
      })}
      {Object.keys(updates).length > 0 && (
        <li className="px-4 py-3">
          <ToolUpdateChecks rows={updates} onChange={setChecks} />
        </li>
      )}
    </PaneSection>
  );
}

/** 0.5.9 (D-197): the setting the hidden launch reads; on unless "off". */
export const APP_LAUNCH_KEY = "limits_app_launch";

/** 0.5.9 (D-197): Usage readings: whether a closed Claude app profile may
 * be opened briefly, hidden, so its usage stays fresh. On by default; the
 * hint says what "on" does. */
function UsageReadingsSection(): JSX.Element {
  const [on, setOn] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    void appSettingGet(APP_LAUNCH_KEY).then(
      (value) => setOn(value !== "off"),
      () => setOn(true),
    );
  }, []);
  return (
    <PaneSection
      id="usage-readings"
      title="Usage readings"
      footer="AI Juggler keeps each account's usage under 15 minutes old by asking each tool itself. Reading it never uses your plan's limits."
    >
      <SwitchRow
        icon={IconGauge}
        title="Open a closed Claude app profile to read its usage"
        description="When on, a closed Claude app profile is opened hidden for up to 30 seconds, at most every 30 minutes, when AI Juggler can't read its usage any other way. The Claude app fetches its usage, then it's quit. Never while you have it open, on low battery or with the lid closed."
        checked={on ?? true}
        disabled={on === null}
        testId="usage-app-launch"
        note={error}
        noteTone="warning"
        onChange={(next) => {
          setOn(next);
          setError(null);
          void appSettingSet(APP_LAUNCH_KEY, next ? "on" : "off").catch(() => {
            setOn(!next);
            setError("Couldn't save that. Try again.");
          });
        }}
      />
    </PaneSection>
  );
}

/** Every account (each profile's sign-in), read once for a pane. */
export function useAccounts(): AccountInfo[] {
  const [accounts, setAccounts] = useState<AccountInfo[]>([]);
  useEffect(() => {
    void accountsList().then(setAccounts, () => setAccounts([]));
  }, []);
  return accounts;
}

export function AccountsPane({ anchor }: { anchor?: string }): JSX.Element {
  const accounts = useAccounts();
  return (
    <Pane id="accounts" title="Accounts" anchor={anchor}>
      <PaneSection
        id="accounts-page"
        title="Accounts and apps"
        footer="An account is a subscription you pay for. An app is where you work with it, one tool with its own sign-in, like Claude Code · Work Max; several apps can share one account."
      >
        <SettingRow icon={IconProfiles}
          title="Your accounts"
          description="Each subscription with its limits, and the apps signed in to it."
          control={
            <Button size="sm" variant="secondary" onClick={() => window.dispatchEvent(new CustomEvent("aij:open-screen", { detail: { id: "accounts" } }))} data-testid="settings-open-accounts">
              Open Accounts
            </Button>
          }
        />
      </PaneSection>
      <ToolsSection accounts={accounts} />
      <UsageReadingsSection />
      <PaneSection id="renewal" title="Renewal dates" footer="AI Juggler never reads your billing. The reminder shows in your alerts and on the account's usage." card>
        <RenewalSettingsCard accounts={accounts} />
      </PaneSection>
    </Pane>
  );
}
