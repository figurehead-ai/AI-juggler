/**
 * 0.5.9 (D-197, the maintainer's "open it only when you're away"):
 * whether a closed Claude app profile may be opened briefly while the user
 * is away, so its usage stays fresh. On by default; the hint says what
 * "on" does. One switch, in Settings › Accounts › Usage readings and in
 * Bot's setup walk's Keep running step (AJ-E3871), never a copy.
 *
 * AJ-E3876 (D-127 amended, 0.5.10): when it can't act on this computer it
 * is drawn the same, disabled, with the reason in plain words and the
 * step that clears it: none of the user's apps is a Claude app profile
 * (Add apps opens Settings › Desktop apps › Add apps), or Keep alive keeps
 * every one open, so each reads its own usage and none is closed to open.
 * The backend says which, by the rule the launch itself picks a profile
 * with (`quota::app_launch::blocked`).
 *
 * Usability (PAT-USE), for the disabled state:
 * (1) Anyone who reads Settings › Accounts or Bot's setup walk and has no
 * Claude app profile, or keeps every one alive.
 * (2) The same row, greyed, and one line under it saying why and, when
 * there is one, the step (Add apps). No new term.
 * (3) A switch that can do nothing no longer reads as a choice.
 * (4) While its value or reason loads it stays disabled with no line; a
 * reason that can't be read leaves it usable, as before.
 * (5) None: reading the user's own apps asks the system nothing (PAT-OSP).
 * (6) The switch keeps its stored value, so adding a profile later finds
 * it as the user left it.
 */
import { useEffect, useState, type JSX } from "react";
import { RowNote, SwitchRow } from "./parts";
import { IconGauge } from "../../components/bot/bot-icons";
import { appSettingGet, appSettingSet } from "../../lib/ipc/settings";
import { appLaunchBlock } from "../../lib/ipc/probe";
import type { AppLaunchBlock } from "../../types/generated/AppLaunchBlock";

export const APP_LAUNCH_KEY = "limits_app_launch";

/** Why it can't act, in plain words, and the step that clears it. */
export const BLOCK_WORDS: Record<AppLaunchBlock, { why: string; fix?: { label: string; section: string } }> = {
  no_profile: { why: "Nothing to open yet: none of your apps is a Claude app profile.", fix: { label: "Add apps", section: "found" } },
  all_kept_alive: { why: "Nothing to open: Keep alive keeps each of your Claude app profiles open, and an open profile reads its own usage." },
};

const openSection = (section: string) => window.dispatchEvent(new CustomEvent("aij:open-settings", { detail: { section } }));

function Reason({ block }: { block: AppLaunchBlock }): JSX.Element {
  const words = BLOCK_WORDS[block];
  return (
    <RowNote tone="note" testId="usage-app-launch-why">
      {words.why}
      {words.fix && (
        <>
          {" "}
          <button type="button" onClick={() => openSection(words.fix!.section)} className="rounded-md font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" data-testid="usage-app-launch-fix">
            {words.fix.label}
          </button>
        </>
      )}
    </RowNote>
  );
}

export function UsageReadingsSwitch(): JSX.Element {
  const [on, setOn] = useState<boolean | null>(null);
  // `undefined` while it's read; `null`: it can act.
  const [block, setBlock] = useState<AppLaunchBlock | null | undefined>(undefined);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    void appSettingGet(APP_LAUNCH_KEY).then(
      (value) => setOn(value !== "off"),
      () => setOn(true),
    );
    void appLaunchBlock().then(setBlock, () => setBlock(null));
  }, []);
  return (
    <SwitchRow
      icon={IconGauge}
      title="Open a closed Claude app profile to read its usage"
      description="When on, a closed Claude app profile may be opened while you're away (screen locked or idle 5 minutes), when AI Juggler can't read its usage another way. It's quit as soon as the usage arrives or you come back, normally within about 30 seconds, and an app you may have opened yourself is never closed."
      checked={on ?? true}
      disabled={on === null || block !== null}
      testId="usage-app-launch"
      note={error ?? (block ? <Reason block={block} /> : null)}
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
