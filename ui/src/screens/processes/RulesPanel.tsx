/**
 * AJ-E2405 — automatic cleanup, shown where its work is: each account's
 * two rules (off by default; ADR-0010's tiers, unchanged), a Preview
 * before turning one on that says what it would tidy now (the sweep's own
 * rule, nothing stopped), and Pause for every account.
 */
import { useEffect, useState, type JSX } from "react";
import { Button } from "../../components/primitives";
import { RowChip, SwitchBox } from "../../components/controls";
import { Alert } from "../../components/Alert";
import { ToolLogo } from "../../components/ToolLogo";
import { IconBroom } from "../../components/icons-actions";
import { IconRestart } from "../../components/icons-settings";
import { knownFolderTool } from "../../lib/palette";
import { cleanupPauseSet, cleanupTiersSet } from "../../lib/ipc/cleanup";
import { processesDryRun, processesPolicy, type CleanupPolicyInfo, type RulePreviewInfo } from "../../lib/ipc/processes";
import { useFolderAppName, useTargetApp } from "../../lib/apps";
import { TIER_HELP } from "../../pages/account/Settings";


function Preview({ preview }: { preview: RulePreviewInfo }): JSX.Element {
  const later = preview.items.filter((item) => item.when !== "now");
  return (
    <div className="flex flex-col gap-1 rounded-lg bg-surface p-2.5" data-testid={`rule-preview-${preview.account_id}-${preview.tier}`} role="status">
      <p className="text-meta font-medium text-ink">{preview.words}</p>
      {later.length > 0 && (
        <ul className="flex flex-col gap-0.5">
          {later.map((item) => (
            <li key={item.pid} className="text-label text-muted">
              {item.name}: {item.when === "later" ? `later (${item.reason ?? "after its wait"})` : (item.reason ?? "never")}
            </li>
          ))}
        </ul>
      )}
      <p className="text-label text-muted">A preview: nothing was stopped.</p>
    </div>
  );
}

export function RulesPanel({ policy: seeded }: { policy?: CleanupPolicyInfo | null }): JSX.Element {
  const folderAppName = useFolderAppName();
  const appOf = useTargetApp();
  const [policy, setPolicy] = useState<CleanupPolicyInfo | null>(seeded ?? null);
  const [preview, setPreview] = useState<RulePreviewInfo | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    if (seeded) return;
    let alive = true;
    void processesPolicy().then(
      (next) => alive && setPolicy(next),
      (failure: unknown) => alive && setError(String(failure)),
    );
    return () => {
      alive = false;
    };
  }, [seeded]);

  const setTier = async (accountId: string, tier: 1 | 2, on: boolean) => {
    const account = policy?.accounts.find((a) => a.account_id === accountId);
    if (!account || !policy) return;
    const tier1 = tier === 1 ? on : account.tier1;
    const tier2 = tier === 2 ? on : account.tier2;
    await cleanupTiersSet(accountId, tier1, tier2);
    setPolicy({ ...policy, accounts: policy.accounts.map((a) => (a.account_id === accountId ? { ...a, tier1, tier2 } : a)) });
  };
  const pause = async () => {
    if (!policy) return;
    await cleanupPauseSet(!policy.paused);
    setPolicy({ ...policy, paused: !policy.paused });
  };

  // AJ-E3619 rank 19 (D-126 batch 3), on rank 7's rows (the same help
  // lines as an App's Settings): a Section head with its one line and
  // Pause all; each app a card led by its own logo (RC-2); its two
  // rules as switch rows with an icon chip and one line of what each does
  // (TGL-1, TGL-2); Preview a secondary button beside the switch; the
  // preview's result on the inset tone under its row. Paused is an info
  // Alert, held after a restart a needs-you one (ALR-1).
  return (
    <section aria-labelledby="rules-title" className="flex flex-col gap-3.5 rounded-card border border-frame bg-surface p-4" data-testid="cleanup-rules" data-kit="section">
      <div className="flex flex-wrap items-baseline gap-x-2.5 gap-y-0.5">
        <h3 id="rules-title" className="type-section">
          Automatic cleanup
        </h3>
        <p className="type-help min-w-0">Off unless you turn it on, per app. Only dev servers and watchers AI Juggler can verify, after their session ended.</p>
        {policy && (
          <Button size="sm" variant="ghost" className="ml-auto self-center" onClick={() => void pause()} data-testid="rules-pause">
            {policy.paused ? "Resume" : "Pause all"}
          </Button>
        )}
      </div>
      {policy?.paused && <Alert level="info" title="Paused for every app.">Nothing is tidied by itself until you resume.</Alert>}
      {policy?.suspended_until_ms && (
        <Alert level="needs-you" title="Held after a restart." data-level={2}>
          Confirm it in Settings › Advanced to start it again.
        </Alert>
      )}
      {error && <Alert level="broken" title="Couldn't read the rules.">{error}</Alert>}
      <ul className="grid gap-3" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(min(100%, 26rem), 1fr))" }}>
        {(policy?.accounts ?? []).map((account) => {
          const tool = knownFolderTool(account.account_id);
          const app = appOf({ folder: account.account_id, tool, label: account.label });
          return (
            <li key={account.account_id} className="flex flex-col gap-0.5 rounded-card bg-surface-2 p-1.5" data-testid={`rules-account-${account.account_id}`}>
              <span className="flex items-center gap-2.5 px-3 pb-1 pt-2">
                <ToolLogo tool={tool ?? ""} kind={tool && app.kind !== "desktop" ? "cli" : "desktop"} size={24} name={app.name} />
                <span className="text-body font-semibold text-ink">{folderAppName(account.account_id, account.label)}</span>
              </span>
              {([1, 2] as const).map((tier) => {
                const on = tier === 1 ? account.tier1 : account.tier2;
                const label = tier === 1 ? "Tidy left-behind dev servers" : "Also after a crash";
                const help = TIER_HELP[tier];
                const shown = preview?.account_id === account.account_id && preview.tier === tier;
                return (
                  <div key={tier} className="flex flex-col">
                    <div className="flex items-center gap-3 rounded-[10px] px-3 py-[9px]">
                      <RowChip icon={tier === 1 ? IconBroom : IconRestart} on={on} />
                      <span className="flex min-w-0 flex-1 flex-col">
                        <span className="text-body font-medium text-ink">{label}</span>
                        <span className="text-meta text-muted">{help}</span>
                      </span>
                      <Button
                        size="sm"
                        variant="secondary"
                        onClick={() => void (shown ? setPreview(null) : processesDryRun(account.account_id, tier).then(setPreview))}
                        aria-expanded={shown}
                        data-testid={`rules-preview-${account.account_id}-${tier}`}
                      >
                        {shown ? "Hide preview" : "Preview"}
                      </Button>
                      {/* The kit's one switch (TGL-1, AJ-E3610: was a button of its own). */}
                      <SwitchBox checked={on} aria-label={`${label} for ${folderAppName(account.account_id, account.label)}`} onChange={(event) => void setTier(account.account_id, tier, event.target.checked)} data-testid={`rules-switch-${account.account_id}-${tier}`} />
                    </div>
                    {shown && (
                      <div className="px-3 pb-2 pl-[54px]">
                        <Preview preview={preview} />
                      </div>
                    )}
                  </div>
                );
              })}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
