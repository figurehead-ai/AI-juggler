/**
 * Settings › the policies the user owns (wireframe 26; D-08, D-12, D-14):
 * Cleanup, Accounts & renewal dates and Fleet permissions (Notifications:
 * NotificationSettings.tsx).
 * Each is the user's choice, remembered, and shown before it takes
 * effect; nothing here is inferred or switched on by AI Juggler.
 */
import { revertedWords, saveOptimistic } from "../lib/optimistic";
import { useCallback, useEffect, useState, type JSX } from "react";
import { Button, Card, Chip } from "./primitives";
import { TierToggles } from "../pages/AccountPage";
import { AccessSheet } from "../screens/FleetScreen";
import { useFolderAppName } from "../lib/apps";
import { accountSetRenewal } from "../lib/ipc/accounts";
import { appSettingGet, appSettingSet, cleanupDefaultGet, cleanupDefaultSet } from "../lib/ipc/settings";
import { cleanupPauseSet, cleanupStatus } from "../lib/ipc/cleanup";
import { errorText } from "../lib/bridge";
import { fleetPeers } from "../lib/ipc/fleet";
import { fleetSetPermission } from "../lib/ipc/fleet-remote";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { FleetPeerInfo } from "../types/generated/FleetPeerInfo";
import { CardTitle } from "./CardTitle";
import { AccountRenewalRow } from "../screens/settings/AccountRenewalRow";
import { accountNamesApart, useSubscriptions } from "../lib/subscriptions";
import { DateField, Picker, RowChip } from "./controls";
import { IconBell, IconBroom, IconComputer } from "./icons-actions";
import { IconCalendar, IconPause } from "./icons-controls";
import { SettingSwitch } from "./SettingSwitch";
import { MACHINE_WORD } from "../lib/machine-words";

/** A folder row's App by name, as the Apps list names it (useFolderAppName):
 * a folder only a Claude app profile holds reads "Claude app · …" (the
 * 0.5 walk's F-05 and N-01). */
export function useAccountName(): (account: AccountInfo) => string {
  const name = useFolderAppName();
  return (account) => name(account.id, account.label);
}

export function NoAccounts(): JSX.Element {
  return <p className="text-meta text-ink-2">No apps yet. Add one on the Accounts screen.</p>;
}

export function Status({ status, error }: { status: string | null; error: string | null }): JSX.Element | null {
  if (error)
    return (
      <p className="text-label text-danger" role="alert">
        {error}
      </p>
    );
  if (status)
    return (
      <p className="text-label text-muted" role="status">
        {status}
      </p>
    );
  return null;
}

/** D-08: automatic cleanup is opt-in per Account; the default for new
 * Accounts is off unless the user picks it. */
export function CleanupSettingsCard({ accounts }: { accounts: AccountInfo[] }): JSX.Element {
  const accountName = useAccountName();
  const [defaultOn, setDefaultOn] = useState<boolean | null>(null);
  const [paused, setPaused] = useState<boolean | null>(null);
  // The pause switch reads the live status; if that fails it says so and
  // offers a retry instead of sitting disabled.
  const [pausedError, setPausedError] = useState<string | null>(null);
  const loadPaused = () => {
    setPausedError(null);
    void cleanupStatus().then(
      (now) => setPaused(now.paused),
      (cause) => {
        setPaused(null);
        setPausedError(errorText(cause));
      },
    );
  };
  const [status, setStatus] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    void cleanupDefaultGet().then(setDefaultOn, (cause) => setError(errorText(cause)));
    loadPaused();
    // eslint-disable-next-line react-hooks/exhaustive-deps -- once, on open
  }, []);
  return (
    <Card className="flex flex-col gap-3 p-5" data-testid="settings-cleanup">
      <div>
        <CardTitle>Cleanup</CardTitle>
        <p className="mt-0.5 text-meta text-ink-2">
          AI Juggler watches the programs every session runs. When a session leaves programs running after it ends, like dev
          servers, it tells you. It stops them by itself only for an app you've turned tidying on for, and only dev
          servers and file watchers it checked belong to that app. Shells, MCP servers and databases are never
          stopped by themselves, and every stop is recorded. After a crash, tidying waits 5 minutes and shows one
          notice; 30 seconds later the programs stop, unless you choose Undo or Keep.
        </p>
      </div>
      {/* AJ-E1558 (D-126): each choice a row with its icon chip. */}
      <div className="flex flex-wrap items-center gap-3 px-3">
        <RowChip icon={IconBroom} on={defaultOn === true} />
        <span className="text-body font-medium text-ink">Default for new apps</span>
        <Picker choice
          size="sm"
          ariaLabel="Default for new apps"
          value={defaultOn === null ? "" : defaultOn ? "tidy" : "notify"}
          disabled={defaultOn === null}
          onChange={(value) => {
            const on = value === "tidy";
            setError(null);
            void cleanupDefaultSet(on).then(
              (saved) => {
                setDefaultOn(saved);
                setStatus(
                  saved
                    ? "New apps will tidy left-behind dev servers. Existing apps keep their own choice."
                    : "New apps will notify only. Existing apps keep their own choice.",
                );
              },
              (cause) => setError(errorText(cause)),
            );
          }}
          testId="cleanup-default"
          options={[
            { value: "notify", label: "Notify only", icon: IconBell },
            { value: "tidy", label: "Tidy left-behind dev servers", icon: IconBroom },
          ]}
        />
        <p className="basis-full text-label text-muted" data-testid="cleanup-default-hint">
          Sets each app's first switch below for apps you add from now on. Tidying after a crash always starts off.
        </p>
      </div>
      {/* AJ-E508 Req.4: the global kill-switch, here and in Cleanup's ⋯. */}
      <SettingSwitch
        id="cleanup-pause"
        icon={IconPause}
        label="Pause automatic cleanup"
        hint="For every app, until you turn this off. Nothing is stopped by itself while paused."
        checked={paused === true}
        disabled={paused === null}
        testId="settings-cleanup-pause"
        onChange={(next) => {
          setError(null);
          void cleanupPauseSet(next).then(
            (now) => {
              setPaused(now.paused);
              setStatus(now.paused ? "Automatic cleanup is paused." : "Automatic cleanup is on again for the apps that have it.");
            },
            (cause) => setError(errorText(cause)),
          );
        }}
      />
      {pausedError && (
        <p className="flex flex-wrap items-center gap-2 text-label text-danger" role="alert" data-testid="settings-cleanup-pause-error">
          Couldn't read whether automatic cleanup is paused: {pausedError}
          <Button size="sm" variant="secondary" onClick={loadPaused}>
            Try again
          </Button>
        </p>
      )}
      <Status status={status} error={error} />
      <div className="flex flex-col gap-2" data-testid="cleanup-accounts">
        {accounts.length === 0 ? (
          <NoAccounts />
        ) : (
          accounts.map((account) => (
            <div key={account.id} className="flex flex-col gap-0.5 rounded-[10px] bg-surface-2 p-1.5" data-testid="cleanup-account">
              <span className="px-3 pt-1 text-meta font-semibold text-ink">{accountName(account)}</span>
              {/* AJ-E3619: the rows are list items now (Settings' switch rows). */}
              <ul className="flex flex-col gap-0.5">
                <TierToggles accountId={account.id} initial={account.cleanup_opt_in} explain={false} />
              </ul>
            </div>
          ))
        )}
      </div>
    </Card>
  );
}

const WARN_DAYS = [1, 3, 7, 14, 30];

function RenewalRow({ account }: { account: AccountInfo }): JSX.Element {
  const accountName = useAccountName();
  const [date, setDate] = useState(account.renewal_date ?? "");
  const [error, setError] = useState<string | null>(null);
  const id = `settings-renewal-${account.id}`;
  const commit = (next: string | null) => {
    setError(null);
    const previous = account.renewal_date ?? "";
    void accountSetRenewal(account.id, next).then(
      (saved) => setDate(saved.renewal_date ?? ""),
      (cause) => {
        // §4.15: the date goes back to the saved one, and says why.
        setDate(previous);
        setError(revertedWords(cause));
      },
    );
  };
  return (
    <div className="flex flex-wrap items-center gap-3 px-3 py-2" data-testid="settings-renewal">
      <RowChip icon={IconCalendar} on={date !== ""} />
      <label htmlFor={id} className="min-w-44 text-body font-medium text-ink">
        {accountName(account)}
      </label>
      {/* A8: saved whole, on commit; unset reads "Not set", never today. */}
      <DateField
        id={id}
        value={date || null}
        onCommit={(next) => {
          setDate(next ?? "");
          commit(next);
        }}
        size="sm"
        className="w-32"
      />
      {date ? (
        <Button size="sm" variant="secondary" onClick={() => commit(null)}>
          Clear{" "}<span className="sr-only">the renewal date for {accountName(account)}</span>
        </Button>
      ) : (
        <span className="text-label text-muted">Not set: no renewal reminders</span>
      )}
      {error && (
        <span className="text-label text-danger" role="alert">
          {error}
        </span>
      )}
    </div>
  );
}

/** D-12: renewal dates are entered by the user, never guessed. D-62:
 * one row per Account (set once for its Apps); an App whose sign-in
 * isn't read yet keeps its own row. */
export function RenewalSettingsCard({ accounts }: { accounts: AccountInfo[] }): JSX.Element {
  const [version, setVersion] = useState(0);
  const subs = useSubscriptions(version);
  const onAccount = (subs ?? []).filter((sub) => sub.account_id);
  // F3 (SK48-8): twin Accounts listed together carry their tool.
  const named = accountNamesApart(onAccount);
  const covered = new Set(onAccount.flatMap((sub) => sub.profiles.map((profile) => profile.id)));
  const loose = accounts.filter((account) => !covered.has(account.id));
  const [warnDays, setWarnDays] = useState<number | null>(null);
  const [status, setStatus] = useState<string | null>(null);
  useEffect(() => {
    void appSettingGet("renewal_warn_days").then((raw) => {
      const parsed = raw === null ? Number.NaN : Number.parseInt(raw, 10);
      setWarnDays(Number.isNaN(parsed) ? 7 : Math.min(30, Math.max(1, parsed)));
    });
  }, []);
  const options = warnDays !== null && !WARN_DAYS.includes(warnDays) ? [...WARN_DAYS, warnDays].sort((a, b) => a - b) : WARN_DAYS;
  return (
    <Card className="flex flex-col gap-3 p-5" data-testid="settings-renewal-card">
      <div>
        <CardTitle>Accounts &amp; renewal dates</CardTitle>
        <p className="mt-0.5 text-meta text-ink-2">
          Enter a renewal date to get a reminder before it renews.
        </p>
      </div>
      <div className="flex flex-wrap items-center gap-3 px-3">
        <RowChip icon={IconBell} on={warnDays !== null} />
        <span className="text-body font-medium text-ink">Remind me</span>
        <Picker choice
          size="sm"
          ariaLabel="Remind me"
          value={warnDays === null ? "" : String(warnDays)}
          disabled={warnDays === null}
          onChange={(value) => {
            const days = Number.parseInt(value, 10);
            // §4.15: a failed save puts the old choice back and says why.
            void saveOptimistic({
              previous: warnDays,
              next: days,
              show: setWarnDays,
              save: () => appSettingSet("renewal_warn_days", String(days)),
              onSaved: () => setStatus(`Renewal reminders start ${days} ${days === 1 ? "day" : "days"} before.`),
              onFailed: setStatus,
            });
          }}
          testId="renewal-warn-days"
          options={options.map((days) => ({ value: String(days), label: `${days} ${days === 1 ? "day" : "days"}` }))}
        />
        <span className="text-meta text-muted">before a renewal</span>
      </div>
      <Status status={status} error={null} />
      <div className="flex flex-col gap-0.5">
        {accounts.length === 0 ? (
          <NoAccounts />
        ) : (
          subs !== null && (
            <>
              {onAccount.map((sub) => (
                <AccountRenewalRow key={sub.key} sub={sub} name={named(sub)} onChanged={() => setVersion((was) => was + 1)} />
              ))}
              {loose.map((account) => (
                <RenewalRow key={account.id} account={account} />
              ))}
            </>
          )
        )}
      </div>
    </Card>
  );
}

/** What each paired Mac may do on this one (the same sheet as Fleet). */
export function FleetPermissionsCard(): JSX.Element {
  const [peers, setPeers] = useState<FleetPeerInfo[] | null>(null);
  const [editing, setEditing] = useState<FleetPeerInfo | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const reload = useCallback(async () => {
    setPeers(await fleetPeers());
  }, []);
  useEffect(() => {
    void reload().catch((cause) => setError(errorText(cause)));
  }, [reload]);
  return (
    <Card className="flex flex-col gap-3 p-5" data-testid="settings-fleet">
      <div>
        <CardTitle>Fleet permissions</CardTitle>
        <p className="mt-0.5 text-meta text-ink-2">
          Choose what each paired {MACHINE_WORD} may do here.
        </p>
      </div>
      {peers !== null && peers.length === 0 && (
        <p className="text-meta text-ink-2">No paired Macs. Pair one on the Fleet screen.</p>
      )}
      {peers !== null && peers.length > 0 && (
        <ul className="flex flex-col gap-0.5">
          {peers.map((peer) => (
            <li key={peer.machine_id} className="flex flex-wrap items-center gap-3 rounded-[10px] px-3 py-2" data-testid="settings-fleet-peer">
              <RowChip icon={IconComputer} on={peer.permission === "control"} />
              <span className="min-w-0 flex-1 text-body font-medium text-ink">{peer.label}</span>
              <Chip tone="neutral">
                {peer.permission === "control" && peer.ask_each_time ? "View + control · asks each time" : peer.permission_label}
              </Chip>
              <Button size="sm" variant="ghost" onClick={() => setEditing(peer)}>
                Access…{" "}<span className="sr-only">for {peer.label} on this Mac</span>
              </Button>
            </li>
          ))}
        </ul>
      )}
      <Status status={null} error={error} />
      {editing !== null && (
        <AccessSheet
          peer={editing}
          busy={busy}
          onCancel={() => setEditing(null)}
          onSave={(permission, ask) => {
            setBusy(true);
            setError(null);
            void fleetSetPermission(editing.machine_id, permission, ask)
              .then(reload)
              .then(
                () => setEditing(null),
                (cause) => setError(errorText(cause)),
              )
              .finally(() => setBusy(false));
          }}
        />
      )}
    </Card>
  );
}
