/**
 * D-196 (bot-briefings §6) — Settings › AI › Bot reports: the one switch
 * for the progress note. On by default: before a report, Bot asks each
 * idle agent that worked in the window one fixed question, through the
 * session's own route, and the answer goes into the project's briefing.
 * The hint states the cost plainly: one short turn of that session's
 * account usage, skipped for an account near its limit.
 */
import { useEffect, useState, type JSX } from "react";
import { IconMessage } from "../../../components/icons-canvas";
import { appSettingGet, appSettingSet } from "../../../lib/ipc/settings";
import { PaneSection, SwitchRow } from "../parts";

/** The setting's key (`reports::notes::SETTING_KEY`); on unless "off". */
export const PROGRESS_NOTES_KEY = "report_progress_notes";

export const PROGRESS_NOTES = {
  section: "Bot reports",
  title: "Ask each agent for a progress note",
  hint:
    "Before a report, Bot asks each agent that worked in the window for a short progress note, and only when the agent is idle. " +
    "The question and the agent's answer are added to that session, and they use a little of that session's account usage (one short turn). " +
    "It's skipped for an account near its limit. " +
    "Turn this off and Bot writes from what the agents already said.",
  failed: "Couldn't save that. Try again.",
} as const;

export function BotReportsSection(): JSX.Element {
  const [on, setOn] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    void appSettingGet(PROGRESS_NOTES_KEY).then(
      (value) => setOn(value !== "off"),
      () => setOn(true),
    );
  }, []);
  return (
    <PaneSection id="bot-reports" title={PROGRESS_NOTES.section}>
      <SwitchRow
        icon={IconMessage}
        title={PROGRESS_NOTES.title}
        description={PROGRESS_NOTES.hint}
        checked={on ?? true}
        disabled={on === null}
        testId="report-progress-notes"
        note={error}
        noteTone="warning"
        onChange={(next) => {
          setOn(next);
          setError(null);
          void appSettingSet(PROGRESS_NOTES_KEY, next ? "on" : "off").catch(() => {
            setOn(!next);
            setError(PROGRESS_NOTES.failed);
          });
        }}
      />
    </PaneSection>
  );
}
