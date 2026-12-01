/**
 * H48: a desktop App's live preview switch. The preview mirrors a desktop
 * session's window (`preview_start` refuses a terminal session), so the
 * switch lives here and not on a CLI App (D-127).
 *
 * What it sets: `preview_opt_in` on the config folder the App's sessions
 * run on (the folder row, `AccountInfo`), not on its Account. A folder
 * usually holds one desktop App; when others share it (a test profile
 * linked to the default one's folder), the one switch covers them too,
 * and the row names them.
 */
import { useState, type JSX } from "react";
import { PaneSection, SwitchRow } from "../../screens/settings/parts";
import { IconWindow } from "../../components/icons-places";
import type { AppModel } from "../../lib/apps";
import type { AccountInfo } from "../../types/generated/AccountInfo";

/** The row's words: what the picture is, and the system's ask first. */
const PREVIEW_HELP = "A small live picture of each session's window on its page. The system asks to let AI Juggler record the screen first.";

/** The other desktop Apps the switch covers: those on the same folder. */
export function sharingApps(app: AppModel, apps: readonly AppModel[]): string[] {
  const folder = app.folder?.id;
  if (!folder) return [];
  return apps.filter((other) => other.kind === "desktop" && other.id !== app.id && other.folder?.id === folder).map((other) => other.name);
}

/** "A", "A and B", "A, B and C". */
function listed(names: readonly string[]): string {
  return names.length < 2 ? (names[0] ?? "") : `${names.slice(0, -1).join(", ")} and ${names[names.length - 1]}`;
}

/** The Live preview section of a desktop App's Settings; nothing for a
 * CLI App, or a desktop App whose sessions named no folder yet (nothing
 * to preview until one runs). */
export function AppPreviewSection({ app, apps = [], onChanged }: { app: AppModel; apps?: readonly AppModel[]; onChanged?: () => void }): JSX.Element | null {
  if (app.kind !== "desktop" || !app.folder) return null;
  return (
    <PaneSection id="app-preview" title="Live preview">
      <PreviewRow key={app.folder.id} folder={app.folder} sharing={sharingApps(app, apps)} onChanged={onChanged} />
    </PaneSection>
  );
}

function PreviewRow({ folder, sharing, onChanged }: { folder: AccountInfo; sharing: readonly string[]; onChanged?: () => void }): JSX.Element {
  const [on, setOn] = useState(folder.preview_opt_in);
  const [failed, setFailed] = useState(false);
  const covers = sharing.length > 0 ? `The switch is its config folder's, so it covers ${listed(sharing)} too.` : null;
  return (
    <SwitchRow
      icon={IconWindow}
      title="Live preview of its sessions"
      description={PREVIEW_HELP}
      checked={on}
      note={failed ? "Couldn't save that. Try again." : covers}
      noteTone={failed ? "warning" : "note"}
      testId="app-preview-toggle"
      onChange={(next) => {
        setOn(next);
        setFailed(false);
        void import("../../lib/ipc/desktop")
          .then((bridge) => bridge.accountSetPreviewOptIn(folder.id, next))
          .then(
            () => onChanged?.(),
            () => {
              setOn(!next);
              setFailed(true);
            },
          );
      }}
    />
  );
}
