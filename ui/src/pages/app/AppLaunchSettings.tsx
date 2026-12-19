/**
 * AJ-E3204 R2: a CLI App's page has its launch settings as a tab of its
 * own: the sets it starts with, each with its model, folder and options,
 * Launch (which opens the new session's page), Delete (asks first, waits
 * for its live sessions) and a new set. The same list the Accounts
 * screen's profile row shows (`LaunchSettingsList`).
 */
import { useState, type JSX } from "react";
import { LaunchSettingsList } from "../../screens/accounts/LaunchSettingsList";
import { liveByRecipe } from "../../screens/accounts/AccountCard";
import { NewProfileModal } from "../../screens/Profiles";
import { launchSession } from "../../lib/ipc/launch";
import { deleteProfile } from "../../lib/ipc/manage";
import { errorText } from "../../lib/bridge";
import { showToast } from "../../components/Toast";
import { useActionHost } from "../../components/ItemMenu";
import type { AccountInfo } from "../../types/generated/AccountInfo";
import type { InstanceInfo } from "../../types/generated/InstanceInfo";
import type { LaunchRecipeInfo } from "../../types/generated/LaunchRecipeInfo";
import { ButtonBone, IconBone, TextBone } from "../../components/skeleton";

export function AppLaunchSettings({ folder, sessions, recipes, reload }: { folder: AccountInfo; sessions: InstanceInfo[]; recipes: LaunchRecipeInfo[] | null; reload: () => void }): JSX.Element {
  const host = useActionHost();
  const [adding, setAdding] = useState(false);
  if (recipes === null) {
    return (
      // The launch settings' card as it lands: its heading, then a set
      // per row (its mark, its name over its folder, its Launch).
      <div className="flex flex-col gap-1 rounded-xl bg-surface-2/40 p-1.5" aria-busy="true" data-testid="app-launch-settings-loading">
        <span className="sr-only">Loading its launch settings</span>
        <span className="flex items-center gap-2.5 px-3 pb-1 pt-2">
          <TextBone size="body" width="w-32" />
          <TextBone size="meta" width="w-40" />
        </span>
        {[0, 1].map((index) => (
          <span key={index} className="flex items-center gap-3 px-3 py-[9px]">
            <IconBone size="size-7" />
            <span className="flex min-w-0 flex-1 flex-col">
              <TextBone size="body" width={index === 0 ? "w-1/3" : "w-1/4"} />
              <TextBone size="meta" width={index === 0 ? "w-1/2" : "w-2/5"} />
            </span>
            <ButtonBone width="w-20" />
          </span>
        ))}
      </div>
    );
  }
  return (
    <div data-testid="app-launch-settings">
      <LaunchSettingsList
        account={folder}
        recipes={recipes}
        liveByRecipe={liveByRecipe(sessions.filter((session) => session.account_id === folder.id))}
        onLaunch={(recipe) => {
          launchSession(recipe.id, null).then(
            (result) => {
              if (result) host.openSessionById?.(result.session_id);
              else showToast({ id: "launch-settings", message: "Preview mode: no backend connected — nothing launched." });
            },
            (cause: unknown) => showToast({ id: "launch-settings", tone: "error", message: `Couldn't launch it: ${errorText(cause)}` }),
          );
        }}
        onDeleteRecipe={async (id) => {
          await deleteProfile(id);
          reload();
        }}
        onNewRecipe={() => setAdding(true)}
      />
      {adding && <NewProfileModal account={folder} onClose={() => setAdding(false)} onCreated={() => (setAdding(false), reload())} />}
    </div>
  );
}
