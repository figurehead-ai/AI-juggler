/**
 * AJ-E3207 — the rare options behind one fold, its label saying what
 * they're set to now ("More options · Deep work · Opus · runs in its
 * terminal"), so nothing hides silently: the App's launch
 * settings when it has more than one, how it runs, which Mac (only with
 * paired Macs), a saved handover to start from, this Mac's room when it's
 * fine, and the expert setup. Only "Run without a terminal" is
 * remembered, for the App it was started on (AJ-E2312 item 5,
 * `useRuntimePick`); nothing else here is kept for next time.
 */
import type { JSX } from "react";
import { Disclosure, Picker, PickRow, RowList } from "../../components/controls";
import { Fact, FactPanel } from "../../components/FactPanel";
import { IconComputer, IconReplay } from "../../components/icons-actions";
import { ExpertSetup } from "../../components/ExpertSetup";
import { THIS_MACHINE } from "../../lib/machine-words";
import { MachineAdviceLine } from "../../components/MachineAdvice";
import { PackPicker, type PackChoice } from "../../components/OpenPack";
import { MachinePicker, type Where } from "../../components/RemoteLaunch";
import type { RuntimeChoice } from "../../components/RuntimePick";
import type { AccountInfo } from "../../types/generated/AccountInfo";
import type { LaunchRecipeInfo } from "../../types/generated/LaunchRecipeInfo";
import type { MachineAdviceInfo } from "../../lib/machine";
import { useSuggested } from "../../lib/suggested";
import { modelName } from "../../components/charts/colors";
import { IconPlay } from "../../components/icons-controls";

/** How it runs, as the fold's label says it: only when it differs from
 * the launch settings (inside, How it runs already says "As its launch
 * settings say"; the 0.4 design review, 51). */
export function runtimeWords(runtime: RuntimeChoice): string | null {
  if (runtime === "terminal") return "runs in its terminal";
  if (runtime === "driven") return "runs without a terminal";
  return null;
}

/** The fold's label: its current values, the ones worth saying. */
export function moreOptionsWords({ recipe, settingsCount, runtime, machine }: { recipe: LaunchRecipeInfo | null; settingsCount: number; runtime: RuntimeChoice; machine: string | null }): string {
  // The model as people say it ("Opus", not "opus"; the review, 71).
  const parts = [settingsCount > 1 ? recipe?.name : null, recipe?.model ? modelName(recipe.model) : null, runtimeWords(runtime), machine].filter(Boolean);
  // Walk N3: nothing set is a value too, said, not a "·" before nothing.
  return parts.length > 0 ? parts.join(" · ") : "the defaults";
}

export function MoreOptions({
  recipe,
  settings,
  onSettings,
  runtime,
  runtimeElement,
  where,
  pack,
  adviceOf,
  sessionName,
  folders,
  onManageLaunchSettings,
}: {
  recipe: LaunchRecipeInfo | null;
  /** The App's launch settings (one or more). */
  settings: readonly LaunchRecipeInfo[];
  onSettings: (recipeId: string) => void;
  runtime: RuntimeChoice;
  runtimeElement: JSX.Element;
  where: Where;
  pack: PackChoice;
  /** This Mac's room for a launch settings' session. */
  adviceOf: (recipeId: string) => MachineAdviceInfo | undefined;
  sessionName: (id: string) => string | null;
  folders: readonly AccountInfo[];
  onManageLaunchSettings?: () => void;
}): JSX.Element {
  const machine = where.machines.length > 0 ? "on this computer" : null;
  const suggested = useSuggested("launch_settings", settings.map((row) => row.id));
  const advice = recipe ? adviceOf(recipe.id) : undefined;
  // AJ-E3619 rank 14 (D-126 batch 2): the rare options as PickRows in
  // one RowList (FRM-1: one convention, the control at the end), this
  // Mac's room as a Fact on the summary panel, and Advanced moved out of
  // the fold beside it, so it is one fold, not one inside another (SEC-3).
  return (
    <>
      <Disclosure
        testId="new-session-more"
        className="mt-4"
        summary={
          <span className="flex min-w-0 flex-wrap items-baseline gap-x-1.5">
            <span className="font-medium text-ink">More options</span>
            <span className="text-muted" data-testid="new-session-more-values">
              · {moreOptionsWords({ recipe, settingsCount: settings.length, runtime, machine })}
            </span>
          </span>
        }
      >
        <div className="mt-3 flex flex-col gap-3">
          <RowList label="More options">
            {settings.length > 1 && recipe && (
              <PickRow icon={IconPlay} on testId="new-session-settings">
                <span aria-hidden="true">Launch settings</span>
                <Picker
                  ariaLabel="Launch settings"
                  groups={suggested}
                  size="sm"
                  value={recipe.id}
                  onChange={onSettings}
                  options={settings.map((row) => ({ value: row.id, label: row.name, hint: row.model ? modelName(row.model) : undefined, icon: IconPlay }))}
                />
              </PickRow>
            )}
            {runtimeElement}
            {where.machines.length > 0 && (
              <div className="px-3 py-2">
                <MachinePicker where={where} />
              </div>
            )}
            {!pack.opened && (
              <PickRow icon={IconReplay}>
                <PackPicker pack={pack} />
              </PickRow>
            )}
          </RowList>
          {advice?.verdict === "ok" && (
            <FactPanel label={THIS_MACHINE}>
              <Fact icon={IconComputer} label="Room" tone="done">
                <MachineAdviceLine advice={advice} nameOf={sessionName} bare />
              </Fact>
            </FactPanel>
          )}
        </div>
      </Disclosure>
      {recipe && (
        <div className="mt-3">
          <ExpertSetup
            provider={folders.find((entry) => entry.id === recipe.account_id)?.provider ?? recipe.provider}
            accounts={[{ id: recipe.account_id, label: recipe.account_label }]}
            surface="launch"
            onManageLaunchSettings={onManageLaunchSettings}
          />
        </div>
      )}
    </>
  );
}
