/**
 * D-25 vitest — first run: what's already here (grouped, preselected,
 * one button), the sign-in list (one row each, Sign in to all), and the
 * platform's computer access (polled; skipped when the OS needs none).
 * AJ-E1022: a fresh account (a free name filled in → the same sign-in)
 * and a folder (the picker → a check of what's in it → a copy), which
 * replaced the old account wizard.
 */
import { act, cleanup, fireEvent, render, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { FirstRun, freeLabel, groupOf, groupsFor, labelOf, outcomeWords, plainImportError, preselected, usedWords } from "./FirstRun";
import type { DiscoveredInfo } from "../types/generated/DiscoveredInfo";
import { foundWords } from "./firstRunScan";
import { refreshSignIns, resetSignInsForTests } from "../lib/sign-ins-store";

// xterm needs a real browser; the step shows whatever terminal view it gets.
vi.mock("../components/TerminalView", () => ({
  TerminalView: ({ id }: { id: string }) => <div data-testid={`terminal-${id}`} />,
}));

/** AJ-E1545: the placement waits under More options on first run. */
function openMore(): void {
  const fold = document.querySelector<HTMLButtonElement>("[data-testid=first-run-more-options] button[aria-expanded=false]");
  if (fold) fireEvent.click(fold);
}

const w = () => window as unknown as Record<string, unknown>;
const NOW = Math.floor(Date.now() / 1000);

function found(path: string, origin: string, extra: Partial<DiscoveredInfo> = {}): DiscoveredInfo {
  return {
    harness: "claude-code",
    path,
    origin,
    login: "logged_in",
    bytes: 1000,
    last_used_secs: NOW - 3600,
    managed: false,
    notes: [],
    signals: [origin],
    inference: {
      purpose: "Main",
      purpose_confidence: "likely",
      login: "signed-in",
      login_confidence: "found",
      activity: "active",
      activity_confidence: "found",
      activity_words: "Active this week",
      keychain_bound: false,
    },
    ...extra,
  } as DiscoveredInfo;
}

const PROFILES = "/Users/you/Library/Application Support/ClaudeCodeProfiles";
const SCAN = {
  installs: [
    found("/Users/you/.claude", "vendor-default"),
    found(`${PROFILES}/work-a`, "manager-tool", { last_used_secs: NOW - 60 }),
    found(`${PROFILES}/acme-max`, "manager-tool"),
    found("/Users/you/.claude-old", "home-pattern", { login: "logged_out", last_used_secs: NOW - 90 * 86_400 }),
    found(`${PROFILES}/already`, "manager-tool", { managed: true }),
  ],
  probes: [{ label: "Desktop apps", health: "ok", detail: "Claude", reason: null }],
  seeds: [],
  desktop_apps: [],
  cancelled: false,
};

afterEach(cleanup);
beforeEach(() => {
  for (const key of Object.keys(w()).filter((key) => key.startsWith("__AIJ_"))) delete w()[key];
  w().__AIJ_SCAN_REPORT__ = SCAN;
});

describe("D-25 first run — the pure rules", () => {
  it("groups by kind of setup — profiles, the default, others — not by tool", () => {
    expect(groupOf(SCAN.installs[0]!)).toBe("claude-code:default");
    expect(groupOf(SCAN.installs[1]!)).toBe("claude-code:profiles");
    expect(groupOf(found(`${PROFILES}/x`, "env-override"))).toBe("claude-code:profiles");
    expect(groupOf(found("/Users/you/.claude-work", "env-override"))).toBe("claude-code:other");
    expect(groupOf(SCAN.installs[3]!)).toBe("claude-code:other");
  });

  it("names: the default ~/.claude reads 'Default' (it isn't only the terminal's); others keep their folder name", () => {
    expect(labelOf(SCAN.installs[0]!)).toBe("Default");
    expect(labelOf(SCAN.installs[1]!)).toBe("work-a");
    expect(labelOf(SCAN.installs[3]!)).toBe("claude-old");
  });

  it("preselects what's signed in or used in 30 days, never what's already in", () => {
    expect(preselected(SCAN.installs[1]!, NOW)).toBe(true);
    expect(preselected(SCAN.installs[3]!, NOW)).toBe(false);
    expect(preselected(SCAN.installs[4]!, NOW)).toBe(false);
  });

  it("says where a setup is open right now, from the running processes", () => {
    expect(usedWords(found("/Users/you/.claude", "vendor-default", { in_use: ["desktop"] }), NOW)).toBe("Open in the Claude app");
    expect(usedWords(found("/x", "home-pattern", { in_use: ["terminal"] }), NOW)).toBe("Running in a terminal");
    expect(usedWords(found("/x", "home-pattern", { in_use: ["desktop", "terminal"] }), NOW)).toBe("Open in the Claude app and a terminal");
  });

  it("an import error drops the internal path prefix; the row already names the setup", () => {
    expect(
      plainImportError(
        "account directory error at /Users/you/Library/Application Support/AI Juggler/accounts/claude-code/x/skills/a: cannot copy skills/a — the partial import was removed",
      ),
    ).toBe("Cannot copy skills/a — the partial import was removed");
    expect(plainImportError("Disk full — this one couldn't be copied.")).toBe("Disk full — this one couldn't be copied.");
  });

  // AJ-E1525: the titles are each tool's own (its spec), so Claude's words
  // never reach another tool's groups (review of #72), and a tool no spec
  // describes gets one neutral group.
  it("group titles come from each tool's spec, Claude's words only for Claude Code", () => {
    const titles = (tool: string) => groupsFor([tool]).map((group) => group.title);
    expect(titles("claude-code")).toEqual(["Your Claude profiles", "The default app", "Other Claude Code apps"]);
    expect(titles("codex")).toEqual(["Codex"]);
    expect(titles("acme")).toEqual(["acme apps"]);
  });

  it("the result line says what came in, what didn't and what already was", () => {
    const base = { stopped: false, done: 0, waiting: 0, failed: 0, already: [] as string[] };
    expect(outcomeWords({ ...base, done: 5, failed: 1 })).toBe("5 brought in. 1 couldn't come in.");
    expect(outcomeWords({ ...base, failed: 2 })).toBe("2 couldn't come in.");
    expect(outcomeWords({ ...base, stopped: true, done: 1, waiting: 2 })).toBe("Stopped. 1 brought in, 2 still to go.");
    expect(outcomeWords({ ...base, already: ["work-a", "work-b"] })).toBe("2 were already in AI Juggler.");
    expect(outcomeWords({ ...base, done: 2, already: ["Default"] })).toBe("2 brought in. Default was already in AI Juggler.");
  });

  it("says how recently each was used in plain words", () => {
    expect(usedWords(SCAN.installs[1]!, NOW)).toBe("In use now");
    expect(usedWords(SCAN.installs[0]!, NOW)).toBe("Used today");
    expect(usedWords(found("/x", "home-pattern", { last_used_secs: NOW - 3 * 86_400 }), NOW)).toBe("Used 3 days ago");
  });
});

describe("D-25 first run — the flow", () => {
  const renderIt = (props: Partial<Parameters<typeof FirstRun>[0]> = {}) =>
    render(
      <FirstRun
        mode={props.mode}
        onDone={props.onDone ?? (() => null)}
        onAccountsChanged={props.onAccountsChanged}
        openLoginTerminal={props.openLoginTerminal ?? (() => null)}
      />,
    );

  it("AJ-E1545 Your apps: asks in the user's words, one group per tool, plain status words, one button that counts the picks", async () => {
    const { findByTestId, getByTestId, getByRole, getAllByTestId } = renderIt();
    const list = await findByTestId("first-run-found");
    expect(list.textContent).toContain("Which AI apps do you use?");
    expect(list.textContent).toContain("Nothing is copied or changed: they keep working exactly as now.");
    const group = getByTestId("first-run-group-claude-code");
    for (const name of ["work-a", "Default", "claude-old"]) expect(group.textContent).toContain(name);
    expect(list.textContent).toContain("Already in AI Juggler");
    // No confidence badges and no folder paths up front.
    expect(list.querySelectorAll("[data-testid=first-run-confidence]")).toHaveLength(0);
    expect(getAllByTestId("first-run-status").map((line) => line.textContent)).toContain("Not signed in: you can sign in later · Used 90 days ago");
    expect(getByTestId("first-run-bring-in").textContent).toBe("Bring in 3 apps");
    fireEvent.click(getByRole("checkbox", { name: /claude-old/ }));
    expect(getByTestId("first-run-bring-in").textContent).toBe("Bring in 4 apps");
    // The group's All: every one ticked, so it unticks them all, then ticks them again.
    fireEvent.click(getByTestId("first-run-all-claude-code"));
    expect(getByTestId("first-run-bring-in").textContent).toBe("Bring in 0 apps");
    fireEvent.click(getByTestId("first-run-all-claude-code"));
    expect(getByTestId("first-run-bring-in").textContent).toBe("Bring in 4 apps");
    // The providers' terms are never shown open (PAT-SER-7).
    const terms = getByTestId("first-run-terms");
    expect(within(terms).getByRole("button", { name: "Providers’ terms" }).getAttribute("aria-expanded")).toBe("false");
  });

  it("shows where it looked, closed until opened, in the page (F33)", async () => {
    const { findByTestId, getByTestId } = renderIt();
    const toggle = await findByTestId("first-run-looked-toggle");
    // PAT-SER-7: closed by default, and not in the sticky foot (it opened below the fold there).
    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    expect(toggle.closest("[data-testid=first-run-actions]")).toBeNull();
    expect(getByTestId("first-run-looked-list").closest("[hidden]")).not.toBeNull();
    fireEvent.click(toggle);
    expect(toggle.getAttribute("aria-expanded")).toBe("true");
    const list = getByTestId("first-run-looked-list");
    expect(list.closest("[hidden]")).toBeNull();
    expect(list.textContent).toBe("Desktop apps: Claude");
  });

  it("says plainly when a place couldn't be fully checked (F33)", async () => {
    w().__AIJ_SCAN_REPORT__ = {
      ...SCAN,
      probes: [{ label: "Your shell settings", health: "partial", detail: "2 found", reason: "1 points at a folder that is gone" }],
    };
    const { findByTestId, getByTestId } = renderIt();
    fireEvent.click(await findByTestId("first-run-looked-toggle"));
    expect(getByTestId("first-run-looked-list").textContent).toBe("Your shell settings: 2 foundPartly checked: 1 points at a folder that is gone");
  });

  it("copies: brings them in, then lists each sign-in once, with Sign in to all", async () => {
    const opened: string[] = [];
    const { findByTestId, getByTestId, findAllByTestId } = renderIt({
      openLoginTerminal: (_id, title) => opened.push(title),
    });
    await findByTestId("first-run-found");
    openMore();
    fireEvent.click(within(getByTestId("first-run-placement-copy")).getByRole("radio"));
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    const signin = await findByTestId("first-run-signin");
    const rows = await findAllByTestId("first-run-signin-row");
    expect(rows.length).toBeGreaterThan(0);
    expect(signin.textContent).toMatch(/Sign in to \d+ apps?\./);
    expect(signin.textContent).toContain("Each opens its own sign-in page; AI Juggler never sees your password");
    const all = within(signin).queryByRole("button", { name: /Sign in to all/ });
    if (rows.length > 1) expect(all).not.toBeNull();
    await act(async () => {
      fireEvent.click(within(rows[0]!).getByRole("button", { name: /^Sign in/ }));
    });
    await waitFor(() => expect(opened.length).toBe(1));
    expect(opened[0]).toMatch(/^Sign in · /);
  });

  it("computer access: Allow asks the system, the entry flips to Allowed, Continue goes on", async () => {
    const onDone = vi.fn();
    const { findByTestId, getByTestId } = renderIt({ onDone });
    await findByTestId("first-run-found");
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    const access = await findByTestId("first-run-access");
    // Screen Recording isn't asked for while no tool can show a preview.
    expect(access.textContent).toContain("One optional permission makes it smoother.");
    expect(access.textContent).not.toContain("Screen Recording");
    await act(async () => {
      fireEvent.click(within(getByTestId("first-run-access-focus")).getByRole("button", { name: /^Allow/ }));
    });
    await waitFor(() => expect(getByTestId("first-run-access-focus").textContent).toContain("Allowed"));
    expect(w().__AIJ_OS_ACCESS_CALLS__).toEqual(["request:focus"]);
    fireEvent.click(getByTestId("first-run-start"));
    // D-97 (2): access is the last step; Continue finishes.
    expect(onDone).toHaveBeenCalledOnce();
  });

  it("an entry already declined offers its settings pane instead of a prompt", async () => {
    w().__AIJ_OS_ACCESS__ = [
      {
        id: "focus",
        title: "Jump to a session's own window",
        why: "Brings the right window forward.",
        system_name: "Accessibility and Automation",
        status: "not_allowed",
        action: "settings",
        note: null,
      },
    ];
    const { findByTestId, getByTestId } = renderIt();
    await findByTestId("first-run-found");
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    const entry = await findByTestId("first-run-access-focus");
    await act(async () => {
      fireEvent.click(within(entry).getByRole("button", { name: /Open System Settings/ }));
    });
    expect(w().__AIJ_OS_ACCESS_CALLS__).toEqual(["settings:focus"]);
  });

  it("where the OS needs nothing, there is no access step", async () => {
    w().__AIJ_OS_ACCESS__ = [];
    const onDone = vi.fn();
    const { findByTestId, getByTestId, queryByText } = renderIt({ onDone });
    await findByTestId("first-run-found");
    expect(queryByText("Computer access")).toBeNull();
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    await waitFor(() => expect(onDone).toHaveBeenCalledOnce());
  });

  it("ADR-0018: uses them where they are by default — the choice is in view, and signed-in setups stay signed in", async () => {
    w().__AIJ_OS_ACCESS__ = [];
    const onDone = vi.fn();
    const { findByTestId, getByTestId, queryByTestId } = renderIt({ onDone });
    const found = await findByTestId("first-run-found");
    openMore();
    const inPlace = within(getByTestId("first-run-placement-in_place")).getByRole("radio") as HTMLInputElement;
    openMore();
    const copy = within(getByTestId("first-run-placement-copy")).getByRole("radio") as HTMLInputElement;
    expect(inPlace.checked).toBe(true);
    expect(copy.checked).toBe(false);
    expect(found.textContent).toContain("Nothing is copied or changed");
    fireEvent.click(copy);
    expect(found.textContent).toContain("makes its own copy of each");
    fireEvent.click(inPlace);
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    // Nothing to sign in to: straight on (no access step on this OS).
    await waitFor(() => expect(onDone).toHaveBeenCalledOnce());
    expect(queryByTestId("first-run-signin")).toBeNull();
  });

  it("Codex added on its own offers the same choice, worded for Codex (ADR-0018)", async () => {
    w().__AIJ_SCAN_REPORT__ = { ...SCAN, installs: [found("/Users/you/.codex", "vendor-default", { harness: "codex" } as Partial<DiscoveredInfo>)] };
    const bridge = await import("../lib/ipc/account-import");
    const spy = vi.spyOn(bridge, "accountImport");
    const onDone = vi.fn();
    const { findByTestId, getByTestId, queryByTestId } = render(<FirstRun mode="add" provider="codex" onDone={onDone} openLoginTerminal={() => null} />);
    const list = await findByTestId("first-run-found");
    openMore();
    const inPlace = within(getByTestId("first-run-placement-in_place")).getByRole("radio") as HTMLInputElement;
    expect(inPlace.checked).toBe(true);
    openMore();
    expect(getByTestId("first-run-placement-in_place").textContent).toContain("as when you run Codex yourself");
    expect(list.textContent).not.toContain("Claude app");
    // One setup: worded for one (0.0.11 walk).
    expect(list.textContent).toContain("AI Juggler uses it where it is");
    expect(list.textContent).not.toContain("Pick the ones");
    openMore();
    expect(getByTestId("first-run-placement-in_place").textContent).toContain("Use it where it is");
    openMore();
    expect(getByTestId("first-run-placement-copy").textContent).toContain("Make a separate copy");
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    expect(spy.mock.calls.map((call) => [call[0], call[6]])).toEqual([["codex", true]]);
    // Adding later never asks for computer access again (first run did).
    await waitFor(() => expect(onDone).toHaveBeenCalledOnce());
    expect(queryByTestId("first-run-access")).toBeNull();
    spy.mockRestore();
  });

  it("adding an app for one tool with several setups found ticks none (AJ-E3514 F5)", async () => {
    w().__AIJ_SCAN_REPORT__ = SCAN;
    const { findByTestId, getAllByTestId } = render(<FirstRun mode="add" provider="claude-code" onDone={() => undefined} openLoginTerminal={() => null} />);
    await findByTestId("first-run-found");
    const rows = getAllByTestId("first-run-row").filter((row) => within(row).queryByRole("checkbox"));
    expect(rows.length).toBeGreaterThan(1);
    expect(rows.every((row) => !within(row).getByRole<HTMLInputElement>("checkbox").checked)).toBe(true);
  });

  it("one failing never blocks the rest: Continue with the ones that came in", async () => {
    w().__AIJ_IMPORT_FAIL_PATHS__ = ["work-a"];
    const { findByTestId, getByTestId, queryByTestId } = renderIt();
    await findByTestId("first-run-found");
    openMore();
    fireEvent.click(within(getByTestId("first-run-placement-copy")).getByRole("radio"));
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    const outcome = await findByTestId("first-run-outcome");
    expect(outcome.textContent).toContain("2 brought in. 1 couldn't come in.");
    expect(within(getByTestId("first-run-failed")).getByText("work-a")).toBeTruthy();
    expect(queryByTestId("first-run-bring-in")).toBeNull();
    await act(async () => {
      fireEvent.click(getByTestId("first-run-continue"));
    });
    // The two copies that came in go on to their sign-ins.
    expect((await findByTestId("first-run-signin")).textContent).toMatch(/sign-in/);
    expect((await findByTestId("first-run-signin")).textContent).not.toContain("work-a");
  });

  it("Try again retries only the failed ones and keeps the others' sign-ins", async () => {
    w().__AIJ_IMPORT_FAIL_PATHS__ = ["work-a"];
    const { findByTestId, getByTestId, findAllByTestId } = renderIt();
    await findByTestId("first-run-found");
    openMore();
    fireEvent.click(within(getByTestId("first-run-placement-copy")).getByRole("radio"));
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    await findByTestId("first-run-outcome");
    w().__AIJ_IMPORT_FAIL_PATHS__ = [];
    await act(async () => {
      fireEvent.click(getByTestId("first-run-retry"));
    });
    await findByTestId("first-run-signin");
    expect(await findAllByTestId("first-run-signin-row")).toHaveLength(3);
  });

  it("a failed copy can come in where it is instead", async () => {
    w().__AIJ_IMPORT_FAIL_PATHS__ = ["work-a"];
    const { findByTestId, getByTestId, findAllByTestId } = renderIt();
    await findByTestId("first-run-found");
    openMore();
    fireEvent.click(within(getByTestId("first-run-placement-copy")).getByRole("radio"));
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    await findByTestId("first-run-outcome");
    await act(async () => {
      fireEvent.click(getByTestId("first-run-use-in-place"));
    });
    // work-a is in, signed in where it is; the two copies still sign in.
    await findByTestId("first-run-signin");
    expect(await findAllByTestId("first-run-signin-row")).toHaveLength(2);
  });

  it("Stop (Close or Esc while bringing in) finishes the one in progress and keeps what came in", async () => {
    // The first import is held until Stop is pressed: no timer to race.
    let release!: () => void;
    const held = new Promise<void>((resolve) => {
      release = resolve;
    });
    w().__AIJ_IMPORT_GATE__ = () => held;
    const onDone = vi.fn();
    const { findByTestId, getByTestId } = renderIt({ onDone });
    await findByTestId("first-run-found");
    act(() => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    const close = getByTestId("first-run-close");
    await waitFor(() => expect(close.textContent).toBe("Stop"));
    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => expect(close.textContent).toBe("Stopping after this one…"));
    await act(async () => {
      release();
    });
    const outcome = await findByTestId("first-run-outcome");
    expect(outcome.textContent).toContain("Stopped. 1 brought in, 2 still to go.");
    expect(onDone).not.toHaveBeenCalled();
    expect(close.textContent).toBe("Not now");
    // Focus moves in an effect after the outcome paints: a loaded full run
    // can look between the two, so wait for it rather than read it once.
    await waitFor(() => expect(document.activeElement).toBe(getByTestId("first-run-continue")));
    await act(async () => {
      fireEvent.click(getByTestId("first-run-rest"));
    });
    // The other two come in, then it goes on (in place: no sign-ins).
    expect(await findByTestId("first-run-access")).toBeTruthy();
  });

  it("a setup already in AI Juggler (as a copy) isn't called brought in", async () => {
    w().__AIJ_IMPORT_DUPLICATE_LABEL__ = "work-a, a copy";
    const { findByTestId, getByTestId, getAllByText } = renderIt();
    await findByTestId("first-run-found");
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    await waitFor(() => expect(getAllByText("Already in AI Juggler").length).toBeGreaterThan(0));
    expect((await findByTestId("first-run-outcome")).textContent).toContain("were already in AI Juggler.");
  });

  it("add mode (Accounts › Add account): closable, labelled, the same list", async () => {
    const onDone = vi.fn();
    const { findByTestId, getByTestId } = render(
      <FirstRun mode="add" onDone={onDone} openLoginTerminal={() => null} />,
    );
    expect((await findByTestId("first-run-found")).textContent).toContain("You already have 5 Claude Code apps");
    expect(getByTestId("first-run").getAttribute("aria-label")).toBe("Add apps");
    fireEvent.click(getByTestId("first-run-close"));
    expect(onDone).toHaveBeenCalledOnce();
  });

  it("first run can be left too — Not now, or Escape — in both modes (0.0.7 dogfood)", async () => {
    const onDone = vi.fn();
    const first = renderIt({ onDone });
    await first.findByTestId("first-run-found");
    const close = first.getByTestId("first-run-close");
    expect(close.textContent).toBe("Not now");
    fireEvent.click(close);
    expect(onDone).toHaveBeenCalledTimes(1);
    fireEvent.keyDown(window, { key: "Escape" });
    expect(onDone).toHaveBeenCalledTimes(2);
    cleanup();

    const onAddDone = vi.fn();
    const add = render(
      <FirstRun mode="add" onDone={onAddDone} openLoginTerminal={() => null} />,
    );
    await add.findByTestId("first-run-found");
    fireEvent.keyDown(window, { key: "Escape" });
    expect(onAddDone).toHaveBeenCalledOnce();
  });

  it("an Escape a popover inside already handled leaves the screen open", async () => {
    const onDone = vi.fn();
    const { findByTestId } = render(
      <FirstRun mode="add" onDone={onDone} openLoginTerminal={() => null} />,
    );
    await findByTestId("first-run-found");
    const event = new KeyboardEvent("keydown", { key: "Escape", cancelable: true });
    event.preventDefault();
    window.dispatchEvent(event);
    expect(onDone).not.toHaveBeenCalled();
  });

  it("add mode with nothing new to bring in goes straight to a fresh account", async () => {
    w().__AIJ_SCAN_REPORT__ = { ...SCAN, installs: [found(`${PROFILES}/already`, "manager-tool", { managed: true })] };
    const { findByTestId, queryByRole } = render(<FirstRun mode="add" onDone={() => null} openLoginTerminal={() => null} />);
    // AJ-E3619: a page of its own, its header naming it.
    expect((await findByTestId("first-run-fresh-page")).querySelector("h1")?.textContent).toBe("Add a fresh app");
    // Nothing to go back to; a folder is still one link away.
    expect(queryByRole("button", { name: "Back" })).toBeNull();
    expect(queryByRole("button", { name: "Import from a folder instead…" })).not.toBeNull();
  });

  it("everything already allowed: no access step", async () => {
    w().__AIJ_OS_ACCESS__ = [
      { id: "focus", title: "Jump", why: "Why", system_name: "Accessibility", status: "allowed", action: "none", note: null },
    ];
    const onDone = vi.fn();
    const { findByTestId, getByTestId } = renderIt({ onDone });
    await findByTestId("first-run-found");
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    await waitFor(() => expect(onDone).toHaveBeenCalledOnce());
  });

  it("nothing found: a plain start, and Add an account opens the fresh step", async () => {
    w().__AIJ_SCAN_REPORT__ = { ...SCAN, installs: [], probes: [] };
    const { findByTestId, getByRole } = renderIt();
    expect((await findByTestId("first-run-found")).textContent).toContain("No Claude Code apps found yet.");
    fireEvent.click(getByRole("button", { name: "Add an app" }));
    expect(await findByTestId("first-run-fresh")).toBeTruthy();
  });

  it("a scan that fails says so, never \"none found\", and can be run again", async () => {
    w().__AIJ_SCAN_FAILS__ = "The scan timed out.";
    const { findByTestId, getByTestId } = renderIt();
    const step = await findByTestId("first-run-found");
    expect(step.textContent).toContain("AI Juggler couldn't look for your apps.");
    expect(step.textContent).toContain("The scan timed out. Try again, or add an app or import a folder yourself.");
    expect(step.textContent).not.toContain("No Claude Code apps found yet.");
    delete w().__AIJ_SCAN_FAILS__;
    fireEvent.click(getByTestId("first-run-scan-again"));
    await waitFor(() => expect(getByTestId("first-run-found").textContent).toContain("Which AI apps do you use?"));
    expect(getByTestId("first-run-found").textContent).not.toContain("couldn't look");
  });

  it("a failure without a full stop still reads as a sentence", () => {
    expect(foundWords("Read-only test bridge — not available", 0, "Claude Code", "Claude Code", false, "claude-code").lead).toBe(
      "Read-only test bridge — not available. Try again, or add an app or import a folder yourself.",
    );
  });
});

describe("AJ-E1022 a fresh account", () => {
  it("a free name: the tool's name, numbered past the ones taken", () => {
    expect(freeLabel("Claude Code", ["Work"])).toBe("Claude Code");
    expect(freeLabel("Claude Code", ["claude code", "Claude Code 2"])).toBe("Claude Code 3");
  });

  it("name it (filled in), Create and sign in, then the one sign-in row", async () => {
    w().__AIJ_FIXTURE__ = undefined;
    const changed = vi.fn();
    const opened: string[] = [];
    const selects: boolean[] = [];
    const { findByTestId, getByRole, getByTestId, findAllByTestId } = render(
      <FirstRun mode="add" onDone={() => null} onAccountsChanged={changed} openLoginTerminal={(_id, title, options) => (opened.push(title), selects.push(options?.select ?? true))} />,
    );
    await findByTestId("first-run-found");
    fireEvent.click(getByRole("button", { name: "Set up a new app instead" }));
    const name = (await findByTestId("first-run-fresh-name")) as HTMLInputElement;
    await waitFor(() => expect(name.value).toMatch(/^Claude Code/));
    expect(document.activeElement).toBe(name);
    fireEvent.change(name, { target: { value: "Side project" } });
    await act(async () => {
      fireEvent.click(getByTestId("first-run-fresh-create"));
    });
    const rows = await findAllByTestId("first-run-signin-row");
    expect(rows).toHaveLength(1);
    expect(rows[0]!.textContent).toContain("Side project");
    expect(changed).toHaveBeenCalledOnce();
    await act(async () => {
      fireEvent.click(within(rows[0]!).getByRole("button", { name: /^Sign in/ }));
    });
    await waitFor(() => expect(opened).toEqual(["Sign in · Side project"]));
    // 0.4.1: the sign-in shows in this step (it used to open behind it).
    expect(await findByTestId("first-run-signin-terminal")).toBeTruthy();
    expect(rows[0]!.textContent).toContain("Finish signing in below");
    expect(selects).toEqual([false]); // the window behind doesn't switch to it
  });

  it("a sign-in that ends with an API key flips the row to signed in (rc17 walk)", async () => {
    const { findByTestId, getByRole, getByTestId, findAllByTestId } = render(<FirstRun mode="add" onDone={() => null} openLoginTerminal={() => null} />);
    await findByTestId("first-run-found");
    fireEvent.click(getByRole("button", { name: "Set up a new app instead" }));
    fireEvent.change(await findByTestId("first-run-fresh-name"), { target: { value: "Keyed" } });
    await act(async () => {
      fireEvent.click(getByTestId("first-run-fresh-create"));
    });
    const rows = await findAllByTestId("first-run-signin-row");
    await act(async () => {
      fireEvent.click(within(rows[0]!).getByRole("button", { name: /^Sign in/ }));
    });
    expect(rows[0]!.textContent).toContain("Finish signing in below");
    Reflect.set(window, "__AIJ_LOGIN_STATE__", "api_key");
    try {
      await waitFor(() => expect(rows[0]!.textContent).toContain("Signed in with an API key"));
      expect(within(rows[0]!).queryByRole("button", { name: /^Sign in|^Open again/ })).toBeNull();
    } finally {
      Reflect.deleteProperty(window, "__AIJ_LOGIN_STATE__");
    }
  });

  it("an empty name can't be created", async () => {
    const { findByTestId, getByRole, getByTestId } = render(<FirstRun mode="add" onDone={() => null} openLoginTerminal={() => null} />);
    await findByTestId("first-run-found");
    fireEvent.click(getByRole("button", { name: "Set up a new app instead" }));
    fireEvent.change(await findByTestId("first-run-fresh-name"), { target: { value: "  " } });
    expect((getByTestId("first-run-fresh-create") as HTMLButtonElement).disabled).toBe(true);
  });
});

describe("AJ-E1022 another folder", () => {
  const INSPECT = {
    total_bytes: 46_000_000,
    file_count: 128,
    folders: [
      { name: "projects/", bytes: 40_000_000 },
      { name: "settings.json", bytes: 60 },
    ],
    truncated: false,
    reading: null,
    ceiling_bytes: 2_000_000_000,
    is_config: true,
    already_managed: false,
    login: "logged_in",
    keychain_bound: true,
  };
  const openFolder = async () => {
    const view = render(<FirstRun mode="add" onDone={onDone} openLoginTerminal={() => null} />);
    await view.findByTestId("first-run-found");
    await act(async () => {
      fireEvent.click(view.getByRole("button", { name: "Add from another folder…" }));
    });
    return view;
  };
  let onDone = vi.fn();
  beforeEach(() => {
    onDone = vi.fn();
    w().__AIJ_PICK_DIRECTORY__ = "/Users/you/old-claude";
    w().__AIJ_SOURCE_INSPECT__ = INSPECT;
  });

  it("a new app's sign-in keeps its step's name, has one Sign in later and a Stop, and says when it didn't finish (F29)", async () => {
    const opened: string[] = [];
    const view = render(<FirstRun mode="add" onDone={onDone} openLoginTerminal={(id) => opened.push(id)} />);
    await view.findByTestId("first-run-found");
    await act(async () => {
      fireEvent.click(view.getByRole("button", { name: "Add from another folder…" }));
    });
    await act(async () => {
      fireEvent.click(await view.findByTestId("first-run-folder-bring-in"));
    });
    const [row] = await view.findAllByTestId("first-run-signin-row");
    const marks = within(view.getByLabelText("First-run steps")).getAllByRole("listitem").map((item) => item.textContent?.replace(/^\d|✓|Done: /, ""));
    expect(marks[0]).toBe("Check the folder");
    expect(marks).not.toContain("Bring in your apps");
    // One app: the step's own Sign in later, none in the row's ⋯ as well.
    fireEvent.click(within(row!).getByRole("button", { name: /^More for/ }));
    expect(view.getAllByRole("button", { name: /later/i }).map((button) => button.textContent)).toEqual(["Sign in later"]);
    await act(async () => {
      fireEvent.click(within(row!).getByRole("button", { name: /^Sign in/ }));
    });
    await waitFor(() => expect(opened).toHaveLength(1));
    // While it runs the card has a Stop.
    expect(await within(row!).findByTestId("sign-in-stop")).toBeTruthy();
    // Ended: the row says so, and only the card's Try again starts it again.
    try {
      window.__AIJ_SIGN_INS__ = [{ id: opened[0]!, account_id: "a", tool: "claude-code", title: "Sign in", state: "ended", page_host: null, code: null, pastes_code: false, last_lines: [], started_at: 0 }];
      await act(async () => {
        await refreshSignIns();
      });
      await waitFor(() => expect(within(row!).getByText("Sign-in ended before it finished")).toBeTruthy());
      expect(row!.textContent).toContain("Didn't finish");
      expect(row!.textContent).not.toContain("Finish signing in below");
      expect(within(row!).queryByRole("button", { name: /^Open again/ })).toBeNull();
      expect(within(row!).getByRole("button", { name: "Try again" })).toBeTruthy();
    } finally {
      delete window.__AIJ_SIGN_INS__;
      resetSignInsForTests();
    }
  });

  it("the picker cancelled changes nothing", async () => {
    delete w().__AIJ_PICK_DIRECTORY__;
    const view = await openFolder();
    expect(view.queryByTestId("first-run-folder")).toBeNull();
    expect(view.getByTestId("first-run-found")).toBeTruthy();
  });

  it("checks what's in it before copying: size, sign-in, the Keychain note, the breakdown on request", async () => {
    const view = await openFolder();
    const check = await view.findByTestId("first-run-folder-check");
    await waitFor(() => expect(check.textContent).toContain("128 files · 46 MB"));
    expect(check.textContent).toContain("~/old-claude");
    expect(check.textContent).toContain("Signed in");
    expect(view.getByTestId("first-run-folder-keychain").textContent).toContain("macOS Keychain");
    expect(view.getByTestId("source-breakdown").textContent).toContain("projects/");
    expect((view.getByTestId("first-run-folder-name") as HTMLInputElement).value).toBe("old-claude");
  });

  it("Bring it in copies it and asks for the sign-in the Keychain needs", async () => {
    const view = await openFolder();
    await act(async () => {
      fireEvent.click(await view.findByTestId("first-run-folder-bring-in"));
    });
    const rows = await view.findAllByTestId("first-run-signin-row");
    expect(rows).toHaveLength(1);
    expect(rows[0]!.textContent).toContain("old-claude");
  });

  it("too large: settings only, or a fresh account — nothing else", async () => {
    w().__AIJ_SOURCE_INSPECT__ = { ...INSPECT, total_bytes: 40_000_000_000 };
    const view = await openFolder();
    expect((await view.findByTestId("first-run-folder-large")).textContent).toContain("Bring in the settings only");
    expect(view.getByTestId("first-run-folder-bring-in").textContent).toBe("Bring in settings only");
    fireEvent.click(view.getByRole("button", { name: "Set up a new app instead" }));
    expect(await view.findByTestId("first-run-fresh")).toBeTruthy();
  });

  it("not a setup: says so plainly and offers another folder, no Bring it in", async () => {
    w().__AIJ_SOURCE_INSPECT__ = { ...INSPECT, is_config: false };
    const view = await openFolder();
    const alert = await view.findByTestId("source-not-config");
    expect(alert.getAttribute("role")).toBe("alert");
    expect(alert.textContent).toContain("doesn't look like a Claude Code app's folder");
    expect(view.queryByTestId("first-run-folder-bring-in")).toBeNull();
    expect(view.getByTestId("first-run-folder-again")).toBeTruthy();
  });

  it("already brought in: the error names it, and Done closes", async () => {
    w().__AIJ_IMPORT_DUPLICATE_LABEL__ = "Work";
    const view = await openFolder();
    await act(async () => {
      fireEvent.click(await view.findByTestId("first-run-folder-bring-in"));
    });
    const dup = await view.findByTestId("first-run-folder-duplicate");
    expect(dup.textContent).toContain("Already imported as “Work”");
    // 0.5.1 critique: Bring it in can only fail again, so it leaves.
    expect(view.queryByTestId("first-run-folder-bring-in")).toBeNull();
    fireEvent.click(within(dup).getByRole("button", { name: "Done" }));
    expect(onDone).toHaveBeenCalledOnce();
  });

  it("moved or gone since the pick: says so, and the picker is one click away", async () => {
    w().__AIJ_IMPORT_ERROR__ = { code: "io", retryable: false, user_message: "/Users/you/old-claude does not exist" };
    const view = await openFolder();
    await act(async () => {
      fireEvent.click(await view.findByTestId("first-run-folder-bring-in"));
    });
    expect((await view.findByTestId("first-run-folder-moved")).textContent).toContain("That folder moved or is gone.");
    expect(view.queryByTestId("first-run-folder-bring-in")).toBeNull();
    w().__AIJ_PICK_DIRECTORY__ = "/Users/you/other-claude";
    delete w().__AIJ_IMPORT_ERROR__;
    await act(async () => {
      fireEvent.click(view.getByTestId("first-run-folder-again"));
    });
    await waitFor(() => expect(view.getByTestId("first-run-folder-check").textContent).toContain("~/other-claude"));
  });
});

describe("AJ-E1103 onboarding.login — how first run's sign-ins end", () => {
  const events = () =>
    ((w().__AIJ_STATS_EVENTS__ as { metric: string; dims: Record<string, string> }[] | undefined) ?? []).filter(
      (event) => event.metric === "onboarding.login",
    );

  it("Sign in later counts each one left as skipped, with the tool and no names", async () => {
    const { findByTestId, getByTestId } = render(<FirstRun onDone={() => null} openLoginTerminal={() => null} />);
    await findByTestId("first-run-found");
    // Copies need a sign-in each (used where they are, they keep theirs).
    openMore();
    fireEvent.click(within(getByTestId("first-run-placement-copy")).getByRole("radio"));
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    const rows = await waitFor(() => {
      const found = document.querySelectorAll("[data-testid='first-run-signin-row']");
      expect(found.length).toBeGreaterThan(0);
      return found;
    });
    await act(async () => {
      fireEvent.click(getByTestId("first-run-signin-next"));
    });
    expect(events()).toHaveLength(rows.length);
    for (const event of events()) expect(event.dims).toEqual({ provider: "claude-code", outcome: "skipped" });
  });

  it("a folder whose sign-in has expired counts as expired", async () => {
    w().__AIJ_PICK_DIRECTORY__ = "/Users/you/old-claude";
    const { findByTestId, getByRole } = render(<FirstRun mode="add" onDone={() => null} openLoginTerminal={() => null} />);
    await findByTestId("first-run-found");
    // The preview import reports logged_out; an expired one is the backend's word.
    const bridge = await import("../lib/ipc/account-import");
    const spy = vi.spyOn(bridge, "accountImport").mockResolvedValue({
      account: { id: "acct-x", provider: "claude-code", label: "old-claude", plan: null, login_state: "expired", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false },
      files_copied: 1,
      bytes_copied: 1,
      folders: [],
      degraded: false,
      skipped: [],
      login: "expired",
      login_note: null,
    } as unknown as Awaited<ReturnType<typeof bridge.accountImport>>);
    await act(async () => {
      fireEvent.click(getByRole("button", { name: "Add from another folder…" }));
    });
    await act(async () => {
      fireEvent.click(await findByTestId("first-run-folder-bring-in"));
    });
    await waitFor(() => expect(events()).toEqual([{ metric: "onboarding.login", dims: { provider: "claude-code", outcome: "expired" }, value: undefined }]));
    spy.mockRestore();
  });
});

describe("AJ-E1301 — Codex setups in first run", () => {
  const codex = (path: string, origin: string, extra: Partial<DiscoveredInfo> = {}) =>
    found(path, origin, { harness: "codex", ...extra });

  it("groups Codex homes under their own heading and names the standard one", () => {
    expect(groupOf(codex("/Users/you/.codex", "vendor-default"))).toBe("codex:codex");
    expect(labelOf(codex("/Users/you/.codex", "vendor-default"))).toBe("Codex");
    expect(labelOf(codex("/Users/you/.codex-work", "home-pattern"))).toBe("codex-work");
  });

  it("lists Codex beside Claude, preselected, and says Codex isn't installed when it isn't", async () => {
    w().__AIJ_SCAN_REPORT__ = {
      ...SCAN,
      installs: [...SCAN.installs, codex("/Users/you/.codex", "vendor-default")],
    };
    const view = render(<FirstRun mode="first-run" onDone={() => null} openLoginTerminal={() => null} />);
    const group = await view.findByTestId("first-run-group-codex");
    // Its folder is a detail, not up front (AJ-E1545).
    fireEvent.click(within(group).getByTestId("first-run-details-toggle"));
    expect(within(group).getByTestId("first-run-folder").textContent).toContain("~/.codex");
    const box = within(group).getAllByRole("checkbox").find((one) => !one.dataset.testid) as HTMLInputElement;
    expect(box.checked).toBe(true);
    expect(view.getByRole("heading", { level: 1 }).textContent).toBe("Which AI apps do you use?");
    // The default mock has Codex not installed.
    expect((await view.findByTestId("first-run-no-codex")).textContent).toContain("npm install -g @openai/codex");
  });

  it("while looking, first run names no single tool; Add account names its own (0.0.11 walk)", async () => {
    const first = render(<FirstRun mode="first-run" onDone={() => null} openLoginTerminal={() => null} />);
    expect(first.getByTestId("first-run-scanning").textContent).toContain("Looking for your apps on this computer");
    await first.findByTestId("first-run-found");
    cleanup();
    const add = render(<FirstRun mode="add" provider="codex" onDone={() => null} openLoginTerminal={() => null} />);
    expect(add.getByTestId("first-run-scanning").textContent).toContain("Looking for Codex on this computer");
    await add.findByTestId("first-run-found");
  });

  it("keeps the Claude-only screen exactly as it was", async () => {
    const view = render(<FirstRun mode="first-run" onDone={() => null} openLoginTerminal={() => null} />);
    await view.findByTestId("first-run-found");
    expect(view.queryByTestId("first-run-group-codex")).toBeNull();
    expect(view.queryByTestId("first-run-no-codex")).toBeNull();
    expect(view.getByRole("heading", { level: 1 }).textContent).toBe("Which AI apps do you use?");
  });

  it("Codex rows come in where they are too, by default", async () => {
    w().__AIJ_SCAN_REPORT__ = {
      ...SCAN,
      installs: [...SCAN.installs, codex("/Users/you/.codex", "vendor-default")],
    };
    const bridge = await import("../lib/ipc/account-import");
    const spy = vi.spyOn(bridge, "accountImport");
    const { findByTestId, getByTestId, queryByTestId } = render(
      <FirstRun mode="first-run" onDone={() => null} openLoginTerminal={() => null} />,
    );
    await findByTestId("first-run-group-codex");
    // Every tool on the list can be used where it is: no copies-only note.
    expect(queryByTestId("first-run-copy-only")).toBeNull();
    expect(getByTestId("first-run-found").textContent).toContain("Nothing is copied or changed: they keep working exactly as now.");
    openMore();
    expect(getByTestId("first-run-placement-in_place").textContent).toContain("as wherever you use them now");
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    expect(spy.mock.calls.find((call) => call[0] === "codex")?.[6]).toBe(true);
    expect(spy.mock.calls.every((call) => call[6] === true)).toBe(true);
    spy.mockRestore();
  });

  it("with copies of both tools, the sign-in step names both", async () => {
    w().__AIJ_SCAN_REPORT__ = {
      ...SCAN,
      installs: [...SCAN.installs, codex("/Users/you/.codex", "vendor-default")],
    };
    const { findByTestId, getByTestId } = render(
      <FirstRun mode="first-run" onDone={() => null} openLoginTerminal={() => null} />,
    );
    await findByTestId("first-run-group-codex");
    openMore();
    fireEvent.click(getByTestId("first-run-placement-copy").querySelector("input")!);
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    const signin = await findByTestId("first-run-signin");
    // AJ-E1545 R8: each row names its own tool (icon and name); the header names none.
    expect(signin.textContent).toContain("Each opens its own sign-in page");
  });

  it("adding for one tool lists only that tool's setups", async () => {
    w().__AIJ_SCAN_REPORT__ = {
      ...SCAN,
      installs: [...SCAN.installs, codex("/Users/you/.codex", "vendor-default")],
    };
    const codexOnly = render(<FirstRun mode="add" provider="codex" onDone={() => null} openLoginTerminal={() => null} />);
    await codexOnly.findByTestId("first-run-group-codex");
    expect(codexOnly.getAllByTestId("first-run-row")).toHaveLength(1);
    expect(codexOnly.queryByTestId("first-run-group-profiles")).toBeNull();
    cleanup();
    const claudeOnly = render(<FirstRun mode="add" provider="claude-code" onDone={() => null} openLoginTerminal={() => null} />);
    await claudeOnly.findByTestId("first-run-found");
    expect(claudeOnly.queryByTestId("first-run-group-codex")).toBeNull();
  });

  it("first-run sign-in counts are by each account's own tool, no names", async () => {
    w().__AIJ_SCAN_REPORT__ = {
      ...SCAN,
      installs: [
        found("/Users/you/.claude-old", "home-pattern", { login: "logged_out" }),
        codex("/Users/you/.codex", "vendor-default", { login: "logged_out" }),
      ],
    };
    const { findByTestId, getByTestId } = render(<FirstRun onDone={() => null} openLoginTerminal={() => null} />);
    await findByTestId("first-run-group-codex");
    // Copies, so both tools' accounts need their sign-in.
    openMore();
    fireEvent.click(getByTestId("first-run-placement-copy").querySelector("input")!);
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    await findByTestId("first-run-signin");
    await act(async () => {
      fireEvent.click(getByTestId("first-run-signin-next"));
    });
    const providers = ((w().__AIJ_STATS_EVENTS__ as { metric: string; dims: Record<string, string> }[] | undefined) ?? [])
      .filter((event) => event.metric === "onboarding.login")
      .map((event) => event.dims.provider)
      .sort();
    expect(providers).toEqual(["claude-code", "codex"]);
  });

  it("an all-Codex machine is named for Codex", async () => {
    w().__AIJ_SCAN_REPORT__ = { ...SCAN, installs: [codex("/Users/you/.codex", "vendor-default")] };
    const view = render(<FirstRun mode="first-run" onDone={() => null} openLoginTerminal={() => null} />);
    await view.findByTestId("first-run-group-codex");
    expect(view.getByRole("heading", { level: 1 }).textContent).toBe("Which AI apps do you use?");
  });

  it("when the capabilities call fails, the choice stays and in place is preselected", async () => {
    w().__AIJ_SCAN_REPORT__ = {
      ...SCAN,
      installs: [...SCAN.installs, codex("/Users/you/.codex", "vendor-default")],
    };
    w().__AIJ_PROVIDER_CAPABILITIES_ERROR__ = { code: "io", user_message: "the app is still starting" };
    // Install probes failing too changes nothing about the choice.
    w().__AIJ_PROVIDER_INSTALLS_ERROR__ = { code: "io", user_message: "probe failed" };
    const bridge = await import("../lib/ipc/account-import");
    const spy = vi.spyOn(bridge, "accountImport");
    const { findByTestId, getByTestId } = render(
      <FirstRun mode="first-run" onDone={() => null} openLoginTerminal={() => null} />,
    );
    await findByTestId("first-run-group-codex");
    openMore();
    const inPlace = within(getByTestId("first-run-placement-in_place")).getByRole("radio") as HTMLInputElement;
    expect(inPlace.checked).toBe(true);
    openMore();
    expect(getByTestId("first-run-placement-copy")).toBeTruthy();
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    expect(spy.mock.calls.length).toBeGreaterThan(0);
    expect(spy.mock.calls.every((call) => call[6] === true)).toBe(true);
    spy.mockRestore();
  });

  it("a tool the backend can't use in place comes in as a copy, with no choice", async () => {
    w().__AIJ_SCAN_REPORT__ = { ...SCAN, installs: [codex("/Users/you/.codex", "vendor-default")] };
    w().__AIJ_PROVIDER_CAPABILITIES__ = [
      { provider: "claude-code", can_use_in_place: true },
      { provider: "codex", can_use_in_place: false },
    ];
    const bridge = await import("../lib/ipc/account-import");
    const spy = vi.spyOn(bridge, "accountImport");
    const view = render(<FirstRun mode="first-run" onDone={() => null} openLoginTerminal={() => null} />);
    await view.findByTestId("first-run-group-codex");
    openMore();
    expect(view.queryByTestId("first-run-placement")).toBeNull();
    expect(view.getByTestId("first-run-found").textContent).toContain("AI Juggler makes its own copy;");
    await act(async () => {
      fireEvent.click(view.getByTestId("first-run-bring-in"));
    });
    expect(spy.mock.calls.map((call) => [call[0], call[6]])).toEqual([["codex", false]]);
    spy.mockRestore();
  });

  it("a Codex-only first run offers the choice for Codex and no Claude note", async () => {
    w().__AIJ_SCAN_REPORT__ = { ...SCAN, installs: [codex("/Users/you/.codex", "vendor-default")] };
    // Neither tool installed: only Codex's note, over its own rows.
    w().__AIJ_PROVIDER_INSTALLS__ = [
      { provider: "claude-code", display_name: "Claude Code", install_url: null, status: "not_installed", version: null, binary: null, notes: [] },
      { provider: "codex", display_name: "Codex", install_url: null, status: "not_installed", version: null, binary: null, notes: [] },
    ];
    const bridge = await import("../lib/ipc/account-import");
    const spy = vi.spyOn(bridge, "accountImport");
    const view = render(<FirstRun mode="first-run" onDone={() => null} openLoginTerminal={() => null} />);
    await view.findByTestId("first-run-group-codex");
    openMore();
    expect(view.getByTestId("first-run-placement-in_place").textContent).toContain("as when you run Codex yourself");
    expect(view.queryByTestId("first-run-copy-only")).toBeNull();
    const text = view.getByTestId("first-run-found").textContent ?? "";
    expect(text).toContain("Nothing is copied or changed");
    expect(text).not.toContain("Claude app");
    expect(await view.findByTestId("first-run-no-codex")).toBeTruthy();
    expect(view.queryByTestId("first-run-no-cli")).toBeNull();
    await act(async () => {
      fireEvent.click(view.getByTestId("first-run-bring-in"));
    });
    expect(spy.mock.calls.map((call) => [call[0], call[6]])).toEqual([["codex", true]]);
    spy.mockRestore();
  });

  it("a failed Codex copy can come in where it is instead", async () => {
    w().__AIJ_SCAN_REPORT__ = {
      ...SCAN,
      installs: [...SCAN.installs, codex("/Users/you/.codex", "vendor-default")],
    };
    w().__AIJ_IMPORT_FAIL_PATHS__ = ["/Users/you/.codex"];
    const bridge = await import("../lib/ipc/account-import");
    const spy = vi.spyOn(bridge, "accountImport");
    const { findByTestId, getByTestId } = render(
      <FirstRun mode="first-run" onDone={() => null} openLoginTerminal={() => null} />,
    );
    await findByTestId("first-run-group-codex");
    openMore();
    fireEvent.click(within(getByTestId("first-run-placement-copy")).getByRole("radio"));
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    const failed = await findByTestId("first-run-failed");
    expect(failed.textContent).toContain("Codex");
    spy.mockClear();
    await act(async () => {
      fireEvent.click(getByTestId("first-run-use-in-place"));
    });
    expect(spy.mock.calls.map((call) => [call[0], call[6]])).toEqual([["codex", true]]);
    spy.mockRestore();
  });

});

/** D-97 (2): first run is three steps; the Figurehead account is Settings'. */
describe("D-97 first run without the account step", () => {
  it("names three steps, none of them the account, and ends after Computer access", async () => {
    w().__AIJ_OS_ACCESS__ = [
      { id: "focus", title: "Jump to a session's own window", why: "Brings the right window forward.", system_name: "Accessibility", status: "not_allowed", action: "request", note: null },
    ];
    const onDone = vi.fn();
    const { findByTestId, getByTestId, getByLabelText, queryByTestId } = render(<FirstRun onDone={onDone} openLoginTerminal={() => null} />);
    await findByTestId("first-run-found");
    const marks = within(getByLabelText("First-run steps")).getAllByRole("listitem").map((item) => item.textContent?.replace(/^\d|✓|Done: /, ""));
    expect(marks).toEqual(["Bring in your apps", "Sign in where needed", "Computer access"]);
    await act(async () => {
      fireEvent.click(getByTestId("first-run-bring-in"));
    });
    await findByTestId("first-run-access");
    expect(onDone).not.toHaveBeenCalled();
    fireEvent.click(getByTestId("first-run-start"));
    expect(onDone).toHaveBeenCalledOnce();
    expect(queryByTestId("first-run-figurehead")).toBeNull();
  });
});
