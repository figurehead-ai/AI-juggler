/**
 * 0.5.9 (D-197, the maintainer's "open it only when you're away"):
 * whether a closed Claude app profile may be opened briefly while the user
 * is away, so its usage stays fresh. On by default; the hint says what
 * "on" does. One switch, in Settings › Accounts › Usage readings and in
 * Bot's setup walk's Keep running step (AJ-E3871), never a copy.
 */
import { useEffect, useState, type JSX } from "react";
import { SwitchRow } from "./parts";
import { IconGauge } from "../../components/bot/bot-icons";
import { appSettingGet, appSettingSet } from "../../lib/ipc/settings";

export const APP_LAUNCH_KEY = "limits_app_launch";

export function UsageReadingsSwitch(): JSX.Element {
  const [on, setOn] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    void appSettingGet(APP_LAUNCH_KEY).then(
      (value) => setOn(value !== "off"),
      () => setOn(true),
    );
  }, []);
  return (
    <SwitchRow
      icon={IconGauge}
      title="Open a closed Claude app profile to read its usage"
      description="When on, a closed Claude app profile may be opened for up to 30 seconds while you're away (screen locked or idle 5 minutes), when AI Juggler can't read its usage another way. It's quit as soon as the usage arrives."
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
  );
}
