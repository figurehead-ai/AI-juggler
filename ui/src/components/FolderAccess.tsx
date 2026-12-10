/**
 * 0.5.8 RC: the folders and disks the system guards (Documents, Desktop,
 * Downloads, and projects on another disk), for anyone past setup.
 *
 * - `FolderAccessRows`: Settings › Privacy › Folders and disks lists
 *   every one, always (D-127), each with its state: Allowed; Not asked yet
 *   with Read them…; Not allowed with the fix (System Settings, at Files
 *   and Folders). With no project there, Read them… is greyed with why.
 * - `OtherDiskNote`: where projects are listed (Home, Projects), a calm
 *   line while projects on another disk wait: what's missing and Read
 *   them…; once the system says no, Not allowed and the fix, so it never
 *   just disappears. ⌘K finds the same action (`otherDiskCommand`).
 *
 * The words are the registry's (PAT-OSP): the entry's title, why and
 * what happens if declined; the disk's name comes from the entry
 * (`places`), the system's from `SYSTEM_NAME`. Read them… goes through
 * the gate as the entry's own setting (`osPromptRequest`, `fromSetting`):
 * the explanation first, then the system's dialog.
 */
import { useEffect, useState, type JSX } from "react";
import { Button } from "./primitives";
import { IconCheck } from "./icons-controls";
import { IconFolderOpen } from "./icons-actions";
import { IconStorage } from "./icons-settings";
import { SYSTEM_NAME } from "../lib/machine-words";
import { errorText } from "../lib/bridge";
import { watchAccess } from "../lib/osAccess";
import { aiOpenSystemPage } from "../lib/ipc/models";
import { PROMPT_CHANGED, osPromptRequest, osPromptsList, type OsPromptInfo } from "../lib/ipc/os-prompts";
import { liveBackend } from "../lib/ipc/transport";

/** The other-disk entry's id (the registry's `removable-volumes`). */
export const OTHER_DISK = "removable-volumes";

/** The entries this lists, in this order: every one, always. */
export const FOLDER_ENTRIES: readonly string[] = ["documents", "desktop", "downloads", OTHER_DISK];

/** Names in words: "Dev", "Dev and Work", "Dev, Work and NAS";
 * "another disk" with none. */
export function diskWords(names: readonly string[]): string {
  const last = names.at(-1);
  if (last === undefined) return "another disk";
  return names.length === 1 ? last : `${names.slice(0, -1).join(", ")} and ${last}`;
}

/** A row's why. The other disk reads like its three siblings and names
 * the disk; "{system} will ask once" is the section's footer here (the
 * explanation sheet keeps the registry's whole why). */
export function rowWhy(entry: OsPromptInfo): string {
  if (entry.id !== OTHER_DISK) return entry.why;
  return `Reads each project's branch, changes and icon for your projects on ${diskWords(entry.places)}. Nothing is changed or sent.`;
}

/** What a row says and offers, from the entry (pure: tested). */
export interface AccessState {
  /** Its state, in words. */
  words: string;
  /** Read them… (`ask`), the System Settings fix (`settings`), or none. */
  action: "ask" | "settings" | null;
  /** Read them… is greyed: why (D-127: never hidden). */
  disabledWhy: string | null;
}

export function accessState(entry: OsPromptInfo): AccessState {
  if (entry.status === "allowed") return { words: "Allowed", action: null, disabledWhy: null };
  if (entry.status === "not_allowed") return { words: "Not allowed", action: "settings", disabledWhy: null };
  return {
    words: entry.status === "asked" ? "Asked" : "Not asked yet",
    action: "ask",
    disabledWhy: entry.needed ? null : entry.id === OTHER_DISK ? "No project of yours is on another disk." : "No project of yours is there.",
  };
}

/** The browser preview has no system to ask: the four entries as a fresh
 * install has them (no project there yet), unless a test seeds its own
 * (`__AIJ_OS_PROMPTS__`). The real app always gets all four from the
 * registry. */
function previewEntries(): OsPromptInfo[] {
  const one = (id: string, title: string, why: string): OsPromptInfo => ({
    id,
    title,
    why,
    system_says: "",
    click: "",
    if_declined: "Those projects show without their branch, changes or icon.",
    offered_again: "",
    needed: false,
    status: "not_asked",
    primed: false,
    change_later: "System Settings › Privacy & Security › Files and Folders",
    background: "",
    never_shown: false,
    dialog: null,
    dialog_follows: true,
    places: [],
  });
  const reads = "Nothing is changed or sent.";
  return [
    one("documents", "Read your projects in Documents", `Reads each project's branch, changes and icon for your projects in Documents. ${reads}`),
    one("desktop", "Read your projects on the Desktop", `Reads each project's branch, changes and icon for your projects on the Desktop. ${reads}`),
    one("downloads", "Read your projects in Downloads", `Reads each project's branch, changes and icon for your projects in Downloads. ${reads}`),
    one(OTHER_DISK, "Read your projects on another disk", `AI Juggler reads your projects on another disk: each one's branch, changes and icon. ${reads} ${SYSTEM_NAME} will ask once.`),
  ];
}

/** One read shared by every place that shows the entries (⌘K, Home,
 * Projects, Settings): the last answer, who listens, how to stop. */
const shared: { entries: OsPromptInfo[] | null; listeners: Set<(entries: OsPromptInfo[]) => void>; stop: (() => void) | null } = {
  entries: null,
  listeners: new Set(),
  stop: null,
};

function readShared(): void {
  const preview = !liveBackend && window.__AIJ_OS_PROMPTS__ === undefined;
  void (preview ? Promise.resolve(previewEntries()) : osPromptsList()).then(
    (all) => {
      const next = FOLDER_ENTRIES.map((id) => all.find((entry) => entry.id === id)).filter((entry): entry is OsPromptInfo => entry !== undefined);
      if (JSON.stringify(next) === JSON.stringify(shared.entries)) return;
      shared.entries = next;
      for (const listener of shared.listeners) listener(next);
    },
    () => {
      if (shared.entries !== null) return;
      shared.entries = [];
      for (const listener of shared.listeners) listener([]);
    },
  );
}

/** Tests: forget the shared read. */
export function resetFolderEntriesForTests(): void {
  shared.stop?.();
  shared.entries = null;
  shared.listeners.clear();
  shared.stop = null;
}

/** The guarded folders' and disks' entries: read once for every place
 * that shows them, again when one changes, when the window comes back (an
 * answer in System Settings) and now and then while shown. `null` until
 * read. */
export function useFolderEntries(): OsPromptInfo[] | null {
  const [entries, setEntries] = useState<OsPromptInfo[] | null>(shared.entries);
  useEffect(() => {
    shared.listeners.add(setEntries);
    if (shared.stop === null) {
      const stopWatch = watchAccess(readShared, 30_000);
      window.addEventListener(PROMPT_CHANGED, readShared);
      shared.stop = () => {
        stopWatch();
        window.removeEventListener(PROMPT_CHANGED, readShared);
      };
      readShared();
    }
    return () => {
      shared.listeners.delete(setEntries);
      if (shared.listeners.size === 0) {
        shared.stop?.();
        shared.stop = null;
      }
    };
  }, []);
  return entries;
}

/** Read them…: the gate's explanation, then the system's dialog. */
export function readThem(id: string): Promise<unknown> {
  return osPromptRequest(id, { fromSetting: true });
}

/** The fix after a no: System Settings at Files and Folders. */
export function openFilesAndFolders(): Promise<void> {
  return aiOpenSystemPage("files_and_folders");
}

/** The words that say where to fix it. */
export function fixWords(entry: OsPromptInfo): string {
  return `${entry.if_declined} Allow AI Juggler in ${entry.change_later ?? "System Settings"}.`;
}

function AccessRow({ entry }: { entry: OsPromptInfo }): JSX.Element {
  const state = accessState(entry);
  const [failed, setFailed] = useState<string | null>(null);
  const run = (go: () => Promise<unknown>) => {
    setFailed(null);
    go().catch((cause: unknown) => setFailed(errorText(cause)));
  };
  const Icon = entry.id === OTHER_DISK ? IconStorage : IconFolderOpen;
  const allowed = state.action === null;
  return (
    <li className="flex flex-col gap-1.5 rounded-[10px] px-3 py-[9px]" data-testid={`folder-access-${entry.id}`} data-state={entry.status}>
      <div className="flex flex-wrap items-center gap-3">
        <span aria-hidden="true" className={"flex size-7 shrink-0 items-center justify-center rounded-[8px] " + (allowed ? "bg-accent-soft text-accent-hi" : "bg-surface-3 text-ink-2")}>
          <Icon width={15} height={15} />
        </span>
        <span className="flex min-w-0 flex-1 basis-60 flex-col">
          <span className="text-body font-medium text-ink">{entry.title}</span>
          <span className="text-meta text-ink-2">{rowWhy(entry)}</span>
        </span>
        <span className="flex shrink-0 items-center gap-2.5">
          <output className="flex items-center gap-1.5 text-meta text-ink" data-testid={`folder-access-${entry.id}-state`}>
            {allowed && <IconCheck width={14} height={14} strokeWidth={2.4} aria-hidden="true" className="text-success" />}
            {state.words}
          </output>
          {state.action === "ask" && (
            <Button
              size="sm"
              variant="ghost"
              disabled={state.disabledWhy !== null}
              title={state.disabledWhy ?? undefined}
              onClick={() => run(() => readThem(entry.id))}
              data-testid={`folder-access-${entry.id}-read`}
            >
              Read them… <span className="sr-only">{entry.title}</span>
            </Button>
          )}
          {state.action === "settings" && (
            <Button size="sm" variant="ghost" onClick={() => run(openFilesAndFolders)} data-testid={`folder-access-${entry.id}-settings`}>
              Open System Settings <span className="sr-only">for {entry.title}</span>
            </Button>
          )}
        </span>
      </div>
      {state.disabledWhy !== null && <p className="pl-10 text-meta text-muted">{state.disabledWhy}</p>}
      {state.action === "settings" && (
        <p className="pl-10 text-meta text-ink-2" data-testid={`folder-access-${entry.id}-fix`}>
          {fixWords(entry)}
        </p>
      )}
      {failed && (
        <p role="alert" className="pl-10 text-meta text-ink">
          {failed}
        </p>
      )}
    </li>
  );
}

/** Settings › Privacy › Folders and disks: every entry, always (the
 * rows of the section's list). */
export function FolderAccessRows(): JSX.Element {
  const entries = useFolderEntries();
  if (entries === null)
    return (
      <li className="px-3 py-2 text-meta text-muted" data-testid="folder-access-reading">
        Reading what {SYSTEM_NAME} allows…
      </li>
    );
  if (entries.length === 0)
    return (
      <li className="px-3 py-2 text-meta text-ink-2" data-testid="folder-access-none">
        Nothing to allow here: {SYSTEM_NAME} guards none of the folders AI Juggler reads.
      </li>
    );
  return (
    <>
      {entries.map((entry) => (
        <AccessRow key={entry.id} entry={entry} />
      ))}
    </>
  );
}

/** The note's words while projects on another disk wait (pure: tested);
 * `null`: nothing to say (allowed, or no project on another disk). */
export function otherDiskNote(entry: OsPromptInfo | undefined): { words: string; action: "ask" | "settings" } | null {
  if (!entry || !entry.needed || entry.status === "allowed") return null;
  const missing = `Projects on ${diskWords(entry.places)} show without their branch, changes or icon.`;
  if (entry.status === "not_allowed") return { words: `Not allowed. ${missing} Allow AI Juggler in ${entry.change_later ?? "System Settings"}.`, action: "settings" };
  return { words: missing, action: "ask" };
}

/** The calm line where projects are listed (Home, Projects). */
export function OtherDiskNote(): JSX.Element | null {
  const entries = useFolderEntries();
  const [failed, setFailed] = useState<string | null>(null);
  const note = otherDiskNote(entries?.find((entry) => entry.id === OTHER_DISK));
  if (!note) return null;
  const run = (go: () => Promise<unknown>) => {
    setFailed(null);
    go().catch((cause: unknown) => setFailed(errorText(cause)));
  };
  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-1.5 rounded-xl bg-surface px-4 py-2.5" data-testid="other-disk-note" data-state={note.action}>
      <span className="flex min-w-0 flex-1 basis-52 items-start gap-2.5">
        <IconStorage width={15} height={15} aria-hidden="true" className="mt-0.5 shrink-0 text-ink-2" />
        <p className="min-w-0 text-meta text-ink-2">{note.words}</p>
      </span>
      {note.action === "ask" ? (
        <Button size="sm" variant="ghost" onClick={() => run(() => readThem(OTHER_DISK))} data-testid="other-disk-note-read">
          Read them…
        </Button>
      ) : (
        <Button size="sm" variant="ghost" onClick={() => run(openFilesAndFolders)} data-testid="other-disk-note-settings">
          Open System Settings
        </Button>
      )}
      {failed && (
        <p role="alert" className="basis-full text-meta text-ink">
          {failed}
        </p>
      )}
    </div>
  );
}

/** ⌘K's "Read projects on Dev" while they wait (`null` otherwise). */
export function otherDiskCommandLabel(entry: OsPromptInfo | undefined): string | null {
  const note = otherDiskNote(entry);
  if (!note || !entry) return null;
  return note.action === "ask" ? `Read projects on ${diskWords(entry.places)}` : `Allow reading projects on ${diskWords(entry.places)}`;
}

/** ⌘K's command while projects on another disk wait (`undefined`
 * otherwise): Read them…, or the fix after a no. */
export function useOtherDiskCommand(): { label: string; run: () => void } | undefined {
  const entries = useFolderEntries();
  const entry = entries?.find((one) => one.id === OTHER_DISK);
  const label = otherDiskCommandLabel(entry);
  if (!label || !entry) return undefined;
  const asks = entry.status !== "not_allowed";
  return { label, run: () => void (asks ? readThem(OTHER_DISK) : openFilesAndFolders()).catch(() => undefined) };
}
