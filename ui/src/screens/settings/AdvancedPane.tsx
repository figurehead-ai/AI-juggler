/**
 * AJ-E2110 — Settings › Advanced: Cleanup (D-08), Data (storage,
 * retention, backup and restore), the local cache (ADR-0023), Diagnostics, Debug mode (AJ-E2912), Bot debug log (0.5.11), Figurehead & Cloud (the
 * optional Figurehead account, D-18) and what to do before uninstalling.
 */
import type { JSX } from "react";
import { BackupRestoreCard } from "../../components/BackupRestoreCard";
import { DiagnosticsCard } from "../../components/DiagnosticsCard";
import { FigureheadCloudCard } from "../../components/FigureheadCloudCard";
import { CleanupSettingsCard } from "../../components/SettingsSections";
import { StorageRetentionCard } from "../../components/StorageRetentionCard";
import { UninstallCard } from "../../components/UninstallCard";
import { useAccounts } from "./AccountsPane";
import { BotDebugLogSection } from "./BotDebugLogSection";
import { DebugModeSection } from "./DebugModeSection";
import { LocalCacheSection } from "./LocalCacheSection";
import { Pane, PaneSection } from "./parts";
import { ScheduledWorkSection } from "./ScheduledWorkSection";

export function AdvancedPane({ anchor }: { anchor?: string }): JSX.Element {
  const accounts = useAccounts();
  return (
    <Pane id="advanced" title="Advanced" anchor={anchor}>
      <PaneSection
        id="cleanup"
        title="Cleanup"
        footer="Programs a session leaves running after it ends, like dev servers. Nothing is stopped by itself unless you turn it on below."
        card
      >
        <CleanupSettingsCard accounts={accounts} />
      </PaneSection>
      <PaneSection id="data" title="Data: storage & retention" footer="AI Juggler's own records of each app's sessions. Nothing is removed by time: old ones go only when you review them and confirm." card>
        <StorageRetentionCard />
      </PaneSection>
      <PaneSection id="backup" title="Data: backup & restore" footer="A file of AI Juggler's settings and history, to keep or to restore on another computer.">
        <BackupRestoreCard />
      </PaneSection>
      <LocalCacheSection />
      <PaneSection id="diagnostics" title="Diagnostics" footer="You see every file before it's saved, and attach the zip to a report yourself.">
        <DiagnosticsCard />
      </PaneSection>
      <ScheduledWorkSection />
      <DebugModeSection />
      <BotDebugLogSection />
      <PaneSection
        id="account"
        title="Figurehead & Cloud"
        footer="Optional. Everything in AI Juggler works without it; each Cloud feature says what it sends."
        card
      >
        <FigureheadCloudCard />
      </PaneSection>
      <PaneSection id="uninstall" title="Before you uninstall" footer="What AI Juggler can take out of your tools' setups first, and what's left for you to remove." card>
        <UninstallCard />
      </PaneSection>
    </Pane>
  );
}
