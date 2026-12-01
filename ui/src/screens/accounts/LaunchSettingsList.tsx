/**
 * A CLI App's launch settings: each set with its model, folder and
 * options, Launch, Delete (asks first, refused while one of its sessions
 * runs, AJ-E2907) and a new set. On the Accounts screen's profile row
 * (opened from its menu) and, since 0.4.1, as a CLI App page's own
 * "Launch settings" tab (AJ-E3204 R2).
 */
import { useState, type JSX } from "react";
import { Button } from "../../components/primitives";
import { RowChip } from "../../components/controls";
import { IconPlus } from "../../components/icons-actions";
import { ActionIcon } from "../../components/ActionIcon";
import { IconTerminal } from "../../components/icons";
import { ExpertSetup } from "../../components/ExpertSetup";
import { RecipeOptions } from "../../components/RecipeOptions";
import { modelName } from "../../components/charts/colors";
import { launchSettingsName } from "../../lib/account-words";
import { signedIn } from "../../lib/bridge";
import type { AccountInfo } from "../../types/generated/AccountInfo";
import type { LaunchRecipeInfo } from "../../types/generated/LaunchRecipeInfo";
import { DeleteLaunchSettingsModal } from "./DeleteLaunchSettings";

export interface LaunchSettingsProps {
  /** The App's folder (a CLI App's sign-in). */
  account: AccountInfo;
  /** Its launch settings. */
  recipes: LaunchRecipeInfo[];
  /** AJ-E2907 R3: AI Juggler's live sessions per set (Delete waits). */
  liveByRecipe?: Record<string, number>;
  onLaunch: (recipe: LaunchRecipeInfo) => void;
  onDeleteRecipe: (id: string) => Promise<void>;
  onNewRecipe: () => void;
  /** Its "Done", where it opens in place (the profile row). */
  onClose?: () => void;
  /** Which set's options are open, when the caller keeps it. */
  envFor?: string | null;
  setEnvFor?: (id: string | null) => void;
}

/** A folder, short: home as ~, the middle folded ("~/…/studio-main"); the full path is on hover. */
function shortPath(path: string): string {
  const home = path.replace(/^\/Users\/[^/]+/, "~");
  const parts = home.split("/").filter(Boolean);
  if (parts.length <= 3) return home;
  return `${parts[0] === "~" ? "~" : `/${parts[0]}`}/…/${parts[parts.length - 1]}`;
}

/** AJ-E2907 R3: why Delete is off while sessions started with them run
 * (deep/11 §10, D-10's words), or null. */
export function liveWords(live: number): string | null {
  if (live === 0) return null;
  return `${live === 1 ? "1 live session uses" : `${live} live sessions use`} these launch settings — stop ${live === 1 ? "it" : "them"} first.`;
}

/** A profile's launch settings: each with its model, folder and options,
 * Launch, and a new set. Where it sits is its host's: the profile row
 * sets it in from the row's edges, a CLI App page's tab puts it on the
 * page's column (the 0.4.6 RC walk A8: a negative margin there undoing
 * this one's made the page scroll sideways). */
export function LaunchSettingsList(props: LaunchSettingsProps): JSX.Element {
  // D-60: deleting asks first (one click used to delete them and their sessions).
  const [deleting, setDeleting] = useState<LaunchRecipeInfo | null>(null);
  const [ownEnvFor, setOwnEnvFor] = useState<string | null>(null);
  const { account, recipes } = props;
  const envFor = props.setEnvFor ? (props.envFor ?? null) : ownEnvFor;
  const setEnvFor = props.setEnvFor ?? setOwnEnvFor;
  // AJ-E3619 (D-126 batch 1, rank 8): a heading with its one line and
  // its action; each set a row (icon chip, name, "model · folder", Edit
  // and Launch); the set being edited opens under its row as a form with
  // labels above (FRM-1), its variables behind a fold, and its foot: the
  // destructive Delete on the left, the one Save on the right.
  return (
    <div className="flex flex-col gap-1 rounded-xl bg-surface-2/40 p-1.5" data-testid="profile-launch-settings">
      <div className="flex flex-wrap items-baseline gap-x-2.5 gap-y-1 px-3 pb-1 pt-2">
        <h4 className="text-body font-semibold text-ink">Launch settings</h4>
        <p className="type-help">Used when this app starts</p>
        <span className="ml-auto flex items-center gap-1 self-center">
          <Button size="sm" variant="ghost" onClick={props.onNewRecipe}>
            <IconPlus width={14} height={14} />
            New settings set
          </Button>
          {props.onClose && (
            <Button size="sm" variant="ghost" onClick={props.onClose} title="Close launch settings">
              Done
            </Button>
          )}
        </span>
      </div>
      {recipes.length === 0 ? (
        <div className="px-3 py-3 text-meta text-muted">No launch settings yet — the default applies when you start.</div>
      ) : (
        recipes.map((recipe) => {
          const open = envFor === recipe.id;
          const live = props.liveByRecipe?.[recipe.id] ?? 0;
          return (
            <div key={recipe.id} className={"flex flex-col rounded-[10px] " + (open ? "bg-surface" : "")}>
              <div className="flex min-w-0 items-center gap-3 rounded-[10px] px-3 py-[9px]">
                <RowChip icon={IconTerminal} on={open} />
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="text-body font-medium text-ink">{launchSettingsName(recipe.name)}</span>
                  <span className="truncate text-meta text-muted" title={recipe.default_cwd ?? undefined}>
                    {/* The model as people say it ("Opus"; the 0.4 review, 71). */}
                    {recipe.model ? modelName(recipe.model) : "Default model"}
                    {recipe.default_cwd ? ` · ${shortPath(recipe.default_cwd)}` : " · starts in the folder you pick"}
                  </span>
                </span>
                <Button size="sm" variant="ghost" aria-expanded={open} onClick={() => setEnvFor(open ? null : recipe.id)} data-testid="recipe-env-toggle">
                  {open ? "Close" : "Edit"}
                </Button>
                {/* One filled button per view (principle 9): a list's own
                    actions are secondary beside the page's primary. */}
                <Button size="sm" variant="secondary" disabled={!signedIn(account.login_state)} onClick={() => props.onLaunch(recipe)}>
                  <IconTerminal width={13} height={13} />
                  Launch
                </Button>
              </div>
              {open && (
                <div className="flex flex-col gap-4 px-3 pb-3 pl-[54px] pt-1">
                  <RecipeOptions provider={account.provider} accountId={account.id} recipe={recipe} />
                  <div className="flex items-center border-t border-divider pt-3">
                    <Button
                      size="sm"
                      variant="ghost"
                      className="text-danger"
                      title={liveWords(live) ?? undefined}
                      aria-label={`Delete these settings (${launchSettingsName(recipe.name)})…`}
                      disabled={live > 0}
                      onClick={() => setDeleting(recipe)}
                      data-testid="recipe-delete"
                    >
                      <ActionIcon name="delete" size={13} />
                      Delete these settings…
                    </Button>
                    {/* BTN-5: why Delete waits, said beside it. */}
                    {live > 0 && <span className="ml-2 text-meta text-muted">{liveWords(live)}</span>}
                  </div>
                </div>
              )}
            </div>
          );
        })
      )}
      <div className="px-3 pb-2 pt-2">
        <ExpertSetup provider={account.provider} accounts={[{ id: account.id, label: account.label }]} surface="accounts" showMetricsExport />
      </div>
      {deleting && <DeleteLaunchSettingsModal recipe={deleting} onClose={() => setDeleting(null)} onDelete={props.onDeleteRecipe} />}
    </div>
  );
}
