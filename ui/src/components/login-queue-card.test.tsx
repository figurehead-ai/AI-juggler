/**
 * AJ-E308 vitest — the ONE shared login-queue card: per-state copy
 * (all seven), the auto-detect poll, the aria-live status line, the
 * inline (never-alert) spawn failure, and skip. AJ-E3619: the steps are
 * the dialog's step marks; the other ways are behind one fold; outside a
 * dialog the actions stay in a row of their own.
 */
import { fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { LoginQueueCard, loginStateCopy } from "./LoginQueueCard";
import * as bridgeModule from "../lib/ipc/accounts";
import * as bridgeModuleTerminalIo from "../lib/ipc/terminal-io";

beforeEach(() => {
  vi.spyOn(bridgeModule, "accountLoginCommand").mockResolvedValue("claude login");
  vi.spyOn(bridgeModule, "accountLoginState").mockResolvedValue("logged_out");
  vi.spyOn(bridgeModuleTerminalIo, "terminalSpawnLogin").mockResolvedValue({ id: "t1" } as never);
});
afterEach(() => vi.restoreAllMocks());

describe("AJ-E308 loginStateCopy — the seven states", () => {
  it("each state has distinct, human copy; unknown never says logged out", () => {
    expect(loginStateCopy("signed_in").headline).toBe("Signed in");
    expect(loginStateCopy("partial").headline).toBe("Sign-in didn't finish");
    expect(loginStateCopy("partial").reopenLabel).toBe("Reopen sign-in");
    expect(loginStateCopy("expired").headline).toBe("Sign-in expired");
    expect(loginStateCopy("sso_pending").detail).toContain("browser/IdP window");
    expect(loginStateCopy("api_key").headline).toBe("API key account");
    expect(loginStateCopy("logged_out").headline).toBe("Waiting…");
    expect(loginStateCopy("unknown").detail).toContain("Sign in when online");
    // 0.5.11: a Keychain that couldn't be asked says so, never "when online".
    const keychain = loginStateCopy("keychain_unknown");
    expect(keychain.headline).toBe("Can't check right now");
    expect(keychain.detail).toContain("This computer's Keychain couldn't be asked");
    expect(keychain.detail).not.toContain("online");
    expect(keychain.detail).not.toMatch(/signed out|logged out/i);
  });
});

describe("AJ-E308 LoginQueueCard", () => {
  it("renders the aria-live status line, what Start sign-in does, and the other ways folded", async () => {
    const { container } = render(
      <LoginQueueCard accountId="a1" label="Work" providerName="Claude Code" initialState="logged_out" />,
    );
    const status = await waitFor(() => {
      const found = container.querySelector("[data-testid='login-status']")!;
      expect(found).not.toBeNull();
      return found;
    });
    expect(status.getAttribute("aria-live")).toBe("polite");
    expect(status.textContent).toBe("Work isn't signed in yet");
    expect(container.querySelector("[data-testid='login-detail']")!.textContent).toContain("Start sign-in opens Claude Code's own sign-in in a terminal");
    expect(container.querySelector("[data-testid='login-steps']")).toBeNull();
    expect(container.querySelector("[data-testid='login-other-ways'] [aria-expanded='false']")).not.toBeNull();
    // Outside a dialog the actions stay with the card.
    const row = container.querySelector("[data-dialog-part='inline-footer']")!;
    expect(Array.from(row.querySelectorAll("button")).map((b) => b.textContent)).toEqual(["Check now", "Start sign-in"]);
  });

  // 0.5.1 F82: one status mark (no ● ○ ✓ glyphs beside the dot), the
  // tool named instead of "vendor", "Sign in" never "Log in", and a
  // tonal card with no outline (PAT-SURF-1).
  it.each(["logged_out", "expired", "partial", "sso_pending", "api_key", "signed_in", "unknown", "keychain_unknown"])(
    "%s: one mark, no glyph marks, no vendor, no Log in, no outline",
    async (state) => {
      vi.mocked(bridgeModule.accountLoginState).mockResolvedValue(state);
      const { container } = render(
        <LoginQueueCard accountId="a1" label="Work" providerName="Claude Code" initialState={state} />,
      );
      await waitFor(() => expect(container.querySelector("[data-testid='login-status']")).not.toBeNull());
      const card = container.querySelector("[data-testid='login-queue-card']")!;
      expect(card.querySelector(".bg-surface-2")).not.toBeNull();
      expect(card.firstElementChild!.className).not.toMatch(/\bborder\b/);
      // One mark: the status dot, or a needs-you Alert's bell for a sign-in to redo.
      const redo = state === "expired" || state === "partial";
      expect(container.querySelectorAll("[data-testid='login-mark']")).toHaveLength(redo ? 0 : 1);
      if (redo) expect(card.querySelector("[data-level='needs-you']")).not.toBeNull();
      expect(container.querySelector("[data-testid='login-status']")!.textContent).not.toMatch(/[●○✓]/);
      // The words on the card, less the command itself (`claude login`).
      const text = (container.textContent ?? "").replace("claude login", "");
      expect(text).not.toMatch(/vendor/i);
      expect(text).not.toMatch(/log ?in\b/i);
      expect(text.split("API key account")).toHaveLength(state === "api_key" ? 2 : 1);
    },
  );

  it("names the tool on its sign-in page button", async () => {
    const { container } = render(
      <LoginQueueCard accountId="a1" label="Work" providerName="Claude Code" initialState="logged_out" />,
    );
    await waitFor(() => expect(container.querySelector("[data-testid='login-other-ways']")).not.toBeNull());
    fireEvent.click(container.querySelector("[data-testid='login-other-ways'] [aria-expanded]")!);
    expect(Array.from(container.querySelectorAll("button")).some((b) => b.textContent === "Open Claude Code's sign-in page")).toBe(true);
  });

  it("the 2s poll auto-detects sign-in — the status flips without any click", async () => {
    vi.mocked(bridgeModule.accountLoginState).mockResolvedValue("signed_in");
    const { container } = render(
      <LoginQueueCard accountId="a1" label="Work" providerName="Claude Code" initialState="logged_out" />,
    );
    await waitFor(() =>
      expect(container.querySelector("[data-testid='login-status']")!.textContent).toContain(
        "Signed in",
      ),
    );
  });

  it("a spawn failure renders inline with role=alert — never window.alert, never unhandled", async () => {
    const alertSpy = vi.spyOn(window, "alert").mockImplementation(() => {});
    vi.spyOn(bridgeModuleTerminalIo, "terminalSpawnLogin").mockRejectedValue({
      code: "io",
      retryable: true,
      user_message: "Terminal could not open.",
    });
    const { container } = render(
      <LoginQueueCard accountId="a1" label="Work" providerName="Claude Code" initialState="logged_out" />,
    );
    await waitFor(() => expect(Array.from(container.querySelectorAll("button")).some((b) => b.textContent === "Start sign-in")).toBe(true));
    fireEvent.click(Array.from(container.querySelectorAll("button")).find((b) => b.textContent === "Start sign-in")!);
    const inline = await waitFor(() => {
      const found = container.querySelector("[role='alert']");
      expect(found).not.toBeNull();
      return found!;
    });
    expect(inline.textContent).toContain("Terminal could not open.");
    expect(alertSpy).not.toHaveBeenCalled();
  });

  it("api_key accounts show the badge and NO sign-in buttons (rings never apply)", async () => {
    vi.mocked(bridgeModule.accountLoginState).mockResolvedValue("api_key");
    const { container } = render(
      <LoginQueueCard accountId="a1" label="Bot" providerName="Claude Code" initialState="api_key" />,
    );
    await waitFor(() =>
      expect(container.querySelector("[data-testid='login-queue-card']")!.getAttribute("data-state")).toBe(
        "api_key",
      ),
    );
    expect(container.textContent).toContain("API key account");
    expect(container.textContent).not.toContain("Start sign-in");
    expect(container.querySelector("[data-testid='login-other-ways']")).toBeNull();
  });

  it("partial offers [Reopen sign-in]; skip advances the queue", async () => {
    vi.mocked(bridgeModule.accountLoginState).mockResolvedValue("partial");
    const onSkip = vi.fn();
    const { container } = render(
      <LoginQueueCard accountId="a1" label="Work" providerName="Claude Code" initialState="partial" onSkip={onSkip} />,
    );
    await waitFor(() =>
      expect(container.querySelector("[data-testid='login-status']")!.textContent).toContain(
        "Sign-in didn't finish",
      ),
    );
    expect(
      Array.from(container.querySelectorAll("button")).some((b) => b.textContent === "Reopen sign-in"),
    ).toBe(true);
    fireEvent.click(container.querySelector("[data-testid='signin-skip']")!);
    expect(onSkip).toHaveBeenCalled();
  });
});
