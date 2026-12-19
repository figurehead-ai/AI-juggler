import { useEffect, useId, useState, type JSX } from "react";
import { Button } from "./primitives";
import { Picker } from "./controls";
import { EnvOverlayEditor } from "./EnvOverlayEditor";
import { errorText } from "../lib/bridge";
import { expertReveal, expertSetupInfo } from "../lib/ipc/expert";
import { funnelExport } from "../lib/ipc/usage-stats";
import { launchRecipesList } from "../lib/ipc/launch";
import type { ExpertSetupInfo } from "../types/generated/ExpertSetupInfo";
import type { LaunchRecipeInfo } from "../types/generated/LaunchRecipeInfo";
import { funnelEvent } from "../lib/funnel";
import { launchSettingsName } from "../lib/account-words";
import { IconChevronDown, IconChevronRight } from "./icons-controls";
import { useSuggested } from "../lib/suggested";
import { Bone, ButtonBone, TextBone, TextLines } from "./skeleton";

/**
 * AJ-E309 Req.5: the [Expert setup…] hatch every flow exposes, labelled
 * "Advanced…" on screen (the 0.4 design review, 71) —
 * collapsed by default so the guided path stays simple, and complete
 * when opened: the raw state folder (read-only + Reveal in Finder),
 * the copyable shell line that reproduces the setup, the environment
 * overrides of the account's Launch settings, a way to manage Launch
 * settings, [Import from folder…] where the flow can import, and the
 * local onboarding-metrics export.
 *
 * Every path is resolved by the backend from AI Juggler's own state;
 * this component never sends a path anywhere.
 */
export function ExpertSetup({
  provider,
  accounts = [],
  surface,
  onImportFolder,
  onManageLaunchSettings,
  showMetricsExport = false,
}: {
  provider: string;
  /** The Account(s) this flow is about; empty before one exists. With
   * several (a set accept), the panel offers a picker. */
  accounts?: { id: string; label: string }[];
  /** Where the hatch lives (the `expert_opened{surface}` field). */
  surface: "launch" | "new-project" | "accounts";
  onImportFolder?: () => void;
  onManageLaunchSettings?: () => void;
  showMetricsExport?: boolean;
}): JSX.Element {
  const panelId = useId();
  const [open, setOpen] = useState(false);
  const [announced, setAnnounced] = useState(false);
  const [accountId, setAccountId] = useState<string | null>(accounts[0]?.id ?? null);
  const [recipes, setRecipes] = useState<LaunchRecipeInfo[]>([]);
  const [recipeId, setRecipeId] = useState<string | null>(null);
  const [info, setInfo] = useState<ExpertSetupInfo | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const [exported, setExported] = useState<string | null>(null);
  const [envRevision, setEnvRevision] = useState(0);

  // AJ-E3105: what's open now and most used first.
  const suggestedApps = useSuggested("folder", accounts.map((account) => account.id));
  const suggestedSettings = useSuggested("launch_settings", recipes.map((entry) => entry.id));
  // Keep the selected Account valid as the list changes.
  const accountKey = accounts.map((account) => account.id).join("|");
  useEffect(() => {
    if (accountId !== null && accounts.some((account) => account.id === accountId)) return;
    setAccountId(accounts[0]?.id ?? null);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [accountKey]);

  // The Account's Launch settings (the env editor's targets).
  useEffect(() => {
    if (!open || accountId === null) {
      setRecipes([]);
      setRecipeId(null);
      return;
    }
    let alive = true;
    void launchRecipesList()
      .then((rows) => {
        if (!alive) return;
        const mine = rows.filter((row) => row.account_id === accountId);
        setRecipes(mine);
        setRecipeId((current) =>
          current !== null && mine.some((row) => row.id === current) ? current : (mine[0]?.id ?? null),
        );
      })
      .catch(() => {
        if (alive) setRecipes([]);
      });
    return () => {
      alive = false;
    };
  }, [open, accountId]);

  useEffect(() => {
    if (!open) return;
    let alive = true;
    setError(null);
    void expertSetupInfo(provider, accountId, accountId !== null ? recipeId : null)
      .then((next) => {
        if (alive) setInfo(next);
      })
      .catch((cause) => {
        if (alive) setError(errorText(cause));
      });
    return () => {
      alive = false;
    };
  }, [open, provider, accountId, recipeId, envRevision]);

  const toggle = () => {
    setOpen((current) => !current);
    if (!announced) {
      setAnnounced(true);
      funnelEvent("expert_opened", { surface });
    }
  };

  const exportMetrics = async () => {
    const markdown = await funnelExport().catch(() => null);
    if (markdown === null) return;
    const blob = new Blob([markdown], { type: "text/markdown" });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = `ai-juggler-onboarding-funnel-${new Date().toISOString().slice(0, 10)}.md`;
    anchor.click();
    URL.revokeObjectURL(url);
    setExported("Saved the local report — it never leaves this computer unless you share it.");
  };

  const recipe = recipes.find((entry) => entry.id === recipeId) ?? null;

  return (
    <div className="flex flex-col" data-testid="expert-setup">
      <button
        type="button"
        aria-expanded={open}
        aria-controls={panelId}
        onClick={toggle}
        className="flex items-center gap-1 self-start rounded text-label text-muted underline-offset-2 outline-none hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60"
        data-testid="expert-hatch"
      >
        {open ? <IconChevronDown width={12} height={12} strokeWidth={2} aria-hidden="true" /> : <IconChevronRight width={12} height={12} strokeWidth={2} aria-hidden="true" />}
        {/* Plain words, not "Expert setup…" (the 0.4 design review, 71). */}
        Advanced…
      </button>
      {open && (
        <div
          id={panelId}
          className="mt-2 flex flex-col gap-3 rounded-xl border border-hairline bg-canvas px-4 py-3 text-label"
          data-testid="expert-panel"
        >
          {error && (
            <p className="text-danger" role="alert">
              {error}
            </p>
          )}
          {accounts.length > 1 && (
            <div className="flex items-center gap-2 text-muted">
              <span aria-hidden="true">App</span>
              <Picker
                ariaLabel="App"
                size="sm"
                value={accountId ?? ""}
                onChange={(next) => setAccountId(next)}
                groups={suggestedApps}
                options={accounts.map((account) => ({ value: account.id, label: account.label }))}
                testId="expert-account"
              />
            </div>
          )}
          {info === null && error === null && (
            // The state folder's field, its note and its button as they land.
            <div className="flex flex-col gap-1.5" aria-busy="true" data-testid="expert-loading">
              <span className="sr-only">Loading the state folder</span>
              <span aria-hidden="true" className="flex flex-col gap-1">
                <TextBone size="body" width="w-36" />
                <Bone className="h-7 w-full rounded-lg" />
              </span>
              <TextLines lines={2} size="meta" />
              <ButtonBone width="w-32" />
            </div>
          )}
          {info !== null && (
            <>
              <div className="flex flex-col gap-1.5">
                <label className="flex flex-col gap-1">
                  <span className="font-medium text-ink">State folder (read-only)</span>
                  <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
                    readOnly
                    value={info.state_dir}
                    onFocus={(event) => event.currentTarget.select()}
                    className="w-full rounded-lg border border-hairline bg-surface px-2 py-1 font-mono text-label text-ink outline-none focus:border-accent/50"
                    data-testid="expert-state-dir"
                  />
                </label>
                <p className="leading-relaxed text-ink-2">
                  {info.note}
                  {!info.exists && " It doesn't exist yet."}
                </p>
                <Button
                  size="sm"
                  variant="secondary"
                  className="self-start"
                  onClick={() =>
                    void expertReveal(provider, accountId).catch((cause) =>
                      setError(errorText(cause)),
                    )
                  }
                  data-testid="expert-reveal"
                >
                  Reveal in Finder
                </Button>
              </div>

              <div className="flex flex-col gap-1.5">
                <span className="font-medium text-ink">Reproduce in your shell</span>
                {info.shell_snippet !== null ? (
                  <>
                    <code
                      className="block break-words rounded-lg border border-hairline bg-surface px-2.5 py-2 font-mono text-label leading-relaxed text-ink"
                      data-testid="expert-snippet"
                    >
                      {info.shell_snippet}
                    </code>
                    <Button
                      size="sm"
                      variant="secondary"
                      className="self-start"
                      onClick={async () => {
                        await navigator.clipboard?.writeText(info.shell_snippet ?? "").catch(() => null);
                        setCopied(true);
                        window.setTimeout(() => setCopied(false), 1500);
                      }}
                      data-testid="expert-copy-snippet"
                    >
                      {copied ? "Copied" : "Copy shell line"}
                    </Button>
                  </>
                ) : (
                  <p className="leading-relaxed text-ink-2" data-testid="expert-snippet-pending">
                    The shell line appears once the app exists — it points the tool's CLI at
                    that app's own folder.
                  </p>
                )}
              </div>

              <div className="flex flex-col gap-1.5">
                <span className="font-medium text-ink">Environment overrides</span>
                {accountId !== null && recipe !== null ? (
                  <>
                    {recipes.length > 1 && (
                      <div className="flex items-center gap-2 text-muted">
                        <span aria-hidden="true">Launch settings</span>
                        <Picker
                          ariaLabel="Launch settings"
                          size="sm"
                          value={recipe.id}
                          onChange={(next) => setRecipeId(next)}
                          groups={suggestedSettings}
                          options={recipes.map((entry) => ({ value: entry.id, label: launchSettingsName(entry.name) }))}
                        />
                      </div>
                    )}
                    <p className="leading-relaxed text-ink-2">
                      Extra variables set when{" "}
                      {launchSettingsName(recipe.name) === "Default" ? "the default Launch settings" : `“${recipe.name}”`}{" "}
                      start a session.
                    </p>
                    <EnvOverlayEditor
                      recipeId={recipe.id}
                      protectedKeys={info.protected_env_keys}
                      onSaved={() => setEnvRevision((revision) => revision + 1)}
                    />
                  </>
                ) : accountId !== null ? (
                  <p className="leading-relaxed text-ink-2" data-testid="expert-env-pending">
                    This app has no Launch settings yet — add some in Accounts and their
                    overrides edit here.
                  </p>
                ) : (
                  <p className="leading-relaxed text-ink-2" data-testid="expert-env-pending">
                    Overrides belong to an app's Launch settings — edit them here once the
                    app exists, or anytime in Accounts.
                  </p>
                )}
                {onManageLaunchSettings && (
                  <Button
                    size="sm"
                    variant="secondary"
                    className="self-start"
                    onClick={onManageLaunchSettings}
                    data-testid="expert-manage-launch-settings"
                  >
                    Manage Launch settings →
                  </Button>
                )}
              </div>

              {onImportFolder && (
                <div className="flex flex-col gap-1.5">
                  <span className="font-medium text-ink">Import a specific folder</span>
                  <Button
                    size="sm"
                    variant="secondary"
                    className="self-start"
                    onClick={onImportFolder}
                    data-testid="expert-import-folder"
                  >
                    Import from folder…
                  </Button>
                </div>
              )}

              {showMetricsExport && (
                <div className="flex flex-col gap-1.5">
                  <span className="font-medium text-ink">Onboarding metrics</span>
                  <p className="leading-relaxed text-ink-2">
                    Counts of setup steps, stored only on this computer — never paths, names, or
                    credentials.
                  </p>
                  <Button
                    size="sm"
                    variant="secondary"
                    className="self-start"
                    onClick={() => void exportMetrics()}
                    data-testid="expert-export-metrics"
                  >
                    Export report…
                  </Button>
                  {exported && (
                    <span className="text-muted" role="status">
                      {exported}
                    </span>
                  )}
                </div>
              )}
            </>
          )}
        </div>
      )}
    </div>
  );
}
