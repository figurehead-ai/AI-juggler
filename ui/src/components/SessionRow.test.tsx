import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { SessionCard, SessionRow } from "./WorkflowRail";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import { served } from "../test/fixtures";

/**
 * AJ-E402 evidence: the indicator row/card across the 14 named fixtures
 * — 9 states, no-quota, no-pricing, non-git, 0 children, unknown wire
 * status — asserting the exact honesty copy. Never `$0.00`, never a
 * fabricated quota/model/child count.
 */

afterEach(cleanup);

const NOW = Date.now();

function mk(overrides: Partial<InstanceInfo> = {}): InstanceInfo {
  return served({
    id: "sess-test",
    launch_recipe_id: "p-1",
    adopted: false,
    provider: "claude-code",
    account_id: "claude-work",
    account_label: "Work Max",
    model: "opus",
    launch_model: "opus",
    running_model: null,
    model_source: "opus" === null ? "unknown" : "launch",
    status: "running",
    quota: { used_percentage: 42.5, resets_at_ms: NOW + 3_600_000, confidence: "computed" },
    tokens: { input: 12_345, output: 6_789, cache_read: 100, cache_write: 200, reasoning: 42 },
    cpu_pct: 3.5,
    rss_bytes: 123_456,
    child_count: 2,
    subtask_count: null,
    git_branch: "feat/read-model",
    git_dirty_count: null,
    needs_attention: null,
    attention: null,
    started_at_ms: NOW - 42 * 60_000,
    last_activity_ms: NOW - 10_000,
    machine_id: "this-mac",
    cwd: "/Users/dev/ai-juggler",
    kind: "terminal",
    isolation_label: null,
    project_id: "proj-1",
    conversation_id: null,
    ...overrides,
  });
}

const rowText = (session: InstanceInfo, variant: "row" | "card" = "card"): string => {
  const { container } = render(
    variant === "row" ? (
      <SessionRow session={session} selected={false} onSelect={() => {}} />
    ) : (
      <SessionCard session={session} />
    ),
  );
  return container.textContent ?? "";
};

describe("AJ-E402 SessionRow — the 9 SessionStatus states (icon + text + colour)", () => {
  const states: [string, string][] = [
    ["starting", "Working"],
    ["running", "Working"],
    ["waiting_user", "Asks you"],
    ["stuck", "Probably stuck"],
    ["quota_blocked", "Limit reached"],
    ["finished", "Ended"],
    ["stopped", "Ended"],
    ["failed", "Stopped with an error"],
    ["handed_over", "Ended"],
  ];

  for (const [status, label] of states) {
    it(`renders the ${status} state as text`, () => {
      const attention =
        status === "waiting_user" || status === "stuck" || status === "quota_blocked" || status === "failed";
      const text = rowText(
        mk({ status, needs_attention: attention ? (status as InstanceInfo["needs_attention"]) : null }),
      );
      expect(text).toContain(label);
    });
  }
});

describe("AJ-E402 honesty copy — absence is exact, never fabricated", () => {
  it("quota-less row renders `Not measured yet`, not a zero bar", () => {
    const text = rowText(mk({ quota: null }));
    expect(text).toContain("Not measured yet");
    expect(text).not.toMatch(/no data/i);
    expect(text).not.toContain("% left");
  });

  it("no pricing source renders tokens only — never `$0.00`", () => {
    const text = rowText(mk({}));
    expect(text).toContain("19.1k tokens");
    expect(text).not.toContain("$");
  });

  it("never-observed tokens render no token text at all", () => {
    const text = rowText(mk({ tokens: null }));
    expect(text).not.toContain("tok");
  });

  it("non-git cwd omits the branch field entirely", () => {
    const text = rowText(mk({ git_branch: null }));
    expect(text).not.toContain("feat/read-model");
    expect(screen.queryByTitle("branch feat/read-model")).toBeNull();
  });

  it("0 children hides the badge (no `⑂ 0` noise)", () => {
    const text = rowText(mk({ child_count: 0 }));
    expect(text).not.toContain("children");
  });

  it("unknown wire status renders `Unknown`, never a neutral dot", () => {
    const text = rowText(
      // A status the backend has no word for: it serves it as not open.
      mk({ status: "solar-flare", needs_attention: null, open: false }),
      "row",
    );
    expect(text).toContain("Unknown");
  });

  it("model-less row renders `default model`, never a guessed name", () => {
    const text = rowText(mk({ model: null }));
    expect(text).toContain("default model");
  });

  it("never-active row renders `no output yet`", () => {
    const text = rowText(mk({ last_activity_ms: null }));
    expect(text).toContain("no output yet");
  });

  it("just-started row renders `starting…`", () => {
    const text = rowText(mk({ started_at_ms: NOW - 1_000 }));
    expect(text).toContain("starting…");
  });

  it("unsampled resources render the dash, not 0%", () => {
    const text = rowText(mk({ cpu_pct: null, rss_bytes: null }));
    expect(text).toContain("—");
    expect(text).not.toContain("0% ·");
  });

  it("waiting row carries a wait duration from last activity", () => {
    const text = rowText(
      mk({ status: "waiting_user", needs_attention: "waiting_user", last_activity_ms: NOW - 4 * 60_000 }),
    );
    expect(text).toContain("wait 4m");
  });

  it("quota-blocked row carries the reset countdown when known", () => {
    const text = rowText(
      mk({ status: "quota_blocked", needs_attention: "quota_blocked" }),
    );
    expect(text).toContain("resets");
  });
});

describe("AJ-E402 card/row parity and screen-reader access", () => {
  it("the card renders the same field text as the row (no unexplainable numbers)", () => {
    const session = mk();
    const card = rowText(session, "card");
    // The narrow rail row carries the account as initials disc + title;
    // accessible parity is the row's name plus its description (AJ-E804).
    const { container } = render(
      <SessionRow session={session} selected={false} onSelect={() => {}} />,
    );
    const button = container.querySelector("button")!;
    const row = `${button.textContent ?? ""} ${document.getElementById(button.getAttribute("aria-describedby") ?? "")?.textContent ?? ""}`;
    for (const field of [
      "Claude",
      "Work Max",
      "opus",
      "Working",
      "% left",
      "19.1k tokens",
      "feat/read-model",
    ]) {
      expect(card).toContain(field);
      expect(row).toContain(field);
    }
  });

  /** WCAG 2.5.3 (AJ-E804): the name is the row's visible content; the rest is its description. */
  function announced(): { name: string; described: string } {
    const row = screen.getByRole("button", { name: /Work Max/ });
    expect(row.getAttribute("aria-label")).toBeNull();
    const described = document.getElementById(row.getAttribute("aria-describedby") ?? "")?.textContent ?? "";
    return { name: row.textContent ?? "", described };
  }

  it("every number is reachable as text: the row's name plus its description", () => {
    render(<SessionRow session={mk()} selected={false} onSelect={() => {}} />);
    const { name, described } = announced();
    const all = `${name} ${described}`;
    for (const part of ["Claude", "Work Max", "opus", "Working", "feat/read-model"]) {
      expect(name).toContain(part);
    }
    for (const part of ["quota 58% left, worked out", "19.1k tokens", "cpu 4%, ram 121 KB", "2 children"]) {
      expect(described).toContain(part);
    }
    expect(all).not.toContain("!");
  });

  it("the description degrades honestly with no data", () => {
    render(
      <SessionRow
        session={mk({ quota: null, tokens: null, model: null, cpu_pct: null, rss_bytes: null })}
        selected={false}
        onSelect={() => {}}
      />,
    );
    const { name, described } = announced();
    expect(name).toContain("default model");
    expect(described).toContain("Quota: not measured yet");
  });

  // AJ-E1526 (ADR-0019): an unknown tool is named by its id with the
  // neutral letter mark — never blank, never a guessed product name.
  it("renders an unknown provider by its id with the letter mark", () => {
    const { container } = render(<SessionCard session={mk({ provider: "some-new-harness" })} />);
    expect(container.textContent).toContain("some-new-harness");
    expect(container.querySelector('[data-mark="letter"]')?.getAttribute("data-letters")).toBe("S");
  });
});

describe("AJ-E405 structured reasons + live announcements", () => {
  it("the badge tooltip and aria-label carry the measured rule inputs verbatim", () => {
    const session = mk({
      status: "waiting_user",
      needs_attention: "waiting_user",
      attention: {
        rule: "waiting_prompt",
        inputs: ["prompt alive", "no output 4m"],
        since_ms: NOW - 4 * 60_000,
      },
    });
    const { container } = render(
      <SessionRow session={session} selected={false} onSelect={() => {}} />,
    );
    const badge = container.querySelector("[title='waiting_prompt · prompt alive · no output 4m']");
    expect(badge).not.toBeNull();
    const button = container.querySelector("button")!;
    const described = document.getElementById(button.getAttribute("aria-describedby") ?? "")?.textContent ?? "";
    expect(described).toContain("waiting_prompt · prompt alive · no output 4m");
  });

  it("the polite live region announces attention transitions (WCAG 4.1.3)", async () => {
    const { AttentionAnnouncer } = await import("./indicator");
    const healthy = mk({ id: "a1" });
    const { rerender } = render(<AttentionAnnouncer sessions={[healthy]} />);
    const waiting = mk({
      id: "a1",
      status: "waiting_user",
      needs_attention: "waiting_user",
      attention: { rule: "waiting_prompt", inputs: ["prompt alive"], since_ms: NOW },
    });
    rerender(<AttentionAnnouncer sessions={[waiting]} />);
    const region = document.querySelector('[data-testid="attention-announcer"]')!;
    expect(region.getAttribute("aria-live")).toBe("polite");
    expect(region.textContent).toContain("Work Max needs you — waiting for your reply");
    rerender(<AttentionAnnouncer sessions={[healthy]} />);
    expect(document.querySelector('[data-testid="attention-announcer"]')!.textContent).toContain(
      "recovered",
    );
  });
});
