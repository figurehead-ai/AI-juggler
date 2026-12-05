/**
 * Projects and folders: the list, backfill, the default account, and
 * picking or dropping a folder.
 */
import { call, liveBackend as hasBackend, pickPath, readOnlyBackend } from "./transport";
import type { ProjectInfo } from "../../types/generated/ProjectInfo";
import type { Page } from "../../types/generated/Page";
import type { PageRequest } from "../../types/generated/PageRequest";
import { previewHooks } from "../preview-hooks";
import { previewPage } from "../preview-page";

/** Tracked projects — the juggling anchor (which instance is on each directory). */
export async function projectsList(): Promise<ProjectInfo[]> {
  if (!hasBackend) {
    // A copy of each row, as the backend's answer is: the preview's own
    // changes (a mark, Relocate…) edit its rows in place, and the shell
    // keeps a list equal to the last one (AJ-E805), so the rows it held
    // already showed the change and it drew nothing new.
    return structuredClone(previewHooks().fixtures.MOCK_PROJECTS);
  }
  return call("projects_list");
}

/** 0.5.5 J20 (W20): a page of the projects not forgotten, the most
 * recently worked first, those whose name or folder holds `words`. */
export async function projectsPage(words: string | null, page: PageRequest): Promise<Page<ProjectInfo>> {
  if (!hasBackend) {
    const needle = (words ?? "").trim().toLowerCase();
    const worked = (project: ProjectInfo) => project.history_last_used_ms ?? project.last_activity_ms ?? 0;
    const rows = structuredClone(previewHooks().fixtures.MOCK_PROJECTS)
      .filter((project) => project.forgotten !== true && (!needle || project.name.toLowerCase().includes(needle) || project.root.toLowerCase().includes(needle)))
      .sort((a, b) => worked(b) - worked(a) || a.id.localeCompare(b.id));
    return previewPage(rows, page, "p");
  }
  return call("projects_page", { words, page });
}


/** Backfills the projects rail from imported transcript history (idempotent). */
export async function projectsBackfill(): Promise<number> {
  if (!hasBackend) return 0;
  return call("projects_backfill");
}

/** Native macOS folder picker; null when cancelled. */
export async function pickDirectory(): Promise<string | null> {
  if (!hasBackend) {
    // AJ-E307 test seam: specs inject the "picked" folder.
    return (
      (window as unknown as { __AIJ_PICK_DIRECTORY__?: string })
        .__AIJ_PICK_DIRECTORY__ ?? null
    );
  }
  return pickPath("folder");
}

/** Folders dragged onto the window (Tauri drag-drop events). */
export function onFolderDropped(handler: (path: string) => void): () => void {
  // No window to drop onto through the read-only test bridge.
  if (!hasBackend || readOnlyBackend) return () => {};
  let disposed = false;
  let unlisten: (() => void) | null = null;
  import("@tauri-apps/api/webview")
    .then(({ getCurrentWebview }) =>
      getCurrentWebview().onDragDropEvent((event) => {
        if (event.payload.type === "drop") {
          for (const path of event.payload.paths) handler(path);
        }
      }),
    )
    .then((stop) => {
      if (disposed) stop();
      else unlisten = stop;
    });
  return () => {
    disposed = true;
    unlisten?.();
  };
}
