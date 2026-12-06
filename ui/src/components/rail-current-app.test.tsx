/**
 * 0.5.6 (the maintainer, 2026-12-05): with an App's page open, its group
 * row in Open now looked like every other one; the only cue was the drag
 * handle taking the icon's place, a grab affordance. The App whose page is
 * shown wears the shared SELECTED look and `aria-current`, as the rail's
 * current session and project rows do; the others wear neither. An
 * Inactive app's row does the same.
 */
import { needsFor } from "../test/needs-kit";
import { cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { InstanceBoard } from "./WorkflowRail";
import { ActionHostProvider } from "./ItemMenu";
import { RailIdleApp } from "./RailIdleApp";
import { ConversationsProvider } from "../lib/conversations";
import { DEFAULT_VIEW, resetRailViewCache, setRailView } from "../lib/rail-view";
import { resetSeen } from "../lib/seen";
import { resetRailOrderCache } from "../lib/rail-order-store";
import { placesConversations } from "../preview/places";
import type { IdleApp } from "../lib/rail-apps";
import { clearSeams, instance, setSeam } from "../test/fixtures";

const NOW = new Date(2026, 9, 24, 15, 0, 0).getTime();
const SELECTED_FILL = "bg-selected";

const SESSIONS = [instance({ id: "aj-working", account_id: "claude-work", git_branch: "aj-working", started_at_ms: NOW - 60_000, last_activity_ms: NOW - 30_000, cwd: "/Users/you/Dev/ai-juggler", project_id: null })];

beforeEach(() => {
  resetRailViewCache();
  resetRailOrderCache();
  resetSeen();
});
afterEach(() => {
  cleanup();
  localStorage.clear();
  clearSeams("__AIJ_FIXTURE__", "__AIJ_PLACES__");
  resetRailViewCache();
});

function board(selectedId: string | null) {
  setRailView(DEFAULT_VIEW);
  setSeam("__AIJ_FIXTURE__", { conversations: placesConversations(NOW) });
  setSeam("__AIJ_PLACES__", {
    places: [{ id: "app:claude-app:/p/Work", app_id: "claude-app", app: "Claude", instance: "Work", profile: "Work Max", label: "Claude · Work Max", app_pid: null, keep_alive: false, paused: null, account_id: "claude-work", seen_ms: NOW, cannot_start: null, recent: [], found: false }],
  });
  needsFor({ sessions: SESSIONS, conversations: placesConversations(NOW), projects: [] });
  return render(
    <ConversationsProvider>
      <ActionHostProvider host={{}}>
        <InstanceBoard sessions={SESSIONS} loginTerminals={[]} selectedId={selectedId} onSelect={() => {}} onSelectProject={() => {}} density="comfortable" freshness={{}} now={NOW} projects={[]} snooze={{}} onSnooze={() => {}} />
      </ActionHostProvider>
    </ConversationsProvider>,
  );
}

const header = (root: HTMLElement, place: string) => root.querySelector<HTMLElement>(`[data-testid="place-header"][data-place="${place}"]`)!;
const page = (head: HTMLElement) => head.querySelector<HTMLElement>("[data-testid='place-page']")!;

/** Whether `head` is drawn as the current one: the fill, the mark, aria-current. */
function current(head: HTMLElement): boolean {
  const marked = head.className.split(/\s+/).includes(SELECTED_FILL);
  expect(head.dataset.railSelected === "true").toBe(marked);
  expect(page(head).getAttribute("aria-current") === "true").toBe(marked);
  return marked;
}

describe("the App whose page is shown, in Open now (0.5.6)", () => {
  it("its header is SELECTED with aria-current; the other Apps' are neither", async () => {
    const view = board("app:claude-app:/p/Work");
    const list = await view.findByTestId("place-board");
    await waitFor(() => expect(header(list, "app|claude-app|Work")).toBeTruthy());
    await waitFor(() => expect(header(list, "cli|claude-code|claude-work")).toBeTruthy());
    expect(current(header(list, "app|claude-app|Work"))).toBe(true);
    expect(current(header(list, "cli|claude-code|claude-work"))).toBe(false);
  });

  it("follows the page: a CLI App's page marks its own header only", async () => {
    const view = board("cli:claude-work");
    const list = await view.findByTestId("place-board");
    await waitFor(() => expect(header(list, "cli|claude-code|claude-work")).toBeTruthy());
    expect(current(header(list, "cli|claude-code|claude-work"))).toBe(true);
    expect(current(header(list, "app|claude-app|Work"))).toBe(false);
  });

  it("a session's page lights its App (a row of it is open) but doesn't make the header current", async () => {
    const view = board("aj-working");
    const list = await view.findByTestId("place-board");
    await waitFor(() => expect(header(list, "cli|claude-code|claude-work")).toBeTruthy());
    const head = header(list, "cli|claude-code|claude-work");
    expect(head.dataset.lit).toBe("true");
    expect(current(head)).toBe(false);
  });
});

describe("an Inactive app whose page is shown (0.5.6)", () => {
  const idle: IdleApp = {
    key: "cli|codex|f1", kind: "cli", folder: null, name: "Codex CLI · Home", app: "Codex CLI", profile: "Home", appId: null, lastMs: 0, appPid: null,
    placeId: null, cannotStart: null, accountId: "f1", tool: "codex", sessions: [],
  };
  const row = () => document.querySelector<HTMLElement>("[data-testid='rail-idle-app']")!;

  it("is SELECTED with aria-current on its page button; otherwise neither", () => {
    render(<RailIdleApp app={idle} open={false} onToggle={() => undefined} now={NOW} current />);
    expect(row().className.split(/\s+/)).toContain(SELECTED_FILL);
    expect(row().dataset.railSelected).toBe("true");
    expect(row().querySelector("[aria-current='true']")?.getAttribute("title")).toBe("Open Codex CLI · Home's page");
    cleanup();
    render(<RailIdleApp app={idle} open={false} onToggle={() => undefined} now={NOW} />);
    expect(row().className.split(/\s+/)).not.toContain(SELECTED_FILL);
    expect(row().dataset.railSelected).toBeUndefined();
    expect(row().querySelector("[aria-current]")).toBeNull();
  });
});
