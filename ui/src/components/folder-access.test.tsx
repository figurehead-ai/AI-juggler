/**
 * 0.5.8 RC: the guarded folders and disks for anyone past setup. Settings
 * lists every entry, always, with its state and the way to allow it; the
 * note where projects are listed says what's missing and offers Read
 * them… (or the fix after a no), never just disappearing; ⌘K finds it.
 */
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  FolderAccessRows,
  OtherDiskNote,
  accessState,
  diskWords,
  otherDiskCommandLabel,
  otherDiskNote,
  resetFolderEntriesForTests,
  rowWhy,
  useOtherDiskCommand,
} from "./FolderAccess";
import type { OsPromptInfo } from "../lib/ipc/os-prompts";

const calls = vi.hoisted(() => ({ requests: [] as Array<[string, unknown]>, pages: [] as string[], list: [] as OsPromptInfo[] }));

vi.mock("../lib/ipc/os-prompts", async (importOriginal) => {
  const original = await importOriginal<typeof import("../lib/ipc/os-prompts")>();
  return {
    ...original,
    osPromptsList: vi.fn(async () => calls.list),
    osPromptRequest: vi.fn(async (id: string, options: unknown) => {
      calls.requests.push([id, options]);
      return { id, result: "asked", status: "asked", words: "" };
    }),
  };
});

vi.mock("../lib/ipc/models", async (importOriginal) => {
  const original = await importOriginal<typeof import("../lib/ipc/models")>();
  return {
    ...original,
    aiOpenSystemPage: vi.fn(async (page: string) => {
      calls.pages.push(page);
    }),
  };
});

function entry(id: string, over: Partial<OsPromptInfo> = {}): OsPromptInfo {
  return {
    id,
    title: id === "removable-volumes" ? "Read your projects on another disk" : `Read your projects in ${id}`,
    why: id === "removable-volumes" ? "AI Juggler reads your projects on another disk (Dev): each one's branch, changes and icon. Nothing is changed or sent. macOS will ask once." : "Reads a project's files there.",
    system_says: "",
    click: "",
    if_declined: "Those projects show without their branch, changes or icon until you allow it in System Settings.",
    offered_again: "",
    needed: true,
    status: "not_asked",
    primed: false,
    change_later: "System Settings › Privacy & Security › Files and Folders",
    background: "",
    never_shown: false,
    dialog: null,
    dialog_follows: true,
    places: id === "removable-volumes" ? ["Dev"] : [],
    ...over,
  };
}

async function settle() {
  await act(async () => {
    await Promise.resolve();
    await Promise.resolve();
  });
}

beforeEach(() => {
  calls.requests.length = 0;
  calls.pages.length = 0;
  calls.list = [];
  // Seeded, as the gallery seeds it: the list comes from the (mocked) read.
  window.__AIJ_OS_PROMPTS__ = [];
  resetFolderEntriesForTests();
});
afterEach(() => {
  cleanup();
  delete window.__AIJ_OS_PROMPTS__;
});

describe("the words", () => {
  it("name the disks plainly", () => {
    expect(diskWords([])).toBe("another disk");
    expect(diskWords(["Dev"])).toBe("Dev");
    expect(diskWords(["Dev", "Work"])).toBe("Dev and Work");
    expect(diskWords(["Dev", "Work", "NAS"])).toBe("Dev, Work and NAS");
  });

  it("the other disk's row reads like its siblings, names the disk, and leaves macOS's ask to the footer", () => {
    const disk = entry("removable-volumes", { why: "… macOS will ask once.", places: ["Dev"] });
    expect(rowWhy(disk)).toBe("Reads each project's branch, changes and icon for your projects on Dev. Nothing is changed or sent.");
    expect(rowWhy(entry("removable-volumes", { places: [] }))).toContain("on another disk.");
    expect(rowWhy(entry("documents", { why: "Documents' own why." }))).toBe("Documents' own why.");
  });

  it("give each state its words and its one way forward", () => {
    expect(accessState(entry("documents", { status: "allowed" }))).toEqual({ words: "Allowed", action: null, disabledWhy: null });
    expect(accessState(entry("documents", { status: "not_allowed" }))).toEqual({ words: "Not allowed", action: "settings", disabledWhy: null });
    expect(accessState(entry("documents"))).toEqual({ words: "Not asked yet", action: "ask", disabledWhy: null });
    // D-127: with nothing there, Read them… is greyed with why, never hidden.
    expect(accessState(entry("documents", { needed: false })).disabledWhy).toBe("No project of yours is there.");
    expect(accessState(entry("removable-volumes", { needed: false })).disabledWhy).toBe("No project of yours is on another disk.");
  });

  it("the note says what's missing, then the fix after a no, and nothing once allowed", () => {
    expect(otherDiskNote(entry("removable-volumes"))).toEqual({ words: "Projects on Dev show without their branch, changes or icon.", action: "ask" });
    const no = otherDiskNote(entry("removable-volumes", { status: "not_allowed" }));
    expect(no?.action).toBe("settings");
    expect(no?.words).toMatch(/^Not allowed\. Projects on Dev show without their branch, changes or icon\. Allow AI Juggler in System Settings › Privacy & Security › Files and Folders\.$/);
    expect(otherDiskNote(entry("removable-volumes", { status: "allowed" }))).toBeNull();
    expect(otherDiskNote(entry("removable-volumes", { needed: false }))).toBeNull();
    expect(otherDiskCommandLabel(entry("removable-volumes"))).toBe("Read projects on Dev");
    expect(otherDiskCommandLabel(entry("removable-volumes", { status: "not_allowed" }))).toBe("Allow reading projects on Dev");
  });
});

describe("Settings › Privacy › Folders and disks", () => {
  it("lists every entry, always, each with its state, and Read them… goes through the gate as its setting", async () => {
    calls.list = [
      entry("documents", { status: "allowed" }),
      entry("desktop", { needed: false }),
      entry("downloads", { status: "not_allowed" }),
      entry("removable-volumes"),
      entry("accessibility"),
    ];
    render(
      <ul>
        <FolderAccessRows />
      </ul>,
    );
    await settle();
    expect(screen.queryByTestId("folder-access-accessibility")).toBeNull();
    expect(screen.getByTestId("folder-access-documents-state").textContent).toBe("Allowed");
    expect(screen.getByTestId("folder-access-desktop-read")).toHaveProperty("disabled", true);
    expect(screen.getByTestId("folder-access-downloads-fix").textContent).toContain("Files and Folders");
    expect(screen.getByTestId("folder-access-removable-volumes-state").textContent).toBe("Not asked yet");
    // The disk named in its row; macOS's ask is the footer's, not the row's.
    expect(screen.getByTestId("folder-access-removable-volumes").textContent).toContain("your projects on Dev.");
    expect(screen.getByTestId("folder-access-removable-volumes").textContent).not.toContain("will ask once");

    fireEvent.click(screen.getByTestId("folder-access-removable-volumes-read"));
    await settle();
    expect(calls.requests).toEqual([["removable-volumes", { fromSetting: true }]]);
    fireEvent.click(screen.getByTestId("folder-access-downloads-settings"));
    await settle();
    expect(calls.pages).toEqual(["files_and_folders"]);
  });
});

describe("the browser preview", () => {
  it("lists the four as a fresh install has them: nothing there yet, Read them… greyed with why", async () => {
    delete window.__AIJ_OS_PROMPTS__;
    render(
      <ul>
        <FolderAccessRows />
      </ul>,
    );
    await settle();
    for (const id of ["documents", "desktop", "downloads", "removable-volumes"]) {
      expect(screen.getByTestId(`folder-access-${id}-state`).textContent).toBe("Not asked yet");
      expect(screen.getByTestId(`folder-access-${id}-read`)).toHaveProperty("disabled", true);
    }
    render(<OtherDiskNote />);
    await settle();
    expect(screen.queryByTestId("other-disk-note")).toBeNull();
  });
});

describe("the note where projects are listed", () => {
  it("offers Read them… while projects on another disk wait", async () => {
    calls.list = [entry("removable-volumes")];
    render(<OtherDiskNote />);
    await settle();
    expect(screen.getByTestId("other-disk-note").textContent).toContain("Projects on Dev show without their branch, changes or icon.");
    fireEvent.click(screen.getByTestId("other-disk-note-read"));
    await settle();
    expect(calls.requests).toEqual([["removable-volumes", { fromSetting: true }]]);
  });

  it("turns to Not allowed with the fix after a no, then goes once allowed", async () => {
    calls.list = [entry("removable-volumes", { status: "not_allowed" })];
    render(<OtherDiskNote />);
    await settle();
    expect(screen.getByTestId("other-disk-note").textContent).toMatch(/^Not allowed\./);
    fireEvent.click(screen.getByTestId("other-disk-note-settings"));
    await settle();
    expect(calls.pages).toEqual(["files_and_folders"]);
    // Allowed in System Settings: back in the window, the note goes.
    calls.list = [entry("removable-volumes", { status: "allowed" })];
    await act(async () => {
      window.dispatchEvent(new Event("focus"));
    });
    await settle();
    expect(screen.queryByTestId("other-disk-note")).toBeNull();
  });

  it("shows nothing with no project on another disk", async () => {
    calls.list = [entry("removable-volumes", { needed: false })];
    render(<OtherDiskNote />);
    await settle();
    expect(screen.queryByTestId("other-disk-note")).toBeNull();
  });
});

describe("⌘K", () => {
  function Probe() {
    const command = useOtherDiskCommand();
    return command ? <button onClick={command.run}>{command.label}</button> : null;
  }

  it("finds Read projects on Dev while they wait, and it asks through the gate", async () => {
    calls.list = [entry("removable-volumes")];
    render(<Probe />);
    await settle();
    fireEvent.click(screen.getByRole("button", { name: "Read projects on Dev" }));
    await settle();
    expect(calls.requests).toEqual([["removable-volumes", { fromSetting: true }]]);
  });
});
