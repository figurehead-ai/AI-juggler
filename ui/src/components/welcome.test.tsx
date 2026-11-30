/**
 * AJ-E1524 — the welcome Home: shown with zero accounts and hidden with
 * one; the found-tools line matches what the probe found; each action
 * opens the right flow; one h1, the mark decorative, everything reachable
 * by keyboard; Usage and Fleet point back to it while no account is in.
 */
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { foundWords, listWords, Welcome, WelcomePointer } from "./Welcome";
import { HomeScreen } from "../screens/Home";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { ProviderInstallData } from "../lib/ipc/providers";

const w = () => window as unknown as Record<string, unknown>;
const row = (provider: string, display_name: string, status: string): ProviderInstallData => ({
  provider,
  display_name,
  install_url: `https://${provider}.example/install`,
  status,
  version: status === "installed" ? "1.0.0" : null,
  binary: null,
  notes: [],
});

beforeEach(() => {
  delete w().__AIJ_PROVIDER_INSTALLS__;
});
afterEach(cleanup);

describe("AJ-E1524 the welcome's words", () => {
  it("lists what's installed, or says nothing is yet", () => {
    expect(listWords(["A"])).toBe("A");
    expect(listWords(["A", "B"])).toBe("A and B");
    expect(listWords(["A", "B", "C"])).toBe("A, B and C");
    expect(foundWords([row("one", "Tool One", "installed"), row("two", "Tool Two", "unverified")])).toBe(
      "We found Tool One and Tool Two on this computer.",
    );
    expect(foundWords([row("one", "Tool One", "installed"), row("two", "Tool Two", "not_installed")])).toBe(
      "We found Tool One on this computer.",
    );
    expect(foundWords([row("one", "Tool One", "not_installed")])).toBe("No AI coding tools found yet.");
  });
});

describe("AJ-E1524 the welcome", () => {
  it("says what the probe found, with install links when nothing is installed", async () => {
    w().__AIJ_PROVIDER_INSTALLS__ = [row("one", "Tool One", "not_installed"), row("two", "Tool Two", "not_installed")];
    render(<Welcome onGetStarted={() => {}} onFreshAccount={() => {}} />);
    await waitFor(() => expect(screen.getByTestId("welcome-found").textContent).toContain("No AI coding tools found yet."));
    expect(screen.getByRole("link", { name: "Install Tool One →" }).getAttribute("href")).toBe("https://one.example/install");
    expect(screen.getByRole("link", { name: "Install Tool Two →" })).toBeTruthy();
  });

  it("names the tools found, without install links", async () => {
    w().__AIJ_PROVIDER_INSTALLS__ = [row("one", "Tool One", "installed"), row("two", "Tool Two", "not_installed")];
    render(<Welcome onGetStarted={() => {}} onFreshAccount={() => {}} />);
    await waitFor(() => expect(screen.getByTestId("welcome-found").textContent).toContain("We found Tool One on this computer."));
    expect(screen.queryByRole("link")).toBeNull();
  });

  it("each action opens its flow; one h1; the mark is decorative; How it works is a disclosure", () => {
    const onGetStarted = vi.fn();
    const onFreshAccount = vi.fn();
    const { container } = render(<Welcome onGetStarted={onGetStarted} onFreshAccount={onFreshAccount} />);
    expect(container.querySelector("h1")?.textContent).toBe("Let's get you set up");
    fireEvent.click(screen.getByRole("button", { name: "Get started" }));
    fireEvent.click(screen.getByRole("button", { name: "Add a fresh app" }));
    expect(onGetStarted).toHaveBeenCalledOnce();
    expect(onFreshAccount).toHaveBeenCalledOnce();
    expect(container.querySelectorAll("h1")).toHaveLength(1);
    expect(container.querySelector(".welcome-rise")?.getAttribute("aria-hidden")).toBe("true");
    // The app's disclosure, a button an accessibility press opens.
    const how = screen.getByTestId("welcome-how");
    const fold = screen.getByRole("button", { name: "How it works" });
    expect(fold.getAttribute("aria-expanded")).toBe("false");
    expect(how.querySelectorAll("ol > li")).toHaveLength(3);
    fireEvent.click(fold);
    expect(fold.getAttribute("aria-expanded")).toBe("true");
    expect(screen.getAllByTestId("welcome-benefit")).toHaveLength(4);
    // AJ-E1545 (the maintainer's amendment): Bot leads, full width; D-157
    // (amended): no Beta tag, Bot answers by default.
    const bot = screen.getByTestId("welcome-bot");
    expect(bot.compareDocumentPosition(screen.getAllByTestId("welcome-benefit")[0]!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(bot.textContent).not.toContain("Beta");
    expect(bot.textContent).toMatch(/your AI assistant for everything AI Juggler sees/i);
    // Make it smoother left the welcome for the setup wizard.
    expect(screen.queryByTestId("smoother")).toBeNull();
    expect(screen.getByTestId("welcome-trust").textContent).toContain("never stores your passwords or keys");
    // The reading order: the headline, then the found line, then the actions.
    const order = [...container.querySelectorAll("h1, [data-testid=welcome-found], [data-testid=welcome-get-started]")].map(
      (node) => node.tagName === "H1" ? "h1" : (node as HTMLElement).dataset.testid,
    );
    expect(order).toEqual(["h1", "welcome-found", "welcome-get-started"]);
  });

  it("claims support only for tools walked live end to end (D-127)", () => {
    render(<Welcome onGetStarted={() => {}} onFreshAccount={() => {}} />);
    const lead = screen.getByText(/AI Juggler runs your/);
    expect(lead.textContent).toContain("Claude Code, Codex, OpenCode and Grok Build sessions");
    for (const unproven of ["Kimi Code", "ZCode", "Muse Code", "Hermes Agent"]) expect(lead.textContent).not.toContain(unproven);
  });

  it("Home shows it with zero accounts and not with one", () => {
    const props = { sessions: [], projects: [], now: Date.now(), onOpenSession: () => {}, onNewSession: () => {}, onAddAccounts: () => {} };
    const { rerender } = render(<HomeScreen {...props} accounts={[]} />);
    expect(screen.getByTestId("home-empty-accounts")).toBeTruthy();
    const one = { id: "acc-1", provider: "claude-code", label: "Work", login_state: "logged_in" } as unknown as AccountInfo;
    rerender(<HomeScreen {...props} accounts={[one]} />);
    expect(screen.queryByTestId("home-empty-accounts")).toBeNull();
  });

  it("Home's Add a fresh account opens the fresh-account flow", () => {
    const onAddAccounts = vi.fn();
    const onFreshAccount = vi.fn();
    render(
      <HomeScreen sessions={[]} projects={[]} accounts={[]} now={Date.now()} onOpenSession={() => {}} onNewSession={() => {}} onAddAccounts={onAddAccounts} onFreshAccount={onFreshAccount} />,
    );
    fireEvent.click(screen.getByRole("button", { name: "Add a fresh app" }));
    expect(onFreshAccount).toHaveBeenCalledOnce();
    expect(onAddAccounts).not.toHaveBeenCalled();
  });

  it("Usage's and Fleet's pointer goes back to Home", () => {
    const onOpenHome = vi.fn();
    render(<WelcomePointer onOpenHome={onOpenHome} />);
    fireEvent.click(screen.getByRole("button", { name: /Home shows what AI Juggler does/ }));
    expect(onOpenHome).toHaveBeenCalledOnce();
  });
});
