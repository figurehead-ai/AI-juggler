/**
 * AJ-E3619 (D-126 batch 1, rank 5): first run's Your apps, its live
 * preview and its other ways in. "What you'll see" (WIZ-8) lists the apps
 * ticked now as AI Juggler will show them, following the ticks, in the
 * setup wizard's preview column, folded to a strip under 1180 px; "Other
 * ways to add" puts Set up a new app, Add from another folder and Look
 * again in one menu, so the foot keeps Skip and its one primary (BTN-1).
 */
import { useState, type JSX } from "react";
import { createPortal } from "react-dom";
import { ToolLogo } from "../components/ToolLogo";
import { FlowPreview, FlowPreviewStrip, PreviewLine } from "../components/FlowPreview";
import { Button } from "../components/primitives";
import { MenuItem, MenuLine, RowMenu, menuPoint, type MenuAt } from "../components/RowMenu";
import { IconTerminal } from "../components/icons";
import { IconWindow } from "../components/icons-places";
import { IconFolderOpen, IconPlus } from "../components/icons-actions";
import { IconRestart } from "../components/icons-settings";
import { IconChevronDown } from "../components/icons-controls";

/** One ticked app, as the preview lists it. */
interface PreviewApp {
  key: string;
  name: string;
  desktop: boolean;
  live: boolean;
}

/** "What you'll see", the live preview of Your apps (WIZ-8):
 * the apps ticked now, as AI Juggler will list them, the ones in use with
 * the live dot; what comes after Bring in at its foot. */
function FoundPreview({ tool, apps }: { tool: string; apps: readonly PreviewApp[] }): JSX.Element {
  const shown = apps.slice(0, 6);
  const more = apps.length - shown.length;
  const live = apps.filter((app) => app.live).length;
  return (
    <FlowPreview
      label="What you'll see"
      hero={{
        logo: <ToolLogo tool={tool} size={40} />,
        title: apps.length === 0 ? "No apps yet" : apps.length === 1 ? "1 app" : `${apps.length} apps`,
        sub: apps.length === 0 ? "Tick the ones AI Juggler should show" : live > 0 ? `In the rail · ${live} in use now` : "In the rail",
        pending: apps.length === 0,
      }}
      next="Next: sign in where one needs it. Names can be changed later."
      testId="first-run-preview"
    >
      {shown.map((app) => (
        <PreviewLine key={app.key} icon={app.desktop ? IconWindow : IconTerminal}>
          <span className="flex items-center gap-2">
            {app.name}
            {app.live && (
              <>
                <span aria-hidden="true" className="size-1.5 rounded-full bg-live" />
                <span className="sr-only">in use now</span>
              </>
            )}
          </span>
        </PreviewLine>
      ))}
      {more > 0 && (
        <PreviewLine icon={IconPlus} pending>
          {more} more
        </PreviewLine>
      )}
    </FlowPreview>
  );
}

/** The found step's other ways in, one menu (BTN-1: the foot
 * keeps Skip and the one primary). */
export function MoreWays({ busy, listed, onAddFresh, onImportFolder, onScanAgain }: { busy: boolean; listed: boolean; onAddFresh: () => void; onImportFolder: () => void; onScanAgain: () => void }): JSX.Element {
  const [at, setAt] = useState<MenuAt | null>(null);
  const pick = (run: () => void) => () => {
    setAt(null);
    run();
  };
  return (
    <>
      <Button variant="ghost" aria-haspopup="menu" aria-expanded={at !== null} onClick={(event) => setAt(menuPoint(event))} data-testid="first-run-more-ways">
        Other ways to add
        <IconChevronDown aria-hidden="true" width={14} height={14} className="ml-1" />
      </Button>
      {at && (
        <RowMenu heading="Other ways to add" ariaLabel="Other ways to add apps" at={at} onClose={() => setAt(null)}>
          <MenuItem onClick={pick(onAddFresh)}>
            <MenuLine icon={IconPlus} label={listed ? "Set up a new app instead" : "Add an app"} />
          </MenuItem>
          <MenuItem onClick={pick(onImportFolder)}>
            <MenuLine icon={IconFolderOpen} label="Add from another folder…" />
          </MenuItem>
          <MenuItem disabled={busy} onClick={pick(onScanAgain)} testId="first-run-look-again">
            <MenuLine icon={IconRestart} label="Look again" />
          </MenuItem>
        </RowMenu>
      )}
    </>
  );
}

/** The preview in the setup wizard's column, and its strip for under
 * 1180 px; nothing where the step has no such column (Add an app). */
export function FoundPreviewSlots({ tool, apps, previewSlot, summarySlot }: { tool: string; apps: readonly PreviewApp[]; previewSlot?: HTMLElement | null; summarySlot?: HTMLElement | null }): JSX.Element {
  const live = apps.filter((app) => app.live).length;
  return (
    <>
      {previewSlot && createPortal(<FoundPreview tool={tool} apps={apps} />, previewSlot)}
      {summarySlot &&
        createPortal(
          <FlowPreviewStrip hero={{ logo: <ToolLogo tool={tool} size={24} />, title: apps.length === 1 ? "1 app" : `${apps.length} apps` }} summary={`in the rail · ${live} in use now`} />,
          summarySlot,
        )}
    </>
  );
}
