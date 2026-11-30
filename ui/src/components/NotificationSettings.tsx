/**
 * Settings › Notifications: AJ-E611's anti-fatigue rules, now the user's
 * (quiet hours, which Accounts the hourly digest includes), and AJ-E1510's
 * system notifications — off until the user picks what may interrupt them.
 * The quiet hours and the Accounts left out apply to both.
 *
 * Design review 29–31: a card per part, each headed in the section-title
 * style; the rarely changed quiet hours and digest fold behind one line
 * that says their values.
 */
import { Fragment, useEffect, useState, type JSX } from "react";
import { openWatches } from "../lib/watches-open";
import { watchesSummary } from "../lib/ipc/watch-view";
import { DOORS } from "./watches/watches-words";
import { Card } from "./primitives";
import { SettingSwitch } from "./SettingSwitch";
import { NoAccounts, Status, useAccountName } from "./SettingsSections";
import { errorText } from "../lib/bridge";
import { appSettingGet, appSettingSet, notificationPrefsGet, notificationPrefsSet } from "../lib/ipc/settings";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { NotificationPrefsInfo } from "../types/generated/NotificationPrefsInfo";
import { notificationsGet, notificationsSendTest, notificationsSet, type SystemNotificationsInfo } from "../lib/ipc/notifications";
import { Button } from "./primitives";
import { CardTitle } from "./CardTitle";
import { saveOptimistic } from "../lib/optimistic";
import { CheckRow, Disclosure, PickRow, Picker, type ControlIcon } from "./controls";
import { IconGaugeLow, IconProfiles, IconStateQuota, IconStateStuck, IconUsage } from "./icons";
import { IconBroom, IconComputer, IconSnooze } from "./icons-actions";
import { IconAsk, IconDone } from "./icons-menu";
import { IconRestart } from "./icons-settings";
import { IconEye } from "./watches/watch-icons";
import { THIS_MACHINE } from "../lib/machine-words";
import { IconSparkle } from "./bot/bot-icons";
import { clocksWhole, hourWords } from "../lib/time-words";

const HOURS = Array.from({ length: 24 }, (_, hour) => hour);
/** AJ-E2904: the choices, as the backend accepts them. */
const WAITS = [0, 2, 5, 10, 15, 30];
const LEVELS = [50, 70, 80, 90, 95, 99];
const waitLabel = (minutes: number) => (minutes === 0 ? "Right away" : `${minutes} minutes`);

/** Each kind, as the switch says it, what it means, and the end of
 * "You'll get a notification when …". */
/** AJ-E1558 (D-126): each kind's icon, its row's chip. */
const KIND_ICONS: Record<keyof SystemNotificationsInfo, ControlIcon> = {
  waiting: IconAsk,
  stuck: IconStateStuck,
  limit: IconStateQuota,
  finished: IconDone,
  left_behind: IconBroom,
  quota: IconGaugeLow,
  crash: IconRestart,
  reset: IconUsage,
  this_mac: IconComputer,
  watch: IconEye,
  digest: IconSparkle,
};

const KINDS: { id: keyof SystemNotificationsInfo; label: string; hint: string; when: string }[] = [
  { id: "waiting", label: "A session waits for you", hint: "It asked a question or wants your approval.", when: "a session waits for you" },
  { id: "stuck", label: "A session looks stuck", hint: "No output for a while, with its work unfinished.", when: "a session looks stuck" },
  { id: "limit", label: "A session hits its usage limit", hint: "Its account ran out until the limit resets.", when: "a session hits its usage limit" },
  { id: "finished", label: "A session finishes", hint: "It ended on its own, not stopped by you.", when: "a session finishes" },
  { id: "left_behind", label: "A session leaves something running", hint: "It ended and left processes running, such as a dev server. Once per session.", when: "a session leaves something running" },
  // AJ-E2501: what AI Juggler notices itself.
  { id: "quota", label: "An account is almost out of room", hint: "Its 5-hour or weekly window is nearly used up. Once until it resets.", when: "an account is almost out of room" },
  // AJ-E3615 (D-117): a session that broke (L3) reaches you under this switch too.
  { id: "crash", label: "A session crashes or stops with an error", hint: "It stopped with an error, or crashed and AI Juggler started it again.", when: "a session crashes or stops with an error" },
  { id: "reset", label: "An account has room again", hint: "Its window reset after it was almost out.", when: "an account has room again" },
  { id: "this_mac", label: `${THIS_MACHINE} is getting tight`, hint: `Memory, disk or heat near its limit, as ${THIS_MACHINE} shows it.`, when: `${THIS_MACHINE} gets tight` },
  // AJ-E3817: on by default; the user asked for each watch when they set it.
  { id: "watch", label: "Watches and reminders", hint: "A watch you set was met, or a reminder came due. Quiet hours hold a watch unless it is set to tell you even then; a reminder comes at the time you picked.", when: "a watch you set is met or a reminder comes due" },
  // AJ-E3712: off by default, like every other kind.
  { id: "digest", label: "The digest", hint: "A notification when Home's digest is ready. Finished sessions are told in it, not one each.", when: "a digest is ready" },
];

/** A card's heading: the section-title style (design review 31). */
const HEADING = "text-section font-semibold text-ink";

/** The fold's line: the quiet hours and who's in the digest, as set. */
export function moreWords(prefs: Pick<NotificationPrefsInfo, "quiet_start" | "quiet_end" | "digest_muted_accounts">, accounts: readonly { id: string }[]): string {
  const quiet = prefs.quiet_start === prefs.quiet_end ? "no quiet hours" : clocksWhole(`quiet hours ${hourWords(prefs.quiet_start)}–${hourWords(prefs.quiet_end)}`);
  if (accounts.length === 0) return quiet;
  const out = accounts.filter((account) => prefs.digest_muted_accounts.includes(account.id)).length;
  const digest = out === 0 ? "all accounts" : out === 1 ? "1 account left out" : `${out} accounts left out`;
  return `${quiet}, ${digest}`;
}

/** AJ-E1510: which kinds may become a system notification. */
function SystemNotifications({ onStatus }: { onStatus: (status: string | null, error: string | null) => void }): JSX.Element | null {
  const [kinds, setKinds] = useState<SystemNotificationsInfo | null>(null);
  useEffect(() => {
    void notificationsGet().then(setKinds, (cause) => onStatus(null, errorText(cause)));
  }, [onStatus]);
  if (!kinds) return null;
  const save = (id: keyof SystemNotificationsInfo, on: boolean) => {
    const what = KINDS.find((entry) => entry.id === id)?.when ?? "";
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
  return (
    <fieldset className="flex flex-col gap-0.5" data-testid="system-notifications">
      <legend className={`mb-2 ${HEADING}`}>Notify me outside AI Juggler</legend>
      {KINDS.map((kind) => (
        <Fragment key={kind.id}>
          <SettingSwitch icon={KIND_ICONS[kind.id]} id={`notify-${kind.id}`} label={kind.label} hint={kind.hint} checked={kinds[kind.id]} onChange={(on) => save(kind.id, on)} />
          {/* AJ-E3816: the watches themselves live on their own page. */}
          {kind.id === "watch" && <ManageWatches />}
        </Fragment>
      ))}
      <span className="text-label leading-relaxed text-muted">
        Each shows once, never while AI Juggler is in front, and clicking it opens that session. Several within a
        minute come as one notification that names them. The system may ask
        once whether AI Juggler can notify you; if none appear, allow it in System Settings › Notifications.
      </span>
    </fieldset>
  );
}

/** The link under "Watches you set": the Watches page, with its count. */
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
    <button type="button" onClick={() => openWatches()} className="-mt-1 mb-1 ml-[54px] inline-flex w-fit items-center gap-1 rounded text-meta font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" data-testid="settings-manage-watches">
      {n ? DOORS.manage(n) : DOORS.manage(0).replace(/ · 0$/, "")}
      <span aria-hidden="true">›</span>
    </button>
  );
}

/** AJ-E3712 R7: the agent digest's own switch (on unless turned off):
 * off, Home gets no digest item and the digest no notification. */
const DIGEST_ON_KEY = "digest.on";

function AgentDigest({ onStatus }: { onStatus: (status: string | null, error: string | null) => void }): JSX.Element | null {
  const [on, setOn] = useState<boolean | null>(null);
  useEffect(() => {
    void appSettingGet(DIGEST_ON_KEY).then((stored) => setOn(stored !== "false"), () => setOn(true));
  }, []);
  if (on === null) return null;
  return (
    <fieldset className="flex flex-col gap-1.5" data-testid="agent-digest">
      <legend className={`mb-2 ${HEADING}`}>Agent digest</legend>
      <SettingSwitch icon={IconSparkle}
        id="agent-digest-on"
        label="Write a digest of what your agents did"
        hint="On Home, every 15 to 30 minutes while agents work, and a minute after one finishes or needs you: a line per agent, what needs you first. Made on this computer from what AI Juggler records; nothing leaves it."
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
      />
    </fieldset>
  );
}

/** AJ-E2904: when a wait becomes news, the two warnings for an account
 * running out, and Send test. */
function WhenToTell({
  prefs,
  save,
  onStatus,
}: {
  prefs: NotificationPrefsInfo;
  save: (next: NotificationPrefsInfo, done: string) => void;
  onStatus: (status: string | null, error: string | null) => void;
}): JSX.Element {
  const [sent, setSent] = useState<string | null>(null);
  const sendTest = () => {
    setSent(null);
    notificationsSendTest().then(setSent, (cause: unknown) => onStatus(null, errorText(cause)));
  };
  const level = (pct: number) => ({ value: String(pct), label: `${pct} %` });
  return (
    <fieldset className="flex flex-col gap-1" data-testid="when-to-tell">
      <legend className={`mb-2 ${HEADING}`}>When to tell me</legend>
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
        <span className="w-full text-label text-muted">Needs you and the bell show a wait at once either way.</span>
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
        <span className="w-full text-label text-muted">Once each per 5-hour or weekly window. An estimate says "about".</span>
      </PickRow>
      <div className="flex flex-wrap items-center gap-2 px-3 pt-1">
        <Button size="sm" variant="secondary" onClick={sendTest} data-testid="notify-send-test">
          Send test
        </Button>
        {sent && (
          <span className="text-label text-ink-2" role="status" data-testid="notify-test-sent">
            {sent}
          </span>
        )}
      </div>
    </fieldset>
  );
}

export function NotificationSettingsCard({ accounts }: { accounts: AccountInfo[] }): JSX.Element {
  const accountName = useAccountName();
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
  const quietOff = prefs !== null && prefs.quiet_start === prefs.quiet_end;
  const quietWords = (start: number, end: number) => clocksWhole(`Quiet from ${hourWords(start)} to ${hourWords(end)}: the digest and notifications wait.`);
  return (
    <div className="flex flex-col gap-3" data-testid="settings-notifications">
      <div className="px-1">
        <CardTitle>Notifications</CardTitle>
        <p className="mt-0.5 text-meta text-ink-2">
          In AI Juggler, alerts you can act on, such as an account about to run out or a session waiting to resume,
          show once each time; everything else waits for an hourly digest. Outside it, the system shows only what you
          choose below.
        </p>
      </div>
      <Card className="flex flex-col gap-3 p-5">
        <SystemNotifications onStatus={onStatus} />
      </Card>
      {prefs && (
        <Card className="flex flex-col gap-3 p-5">
          <WhenToTell prefs={prefs} save={save} onStatus={onStatus} />
        </Card>
      )}
      {prefs && (
        <Card className="p-5">
          <Disclosure
            testId="notifications-more"
            summaryClassName="text-body"
            summary={
              <span>
                <span className="font-semibold text-ink">More:</span> <span className="text-ink-2">{moreWords(prefs, accounts)}</span>
              </span>
            }
          >
            <div className="mt-3 flex flex-col gap-4 border-t border-hairline pt-4">
              <fieldset className="flex flex-col" data-testid="quiet-hours">
                <legend className={`mb-2 w-full ${HEADING}`}>Quiet hours</legend>
                <PickRow icon={IconSnooze} on={!quietOff}>
                <div className="flex items-center gap-1.5">
                  <span className="text-muted">From</span>
                  <Picker choice
                    size="sm"
                    ariaLabel="Quiet hours from"
                    value={String(prefs.quiet_start)}
                    onChange={(value) => {
                      const start = Number.parseInt(value, 10);
                      save({ ...prefs, quiet_start: start }, quietWords(start, prefs.quiet_end));
                    }}
                    testId="quiet-start"
                    options={HOURS.map((hour) => ({ value: String(hour), label: hourWords(hour) }))}
                  />
                </div>
                <div className="flex items-center gap-1.5">
                  <span className="text-muted">to</span>
                  <Picker choice
                    size="sm"
                    ariaLabel="Quiet hours to"
                    value={String(prefs.quiet_end)}
                    onChange={(value) => {
                      const end = Number.parseInt(value, 10);
                      save({ ...prefs, quiet_end: end }, quietWords(prefs.quiet_start, end));
                    }}
                    testId="quiet-end"
                    options={HOURS.map((hour) => ({ value: String(hour), label: hourWords(hour) }))}
                  />
                </div>
                <span className="w-full text-label text-muted">
                  {quietOff
                    ? "No quiet hours: the digest comes every hour, notifications any time."
                    : "The digest and notifications wait until the quiet hours end; nothing is dropped. The same hour twice means no quiet hours."}
                </span>
                </PickRow>
              </fieldset>
              <fieldset className="flex flex-col gap-0.5" data-testid="digest-accounts">
                <legend className={`mb-2 ${HEADING}`}>In the digest and notifications</legend>
                {accounts.length === 0 ? (
                  <NoAccounts />
                ) : (
                  accounts.map((account) => {
                    const muted = prefs.digest_muted_accounts.includes(account.id);
                    return (
                      <div key={account.id} data-testid="digest-account">
                        <CheckRow
                          icon={IconProfiles}
                          title={accountName(account)}
                          checked={!muted}
                          onChange={(on) =>
                            save(
                              {
                                ...prefs,
                                digest_muted_accounts: on ? prefs.digest_muted_accounts.filter((id) => id !== account.id) : [...prefs.digest_muted_accounts, account.id],
                              },
                              on
                                ? `${accountName(account)} is back in the digest and notifications.`
                                : `${accountName(account)} is left out of the digest and notifications.`,
                            )
                          }
                        />
                      </div>
                    );
                  })
                )}
              </fieldset>
              <AgentDigest onStatus={onStatus} />
            </div>
          </Disclosure>
        </Card>
      )}
      <Status status={status} error={error} />
    </div>
  );
}
