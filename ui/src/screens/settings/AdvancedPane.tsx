/**
 * AJ-E2110 — Settings › Advanced: Cleanup (D-08), Data (storage,
 * retention, backup and restore), the local cache (ADR-0023), Diagnostics, Debug mode (AJ-E2912), Figurehead & Cloud (the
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
        footer="What happens to processes left behind. Nothing is stopped by itself unless you turn that on."
        card
      >
        <CleanupSettingsCard accounts={accounts} />
      </PaneSection>
      <PaneSection id="data" title="Data: storage & retention" footer="How long AI Juggler keeps its own records on this computer." card>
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
