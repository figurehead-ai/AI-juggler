/**
 * Settings › Notifications: AJ-E611's anti-fatigue rules, now the user's
 * (quiet hours, which Apps the digest includes), and AJ-E1510's system
 * notifications — off until the user picks what may interrupt them. The
 * quiet hours and the Apps left out apply to both.
 *
 * AJ-E3619 (D-126, the d126 `notif` mock): rich, on the kit. "Tell me
 * outside AI Juggler" with how many are on, its switches grouped
 * (Sessions, Accounts, This Mac, Watches and the digest) in one card, and
 * beside it "Looks like this": the notification the row in hand sends,
 * with Send a test. Then Quiet hours as a switch with its two hours and a
 * day bar, When to tell me, and the digest with the Apps in it. Each
 * switch takes effect at once (TGL-1).
 */
import { useEffect, useState, type JSX } from "react";
import { openWatches } from "../lib/watches-open";
import { watchesSummary } from "../lib/ipc/watch-view";
import { DOORS } from "./watches/watches-words";
import { NoAccounts, Status, useAccountName } from "./SettingsSections";
import { errorText } from "../lib/bridge";
import { appSettingGet, appSettingSet, notificationPrefsGet, notificationPrefsSet } from "../lib/ipc/settings";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { NotificationPrefsInfo } from "../types/generated/NotificationPrefsInfo";
import { notificationsGet, notificationsSet, type SystemNotificationsInfo } from "../lib/ipc/notifications";
import { saveOptimistic } from "../lib/optimistic";
import { CheckRow, PickRow, Picker, RowList, ToggleRow } from "./controls";
import { IconGaugeLow, IconProfiles } from "./icons";
import { IconSnooze } from "./icons-actions";
import { IconAsk } from "./icons-menu";
import { IconSparkle } from "./bot/bot-icons";
import { Section } from "./Section";
import { KIND_GROUPS, KIND_IDS, KINDS, onCount, type NotifyKind } from "./notification-kinds";
import { NotificationPreview } from "./NotificationPreview";
import { QuietHours } from "./QuietHours";

/** AJ-E2904: the choices, as the backend accepts them. */
const WAITS = [0, 2, 5, 10, 15, 30];
const LEVELS = [50, 70, 80, 90, 95, 99];
const waitLabel = (minutes: number) => (minutes === 0 ? "Right away" : `${minutes} minutes`);

type OnStatus = (status: string | null, error: string | null) => void;

/** AJ-E1510: which kinds may become a system notification, in groups,
 * with the preview of the row in hand beside them. */
function SystemNotifications({ onStatus }: { onStatus: OnStatus }): JSX.Element {
  const [kinds, setKinds] = useState<SystemNotificationsInfo | null>(null);
  const [shown, setShown] = useState<NotifyKind | null>(null);
  useEffect(() => {
    void notificationsGet().then(setKinds, (cause) => onStatus(null, errorText(cause)));
  }, [onStatus]);
  // The heading is there from the first frame: a link or a search lands
  // on it while the switches are still being read.
  if (!kinds) return <Section title="Tell me outside AI Juggler" titleId="settings-notifications-title" />;
  const save = (id: NotifyKind, on: boolean) => {
    const what = KINDS[id].when;
    setShown(id);
    // §4.15: a failed save puts the switch back and says why.
    void saveOptimistic({
      previous: kinds,
      next: { ...kinds, [id]: on },
      show: setKinds,
      save: notificationsSet,
      onSaved: () => onStatus(on ? `You'll get a notification when ${what}.` : `No notification when ${what}.`, null),
      onFailed: (words) => onStatus(null, words),
    });
  };
  // The first kind that's on, else a session waiting: what the preview
  // shows before a row is touched.
  const first = KIND_IDS.find((id) => kinds[id]) ?? "waiting";
  return (
    <Section title="Tell me outside AI Juggler" help={<span data-testid="notify-count">{onCount(kinds)}</span>} titleId="settings-notifications-title" testId="system-notifications">
      <div className="@container min-w-0">
        <div className="flex min-w-0 flex-col items-start gap-5 @[44rem]:flex-row @[44rem]:gap-6">
          <div className="flex w-full min-w-0 flex-1 flex-col gap-0.5 rounded-card bg-surface p-1.5 inset-ring-1 inset-ring-frame" data-testid="notify-kinds">
            {KIND_GROUPS.map((group) => (
              <div key={group.label} role="group" aria-label={group.label} className="flex flex-col gap-0.5" data-settings-row>
                <p aria-hidden="true" className="section-label px-3 pb-0.5 pt-2.5">
                  {group.label}
                </p>
                {group.kinds.map((id) => (
                  <div key={id} onFocus={() => setShown(id)}>
                    <ToggleRow icon={KINDS[id].icon} title={KINDS[id].label} help={KINDS[id].hint} checked={kinds[id]} onChange={(on) => save(id, on)} testId={`pref-notify-${id}`} />
                    {/* AJ-E3816: the watches themselves live on their own page. */}
                    {id === "watch" && <ManageWatches />}
                  </div>
                ))}
              </div>
            ))}
          </div>
          <div className="w-full shrink-0 @[44rem]:sticky @[44rem]:top-4 @[44rem]:w-[248px]">
            <NotificationPreview kind={shown ?? first} onStatus={onStatus} />
          </div>
        </div>
      </div>
      <p className="px-1 text-meta text-muted">Each shows once and never while AI Juggler is in front; clicking it opens that session. Several within a minute come as one notification.</p>
    </Section>
  );
}

/** The link under "Watches and reminders": the Watches page, with its count. */
function ManageWatches(): JSX.Element {
  const [n, setN] = useState<number | null>(null);
  useEffect(() => {
    let live = true;
    void watchesSummary().then(
      (summary) => live && setN(summary.watching + summary.paused),
      () => live && setN(null),
    );
    return () => {
      live = false;
    };
  }, []);
  return (
    <button type="button" onClick={() => openWatches()} className="mb-1 ml-[54px] inline-flex w-fit items-center gap-1 rounded text-meta font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" data-testid="settings-manage-watches">
      {n ? DOORS.manage(n) : DOORS.manage(0).replace(/ · 0$/, "")}
      <span aria-hidden="true">›</span>
    </button>
  );
}

/** AJ-E2904: when a wait becomes news, and the two warnings for an
 * account running out. */
function WhenToTell({ prefs, save }: { prefs: NotificationPrefsInfo; save: (next: NotificationPrefsInfo, done: string) => void }): JSX.Element {
  const level = (pct: number) => ({ value: String(pct), label: `${pct} %` });
  return (
    <Section title="When to tell me" help="For Needs you, the bell and the notifications above" testId="when-to-tell">
      <RowList>
        <PickRow icon={IconAsk} on>
          <span>Tell me when a session waits longer than</span>
          <Picker choice
            size="sm"
            ariaLabel="Tell me when a session waits longer than"
            value={String(prefs.wait_after_min)}
            onChange={(value) => {
              const minutes = Number.parseInt(value, 10);
              save(
                { ...prefs, wait_after_min: minutes },
                minutes === 0 ? "A waiting session is told right away." : `A waiting session is told once it has waited ${minutes} minutes.`,
              );
            }}
            testId="wait-after"
            options={WAITS.map((minutes) => ({ value: String(minutes), label: waitLabel(minutes) }))}
          />
          <span className="w-full text-meta text-muted">Needs you and the bell show a wait at once either way.</span>
        </PickRow>
        <PickRow icon={IconGaugeLow} on>
          <span>Warn when an account has used</span>
          <Picker choice
            size="sm"
            ariaLabel="First warning at"
            value={String(prefs.quota_first_pct)}
            onChange={(value) => {
              const first = Number.parseInt(value, 10);
              save({ ...prefs, quota_first_pct: first }, `The first warning comes at ${first} % used.`);
            }}
            testId="quota-first"
            options={LEVELS.filter((pct) => pct < prefs.quota_last_pct).map(level)}
          />
          <span>and again at</span>
          <Picker choice
            size="sm"
            ariaLabel="Last warning at"
            value={String(prefs.quota_last_pct)}
            onChange={(value) => {
              const last = Number.parseInt(value, 10);
              save({ ...prefs, quota_last_pct: last }, `The last warning comes at ${last} % used.`);
            }}
            testId="quota-last"
            options={LEVELS.filter((pct) => pct > prefs.quota_first_pct).map(level)}
          />
          <span className="w-full text-meta text-muted">Once each per 5-hour or weekly window. An estimate says "about".</span>
        </PickRow>
      </RowList>
    </Section>
  );
}

/** AJ-E3712 R7: the agent digest's own switch (on unless turned off):
 * off, Home gets no digest item and the digest no notification. */
const DIGEST_ON_KEY = "digest.on";

/** The digest: its own switch, and (AJ-E611) the Apps in it and in the
 * notifications. */
function Digest({ prefs, accounts, save, onStatus }: { prefs: NotificationPrefsInfo; accounts: AccountInfo[]; save: (next: NotificationPrefsInfo, done: string) => void; onStatus: OnStatus }): JSX.Element {
  const accountName = useAccountName();
  const [on, setOn] = useState<boolean | null>(null);
  useEffect(() => {
    void appSettingGet(DIGEST_ON_KEY).then((stored) => setOn(stored !== "false"), () => setOn(true));
  }, []);
  const left = accounts.filter((account) => prefs.digest_muted_accounts.includes(account.id)).length;
  return (
    <Section title="The digest and your apps" help={accounts.length === 0 ? undefined : left === 0 ? "Every app is in" : `${left} of ${accounts.length} left out`}>
      {on !== null && (
        <div data-testid="agent-digest">
          <RowList>
            <ToggleRow
              icon={IconSparkle}
              title="Write a digest of what your agents did"
              help="On Home, a line per agent, what needs you first. Made on this computer; nothing leaves it."
              checked={on}
              onChange={(next) => {
                setOn(next);
                appSettingSet(DIGEST_ON_KEY, next ? "" : "false").then(
                  () => onStatus(next ? "The digest is on." : "No digest: Home shows each item on its own.", null),
                  (cause: unknown) => {
                    setOn(!next);
                    onStatus(null, errorText(cause));
                  },
                );
              }}
              testId="agent-digest-on"
            />
          </RowList>
        </div>
      )}
      <fieldset className="m-0 flex min-w-0 flex-col gap-2 border-0 p-0" data-testid="digest-accounts">
        <legend className="mb-2 px-1 text-meta text-ink-2">In the digest and notifications</legend>
        {accounts.length === 0 ? (
          <NoAccounts />
        ) : (
          <RowList>
            {accounts.map((account) => {
              const muted = prefs.digest_muted_accounts.includes(account.id);
              const name = accountName(account);
              return (
                <div key={account.id} data-testid="digest-account">
                  <CheckRow
                    icon={IconProfiles}
                    title={name}
                    checked={!muted}
                    onChange={(next) =>
                      save(
                        { ...prefs, digest_muted_accounts: next ? prefs.digest_muted_accounts.filter((id) => id !== account.id) : [...prefs.digest_muted_accounts, account.id] },
                        next ? `${name} is back in the digest and notifications.` : `${name} is left out of the digest and notifications.`,
                      )
                    }
                  />
                </div>
              );
            })}
          </RowList>
        )}
      </fieldset>
    </Section>
  );
}

export function NotificationSettingsCard({ accounts }: { accounts: AccountInfo[] }): JSX.Element {
  const [prefs, setPrefs] = useState<NotificationPrefsInfo | null>(null);
  const [status, setStatus] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    void notificationPrefsGet().then(setPrefs, (cause) => setError(errorText(cause)));
  }, []);
  const save = (next: NotificationPrefsInfo, done: string) => {
    if (prefs === null) return;
    setError(null);
    void saveOptimistic({ previous: prefs, next, show: setPrefs, save: notificationPrefsSet, onSaved: () => setStatus(done), onFailed: setError });
  };
  const [onStatus] = useState(() => (done: string | null, failed: string | null) => {
    setError(failed);
    if (done) setStatus(done);
  });
  return (
    <div className="flex flex-col gap-8" data-testid="settings-notifications">
      <SystemNotifications onStatus={onStatus} />
      {prefs && <QuietHours prefs={prefs} save={save} icon={IconSnooze} />}
      {prefs && <WhenToTell prefs={prefs} save={save} />}
      {prefs && <Digest prefs={prefs} accounts={accounts} save={save} onStatus={onStatus} />}
      <Status status={status} error={error} />
    </div>
  );
}
