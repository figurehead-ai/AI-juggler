/**
 * AJ-E1001 — the wrong-account guard's pause. Shown when a launch's
 * Account is signed in as someone other than it was first seen with:
 * expected vs detected in words (never colour alone), and only three
 * ways forward — switch to the Launch setting that IS that identity,
 * check again (after fixing the sign-in), or cancel. There is no
 * "continue anyway". One dialog serves every launch entry point (the
 * bridge's `launchSession` raises it). Keyboard: focus starts on the
 * first action, Tab stays inside, Esc cancels.
 */
import { useEffect, useMemo, useRef, useState, type JSX } from "react";
import { IDENTITY_MISMATCH_EVENT, type IdentityDecision, type IdentityMismatchRequest } from "../lib/ipc/launch";
import { launchSettingsName } from "../lib/account-words";
import { useCliRecipes, useTargetApp } from "../lib/apps";
import type { LaunchRecipeInfo } from "../types/generated/LaunchRecipeInfo";
import { Button } from "./primitives";
import { Alert } from "./Alert";
import { Fact, FactPanel } from "./FactPanel";
import { RadioCard, RadioCards } from "./controls";
import { RecommendedTag } from "./Pill";
import { LogoTile, ToolLogo } from "./ToolLogo";
import { IconProfiles } from "./icons";
import { IconKey } from "./icons-actions";
import { IconRestart } from "./icons-settings";
import { DialogFrame, DialogOverlay, TABBABLE, wrapTab } from "./DialogFrame";

const NO_RECIPES: readonly LaunchRecipeInfo[] = [];

export function IdentityMismatchDialog({ recipes = NO_RECIPES }: { recipes?: readonly LaunchRecipeInfo[] }): JSX.Element | null {
  const [request, setRequest] = useState<IdentityMismatchRequest | null>(null);
  const [choice, setChoice] = useState<string | null>(null);
  const dialogRef = useRef<HTMLDivElement | null>(null);
  // The 0.4.6 RC walks A8 and K4: each way out is a CLI start, so a CLI
  // App's launch settings only (`cliRecipes`; the alternatives name a
  // recipe, its folder is the app's launch settings'), each named by its
  // App (`targetApp`: your name for it, never "Claude Code CLI · Work Max").
  const appOf = useTargetApp();
  const folders = useMemo(
    () =>
      (request?.check.alternatives ?? []).map((alternative) => {
        const recipe = recipes.find((row) => row.id === alternative.recipe_id);
        return { ...alternative, account_id: recipe?.account_id ?? "", tool: recipe?.provider ?? request?.check.provider ?? null };
      }),
    [request, recipes],
  );
  const alternatives = useCliRecipes(folders) ?? [];

  useEffect(() => {
    const onRequest = (event: Event) => {
      const detail = (event as CustomEvent<IdentityMismatchRequest & { claimed?: boolean }>).detail;
      detail.claimed = true;
      setRequest(detail);
    };
    window.addEventListener(IDENTITY_MISMATCH_EVENT, onRequest);
    return () => window.removeEventListener(IDENTITY_MISMATCH_EVENT, onRequest);
  }, []);

  const decide = (decision: IdentityDecision) => {
    request?.resolve(decision);
    setRequest(null);
  };

  useEffect(() => {
    if (!request) return;
    const node = dialogRef.current;
    node?.querySelector<HTMLElement>("input:checked, button")?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        decide({ kind: "cancel" });
      }
      if (event.key === "Tab" && node) wrapTab(event, node, TABBABLE);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [request]);

  if (!request) return null;
  const { check } = request;
  const appName = appOf({ folder: check.account_id, tool: check.provider, label: check.account_label }).name;
  // AJ-E3619 rank 10 (D-126 batch 2): the need as one needs-you Alert at
  // the top of the body (ALR-2), the two sign-ins on the summary panel,
  // the ways forward as RadioCards with each App's logo (a fix-it card
  // last), and one primary that names the chosen outcome (BTN-1, BTN-2).
  // With no other App signed in as that account, there are no cards: the
  // one way left is stated, and Check again is the primary (RC-6).
  const picked = choice ?? alternatives[0]?.recipe_id ?? "recheck";
  const chosen = alternatives.find((row) => row.recipe_id === picked) ?? null;
  const chosenName = chosen ? appOf({ folder: chosen.account_id, tool: chosen.tool, label: chosen.account_label }).name : null;
  return (
    <DialogOverlay className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm">
      <DialogFrame
        frameRef={dialogRef}
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="identity-title"
        aria-describedby="identity-body"
        data-testid="identity-mismatch"
        size="M"
        className="w-full rounded-card border border-hairline bg-surface shadow-dialog"
        headerClassName="px-5 pt-5 pb-1"
        bodyClassName="flex flex-col gap-4 px-5 pt-3 pb-4"
        header={
          <div className="flex items-start gap-3">
            <ToolLogo tool={check.provider ?? ""} kind="cli" size={40} />
            <div className="flex min-w-0 flex-col">
              <h3 id="identity-title" className="type-section" data-level={2}>
                {appName} is signed in to another account
              </h3>
              <p className="type-help mt-0.5">Nothing has started. Pick how to go on.</p>
            </div>
          </div>
        }
        footerClassName="flex flex-wrap items-center justify-end gap-2 px-5 py-3"
        footer={
          <>
            <Button variant="ghost" onClick={() => decide({ kind: "cancel" })} data-testid="identity-cancel">
              Cancel
            </Button>
            {chosen ? (
              <Button variant="primary" onClick={() => decide({ kind: "switch", recipeId: chosen.recipe_id })} data-testid="identity-switch">
                Start on {chosenName}
              </Button>
            ) : (
              <Button variant="primary" onClick={() => decide({ kind: "recheck" })} data-testid="identity-recheck">
                Check again
              </Button>
            )}
          </>
        }
      >
        <div id="identity-body" className="flex flex-col gap-3">
          <Alert level="needs-you" title="Wrong account.">
            Work started now would be billed to {check.detected ?? "the account signed in"}, not the one {appName} was set up with.
          </Alert>
          <FactPanel label="The two sign-ins">
            <Fact icon={IconProfiles} label="Set up with">
              <span data-testid="identity-expected">{check.expected ?? "Not known"}</span>
            </Fact>
            <Fact icon={IconKey} label="Signed in as" tone="warn">
              <span data-testid="identity-detected" className="font-medium">
                {check.detected ?? "Not known"}
              </span>
            </Fact>
          </FactPanel>
        </div>
        {alternatives.length > 0 ? (
          <RadioCards label="How to go on" value={picked} onChange={setChoice}>
            {alternatives.map((alternative, index) => (
              <RadioCard
                key={alternative.recipe_id}
                value={alternative.recipe_id}
                logo={<ToolLogo tool={alternative.tool ?? check.provider ?? ""} kind="cli" size={40} />}
                title={`Use ${appOf({ folder: alternative.account_id, tool: alternative.tool, label: alternative.account_label }).name}`}
                sub={
                  <>
                    Launch settings: {launchSettingsName(alternative.recipe_name)} · signed in as <span className="whitespace-nowrap">{check.detected}</span>
                  </>
                }
              >
                {index === 0 && (
                  <span className="mt-1.5 flex">
                    <RecommendedTag />
                  </span>
                )}
              </RadioCard>
            ))}
            <RadioCard value="recheck" logo={<LogoTile icon={IconRestart} size={40} />} title="Fix the sign-in, then check again" sub={`Sign ${appName} back in to ${check.expected ?? "its account"} in its own terminal first.`} />
          </RadioCards>
        ) : (
          <p className="text-body text-ink-2">Sign {appName} back in to {check.expected ?? "its account"}, then check again.</p>
        )}
      </DialogFrame>
    </DialogOverlay>
  );
}
