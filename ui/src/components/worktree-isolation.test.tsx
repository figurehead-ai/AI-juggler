/**
 * AJ-E1002 vitest — the worktree offer and the removal guard: a second
 * launch into a busy project defaults to its own worktree at a shown,
 * editable path; sharing is the explicit opt-out with its risk named; a
 * non-git project says isolation is unavailable; removing a worktree
 * with uncommitted work needs its folder name typed back.
 */
import { act, cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { IsolationOfferDialog } from "./IsolationOfferDialog";
import { NewSessionModal } from "../screens/NewSession";
import { ISOLATION_OFFER_EVENT, type IsolationDecision } from "../lib/ipc/launch";
import { clearSeams, recipe, setSeam } from "../test/fixtures";
import type { AccountInfo } from "../types/generated/AccountInfo";
import { WorktreeRemoveDialog } from "./WorktreeGit";
import { launchSession } from "../lib/ipc/launch";
import type { IsolationOfferInfo } from "../types/generated/IsolationOfferInfo";
import type { BusySessionInfo } from "../types/generated/BusySessionInfo";
import { sessionsInWords } from "../lib/session-titles";

const w = () => window as unknown as Record<string, unknown>;
const calls = () => (w().__AIJ_LAUNCH_CALLS__ as string[] | undefined) ?? [];

const busy = (over: Partial<BusySessionInfo> = {}): BusySessionInfo => ({
  id: "s-1",
  git_branch: null,
  cwd: "/Users/dev/storefront",
  account_label: "Account G",
  kind: "terminal",
  provider: "codex",
  started_at_ms: new Date(2026, 10, 10, 9, 21).getTime(),
  ...over,
});

const offer = (over: Partial<IsolationOfferInfo> = {}): IsolationOfferInfo => ({
  project_name: "storefront",
  in_use: [busy({ label: "Work Max" })],
  available: true,
  unavailable_reason: null,
  proposed_path: "/Users/dev/storefront.juggler/a1b2c3",
  proposed_branch: "juggler/a1b2c3",
  base_branch: "main",
  ...over,
});

afterEach(cleanup);
beforeEach(() => {
  delete w().__AIJ_ISOLATION_OFFER__;
  delete w().__AIJ_LAUNCH_CALLS__;
  delete w().__AIJ_WORKTREE_REMOVAL__;
});

describe("AJ-E1002 worktree offer", () => {
  it("rc27 pool pass: names the sessions working there, each once, never their App twice", async () => {
    const now = new Date(2026, 10, 10, 12, 0).getTime();
    const two = [busy({ id: "s-1" }), busy({ id: "s-2", started_at_ms: new Date(2026, 10, 10, 9, 21, 30).getTime() })];
    const words = sessionsInWords(two, now);
    expect(words).not.toContain("Account G, Account G");
    const [first, second] = words.split(" and ");
    expect(first).toBe("storefront · started 9:21 AM (1)");
    expect(second).toBe("storefront · started 9:21 AM (2)");
    expect(sessionsInWords([busy({ title: "Fix the checkout totals" }), busy({ id: "s-2", label: "Reviewer" })], now)).toBe("Fix the checkout totals and Reviewer");
    expect(sessionsInWords([busy({ id: "a", label: "Writer" }), busy({ id: "b", label: "Lead" }), busy({ id: "c", git_branch: "fix/limits" })], now)).toBe("Writer, Lead and fix/limits");

    // The dialog words its start times against the clock: pin it to the fixture's day, or the test reads "yesterday" after midnight.
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(now);
    w().__AIJ_ISOLATION_OFFER__ = offer({ in_use: two });
    render(<IsolationOfferDialog />);
    let launched: Promise<unknown> = Promise.resolve();
    await act(async () => {
      launched = launchSession("p-2", "/Users/dev/storefront").catch(() => undefined);
    });
    await waitFor(() => expect(document.body.querySelector("#isolation-title")).not.toBeNull());
    // AJ-E3619 rank 11: the title names the project, the line who's there.
    expect(document.body.querySelector("#isolation-title")?.textContent).toBe("storefront is busy");
    expect(document.body.querySelector("[data-testid='isolation-offer']")?.textContent).toContain(`${words} are already working in it.`);
    await act(async () => {
      fireEvent.keyDown(window, { key: "Escape" });
      await launched;
    });
    vi.useRealTimers();
  });

  it("defaults to its own worktree at the shown path and creates it only on the click", async () => {
    w().__AIJ_ISOLATION_OFFER__ = offer();
    render(<IsolationOfferDialog />);
    const q = (id: string) => document.body.querySelector<HTMLElement>(`[data-testid='${id}']`);
    let launched: Promise<unknown> = Promise.resolve();
    await act(async () => {
      launched = launchSession("p-2", "/Users/dev/storefront");
    });
    await waitFor(() => expect(q("isolation-offer")).not.toBeNull());
    expect(document.body.textContent).toContain("Work Max is already working in it.");
    expect(q("isolation-worktree")!.querySelector("input")!.checked).toBe(true);
    expect((q("isolation-path") as HTMLInputElement).value).toBe("/Users/dev/storefront.juggler/a1b2c3");
    // The risk is said once sharing is chosen, as a needs-you Alert.
    expect(q("isolation-risk")).toBeNull();
    fireEvent.click(q("isolation-shared")!.querySelector("input")!);
    expect(q("isolation-risk")!.textContent).toContain("Either session can overwrite the other's work.");
    fireEvent.click(q("isolation-worktree")!.querySelector("input")!);
    expect(calls()).toEqual([]);
    fireEvent.change(q("isolation-path")!, { target: { value: "/Users/dev/wt/b" } });
    await act(async () => {
      fireEvent.click(q("isolation-go")!);
      await launched;
    });
    expect(calls()).toEqual(["worktree:juggler/a1b2c3:/Users/dev/wt/b", "p-2"]);
  });

  it("rc6 walk: it opens above the sheet that started the launch, never behind it", async () => {
    w().__AIJ_ISOLATION_OFFER__ = offer();
    render(<IsolationOfferDialog />);
    let launched: Promise<unknown> = Promise.resolve();
    await act(async () => {
      launched = launchSession("p-2", "/Users/dev/storefront");
    });
    const dialog = await waitFor(() => {
      const found = document.body.querySelector<HTMLElement>("[data-testid='isolation-offer']");
      expect(found).not.toBeNull();
      return found!;
    });
    // New session and the other sheets are z-50: the question is above them.
    expect(dialog.parentElement!.className).toContain("z-[60]");
    fireEvent.click(document.body.querySelector<HTMLElement>("[data-testid='isolation-cancel']") ?? dialog);
    await act(async () => {
      await launched.catch(() => null);
    });
  });

  it("sharing is an explicit choice; a non-git project offers no fake isolation", async () => {
    w().__AIJ_ISOLATION_OFFER__ = offer({
      available: false,
      unavailable_reason: "Unavailable — not a git project",
      proposed_path: null,
      proposed_branch: null,
    });
    render(<IsolationOfferDialog />);
    const q = (id: string) => document.body.querySelector<HTMLElement>(`[data-testid='${id}']`);
    let launched: Promise<unknown> = Promise.resolve();
    await act(async () => {
      launched = launchSession("p-2", "/Users/dev/notes");
    });
    await waitFor(() => expect(q("isolation-unavailable")).not.toBeNull());
    expect(q("isolation-unavailable")!.textContent).toContain("Unavailable — not a git project");
    // D-127: no worktree card where it can't be made.
    expect(q("isolation-worktree")).toBeNull();
    expect(q("isolation-path")).toBeNull();
    expect(q("isolation-go")!.textContent).toBe("Start in the shared checkout");
    await act(async () => {
      fireEvent.click(q("isolation-go")!);
      await launched;
    });
    expect(calls()).toEqual(["p-2"]);
  });

  it("cancel launches nothing", async () => {
    w().__AIJ_ISOLATION_OFFER__ = offer();
    render(<IsolationOfferDialog />);
    let result: Promise<unknown> = Promise.resolve();
    await act(async () => {
      result = launchSession("p-2", "/Users/dev/storefront").catch((error: Error) => error.message);
    });
    await waitFor(() => expect(document.body.querySelector("[data-testid='isolation-cancel']")).not.toBeNull());
    await act(async () => {
      fireEvent.click(document.body.querySelector("[data-testid='isolation-cancel']")!);
    });
    expect(await result).toMatch(/Not launched/);
    expect(calls()).toEqual([]);
  });
});

describe("AJ-E1002 removal guard", () => {
  it("needs the folder name typed back before discarding uncommitted work", async () => {
    w().__AIJ_WORKTREE_REMOVAL__ = {
      path: "/Users/dev/storefront.juggler/a1b2c3",
      folder: "a1b2c3",
      branch: "juggler/a1b2c3",
      changed: 2,
      untracked: 1,
      needs_confirmation: true,
      summary: "Discards 2 changed and 1 untracked files — they are not committed anywhere. The branch juggler/a1b2c3 stays with its commits.",
      in_use: false,
    };
    render(
      <WorktreeRemoveDialog path="/Users/dev/storefront.juggler/a1b2c3" onClose={() => {}} />,
    );
    const q = (id: string) => document.body.querySelector<HTMLElement>(`[data-testid='${id}']`);
    await waitFor(() => expect(q("worktree-remove-summary")).not.toBeNull());
    expect(q("worktree-remove-summary")!.textContent).toContain("Discards 2 changed and 1 untracked files");
    const go = q("worktree-remove-go") as HTMLButtonElement;
    expect(go.disabled).toBe(true);
    fireEvent.change(q("worktree-remove-confirm")!, { target: { value: "a1b2c" } });
    expect((q("worktree-remove-go") as HTMLButtonElement).disabled).toBe(true);
    fireEvent.change(q("worktree-remove-confirm")!, { target: { value: "a1b2c3" } });
    await act(async () => {
      fireEvent.click(q("worktree-remove-go")!);
    });
    expect(calls()).toEqual(["worktree-remove:/Users/dev/storefront.juggler/a1b2c3:a1b2c3"]);
    expect(document.body.textContent).toContain("The branch juggler/a1b2c3 stays");
  });
});

describe("AJ-E2314 L7: the offer is the one dialog on screen", () => {
  it("the New session sheet behind it steps out of sight and back after Cancel", async () => {
    const folder = { id: "claude-work", provider: "claude-code", label: "Work", plan: null, login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false } as AccountInfo;
    const recipes = [recipe({ id: "p-work", account_id: "claude-work", account_label: "Work" })];
    setSeam("__AIJ_RECIPES__", recipes);
    setSeam("__AIJ_RANKING__", []);
    render(
      <>
        <NewSessionModal projects={[]} accounts={[folder]} recipes={recipes} sessions={[]} initialDirectory={null} onClose={() => {}} onLaunched={() => {}} />
        <IsolationOfferDialog />
      </>,
    );
    const sheet = () => document.body.querySelector<HTMLElement>("[data-testid='new-session-sheet']")!;
    expect(sheet().className).not.toContain("invisible");
    let decided: IsolationDecision | null = null;
    await act(async () => {
      window.dispatchEvent(new CustomEvent(ISOLATION_OFFER_EVENT, { detail: { offer: offer(), resolve: (decision: IsolationDecision) => (decided = decision) } }));
    });
    await waitFor(() => expect(document.body.querySelector("[data-testid='isolation-offer']")).not.toBeNull());
    expect(sheet().className.split(" ")).toContain("invisible");
    expect(sheet().hasAttribute("inert")).toBe(true);
    await act(async () => {
      fireEvent.click(document.body.querySelector<HTMLElement>("[data-testid='isolation-cancel']")!);
    });
    expect(decided).toEqual({ kind: "cancel" });
    expect(sheet().className).not.toContain("invisible");
    expect(sheet().hasAttribute("inert")).toBe(false);
    clearSeams("__AIJ_RECIPES__", "__AIJ_RANKING__");
  });
});
