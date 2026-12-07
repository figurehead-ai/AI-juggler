/**
 * AJ-E2106 — ⌘K's action panel: with an item selected, its actions come
 * first (the registry's, in its order, with their icons and shortcut
 * hints), then sessions, then projects once something is typed. A greyed
 * action says why and does nothing; one that runs closes the palette.
 */
import { cleanup, fireEvent, render, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { GoToPalette, paletteSelection } from "./GoToPalette";
import { ActionHostProvider } from "./ItemMenu";
import type { ActionHost } from "../lib/actions";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";

afterEach(() => {
  cleanup();
  localStorage.clear(); // ⌘K's Recent
});

const live = (overrides: Partial<InstanceInfo> = {}): InstanceInfo =>
  ({
    id: "s1",
    provider: "claude-code",
    account_id: "a1",
    account_label: "Work Max",
    status: "running",
    kind: "terminal",
    git_branch: "login-fix",
    cwd: "/w/alpha",
    project_id: "p1",
    conversation_id: null,
    quota: null,
    label: null,
    ...overrides,
  }) as InstanceInfo;
const PROJECTS = [{ id: "p1", name: "alpha", root: "/w/alpha", missing: false } as ProjectInfo];

function open(selected: InstanceInfo | null, host: ActionHost, onClose = vi.fn()) {
  const view = render(
    <ActionHostProvider host={host}>
      <GoToPalette
        open
        onClose={onClose}
        sessions={[live({ id: "s2", kind: "desktop" })]}
        onFocusWindow={() => {}}
        onOpenSession={() => {}}
        hotkey="Alt+Space"
        onHotkeyChange={async () => {}}
        selected={paletteSelection(selected, null, null, null)}
        projects={PROJECTS}
      />
    </ActionHostProvider>,
  );
  const options = () => [...document.body.querySelectorAll("li[role='option']")];
  return { view, onClose, options, input: document.body.querySelector("input")! };
}

const appHost = (): ActionHost => ({
  openSession: vi.fn(),
  focusSession: vi.fn(),
  continueSession: vi.fn(),
  copyResumeCommand: vi.fn(),
  revealSessionProject: vi.fn(),
  stopSession: vi.fn(),
  openProjectById: vi.fn(),
});

describe("AJ-E2106 ⌘K on a selected session", () => {
  it("lists its actions first, with their shortcuts, then the sessions", () => {
    const { options, input } = open(live(), appHost());
    const ids = options().map((option) => option.getAttribute("data-testid"));
    expect(ids.slice(0, 10)).toEqual([
      "goto-row-action::focus",
      "goto-row-action::reveal-project",
      "goto-row-action::continue",
      "goto-row-action::rename",
      "goto-row-action::copy-resume",
      // D-178: greyed while it runs, with why, never missing.
      "goto-row-action::copy-id",
      "goto-row-action::pin",
      "goto-row-action::replay",
      // AJ-E2910 R4: greyed while it runs, with why.
      "goto-row-action::archive",
      "goto-row-action::stop",
    ]);
    expect(ids.at(-1)).toBe("goto-row-s2");
    // On its page already: no "Open its page".
    expect(ids).not.toContain("goto-row-action::open");
    const stop = options()[9]!;
    expect(stop.textContent).toContain("Stop this session");
    expect(stop.querySelector("kbd")?.textContent).toBe("⌘.");
    expect(stop.querySelector("svg")?.getAttribute("aria-hidden")).toBe("true");
    expect(options()[2]!.querySelector("kbd")?.textContent).toBe("⌘⇧H");
    expect(input.getAttribute("placeholder")).toBe("Act on login-fix, or search…");
  });

  it("a greyed action says why and does nothing; Enter on another runs it and closes", () => {
    const host = appHost();
    const { options, input, onClose } = open(live(), host);
    const carry = options().find((option) => option.getAttribute("data-testid") === "goto-row-action::continue")!;
    expect(carry.getAttribute("aria-disabled")).toBe("true");
    expect(carry.textContent).toContain("It has no conversation to carry over yet");
    fireEvent.click(carry);
    expect(host.continueSession).not.toHaveBeenCalled();
    expect(onClose).not.toHaveBeenCalled();
    // The first option is Go to it: Enter runs it.
    fireEvent.keyDown(input, { key: "Enter" });
    expect(host.focusSession).toHaveBeenCalledTimes(1);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("typing narrows the actions and finds projects", () => {
    const host = appHost();
    const { options, input } = open(live(), host);
    fireEvent.change(input, { target: { value: "alpha" } });
    const ids = options().map((option) => option.getAttribute("data-testid"));
    expect(ids).toContain("goto-row-project::p1");
    expect(ids.some((id) => id?.startsWith("goto-row-action::"))).toBe(false);
    fireEvent.change(input, { target: { value: "stop" } });
    // The action first; settings about stopping follow it (AJ-E2901).
    expect(options().map((option) => option.getAttribute("data-testid"))[0]).toBe("goto-row-action::stop");
    expect(options().filter((option) => option.getAttribute("data-testid")?.startsWith("goto-row-action::"))).toHaveLength(1);
    fireEvent.change(input, { target: { value: "alp" } });
    fireEvent.click(within(document.body).getByText("/w/alpha").closest("li")!);
    expect(host.openProjectById).toHaveBeenCalledWith("p1");
  });

  it("an ended session keeps Go to it and Stop, greyed with why (D-178); nothing selected, no actions", () => {
    const ended = open(live({ status: "finished" }), appHost());
    for (const [id, why] of [["focus", "It has ended, so it isn't open anywhere"], ["stop", "It has already ended"]] as const) {
      const option = ended.options().find((one) => one.getAttribute("data-testid") === `goto-row-action::${id}`)!;
      expect(option.getAttribute("aria-disabled")).toBe("true");
      expect(option.textContent).toContain(why);
    }
    cleanup();
    const none = open(null, appHost());
    expect(none.options().map((option) => option.getAttribute("data-testid"))).toEqual(["goto-row-s2"]);
    expect(none.input.getAttribute("placeholder")).toBe("Search sessions, tasks, pools, usage, apps and projects, or type what to do…");
  });
});
