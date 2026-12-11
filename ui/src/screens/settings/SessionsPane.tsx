/**
 * AJ-E2110 — Settings › Sessions: when a quiet session looks stuck, how
 * its terminal reads, and what keeps work going (AJ-E1505, AJ-E1509).
 * One card owns these prefs, so no part saves over another's.
 */
import type { JSX } from "react";
import { SessionsSettingsCard } from "../../components/SessionsSettings";
import { Pane, PaneSection } from "./parts";

export function SessionsPane({ anchor }: { anchor?: string }): JSX.Element {
  return (
    <Pane id="sessions" title="Sessions" anchor={anchor}>
      <PaneSection
        id="sessions"
        title="Sessions"
        footer="Stuck after and keeping this computer awake count every session. The terminal and Restart sessions that crash apply to sessions opened with Open or New session. Reopening AI Juggler and opening it at login cover the whole app."
        card
      >
        <SessionsSettingsCard />
      </PaneSection>
    </Pane>
  );
}
