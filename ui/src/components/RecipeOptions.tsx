/**
 * One launch setting's options, behind its "Options" disclosure: whether
 * its crashed sessions are restarted (AJ-E1509; its own choice, or as in
 * Settings › Sessions), and its environment overrides.
 */
import { useEffect, useState, type JSX } from "react";
import { EnvOverlayEditor } from "./EnvOverlayEditor";
import { Disclosure, Picker } from "./controls";
import { errorText } from "../lib/bridge";
import { expertSetupInfo } from "../lib/ipc/expert";
import type { LaunchRecipeInfo } from "../types/generated/LaunchRecipeInfo";
import { sessionsRestartChoiceSet } from "../lib/ipc/sessions";
import { Bone } from "./skeleton";

type Choice = "settings" | "restart" | "stay";

const choiceOf = (restart: boolean | null): Choice => (restart === null ? "settings" : restart ? "restart" : "stay");

/** AJ-E1509: what happens when one of its sessions crashes. */
function RestartChoice({ recipe }: { recipe: LaunchRecipeInfo }): JSX.Element {
  const [choice, setChoice] = useState<Choice>(choiceOf(recipe.restart_on_crash));
  const [error, setError] = useState<string | null>(null);
  return (
    // AJ-E3619 (D-126 batch 1, rank 8): its label above (FRM-1), one
    // line of help under it, saved at once as before.
    <div className="flex flex-col gap-1.5" data-testid="recipe-restart">
      <span aria-hidden="true" className="text-meta font-medium text-ink">
        If a session crashes
      </span>
      <span className="text-meta text-muted">Takes effect at once. As in Settings uses Settings › Sessions.</span>
      <span className="flex">
      <Picker choice
        ariaLabel="If a session crashes"
        value={choice}
        testId="recipe-restart-choice"
        onChange={(next) => {
          const before = choice;
          setChoice(next);
          setError(null);
          void sessionsRestartChoiceSet(recipe.id, next === "settings" ? null : next === "restart").catch((cause) => {
            setChoice(before);
            setError(errorText(cause));
          });
        }}
        options={[
          { value: "settings", label: "As in Settings" },
          { value: "restart", label: "Restart it" },
          { value: "stay", label: "Leave it ended" },
        ]}
      />
      </span>
      {error && (
        <span className="text-label text-danger" role="alert">
          {error}
        </span>
      )}
    </div>
  );
}

/** The env-override editor for one Launch settings, with the
 * Provider's protected (isolation) keys fetched from the backend —
 * never a hard-coded Provider list in the UI. */
function RecipeEnvEditor({ provider, accountId, recipeId }: { provider: string; accountId: string; recipeId: string }) {
  const [protectedKeys, setProtectedKeys] = useState<string[] | null>(null);
  useEffect(() => {
    let alive = true;
    void expertSetupInfo(provider, accountId)
      .then((info) => {
        if (alive) setProtectedKeys(info.protected_env_keys);
      })
      .catch(() => {
        // The backend still refuses protected keys on Save.
        if (alive) setProtectedKeys([]);
      });
    return () => {
      alive = false;
    };
  }, [provider, accountId]);
  if (protectedKeys === null) {
    return (
      <div className="flex flex-col gap-2" aria-busy="true" data-testid="recipe-env-loading">
        <span className="sr-only">Loading environment overrides</span>
        {[0, 1].map((row) => (
          <span key={row} aria-hidden="true" className="flex items-center gap-2">
            <Bone className="h-8 w-40 shrink-0 rounded-lg" />
            <Bone className="h-8 flex-1 rounded-lg" />
          </span>
        ))}
      </div>
    );
  }
  return <EnvOverlayEditor recipeId={recipeId} protectedKeys={protectedKeys} />;
}

export function RecipeOptions({ provider, accountId, recipe }: { provider: string; accountId: string; recipe: LaunchRecipeInfo }): JSX.Element {
  return (
    <div className="flex flex-col gap-4">
      <RestartChoice recipe={recipe} />
      {/* AJ-E3619: the variables behind one fold that says how many. */}
      <Disclosure tone="heading" testId="recipe-env-fold" summary={<>Environment variables <span className="font-normal text-muted">· extra variables set when it starts</span></>}>
        <div className="mt-2.5 pl-5">
          <RecipeEnvEditor provider={provider} accountId={accountId} recipeId={recipe.id} />
        </div>
      </Disclosure>
    </div>
  );
}
