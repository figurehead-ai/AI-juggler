/**
 * AJ-E209 vitest — the badged ranked switch entry, the Switch Graph
 * timeline, and the beta-copy lint (D-04/D-11: "beta" must never read
 * as "lossless"; cross-Provider rows always carry the beta badge).
 */
import { fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { SwitchGraph } from "./SwitchGraph";
import { SwitchTargetRows } from "./SwitchTargetRows";
import type { SwitchTargetData, WorkGraphData } from "../lib/ipc/switch-targets";
import graphSource from "./SwitchGraph.tsx?raw";
import rowsSource from "./SwitchTargetRows.tsx?raw";
import flowSource from "./SwitchFlow.tsx?raw";
import backFlowSource from "./SwitchBackFlow.tsx?raw";
import bridgeSource from "../preview/switching.ts?raw";

const w = () => window as unknown as Record<string, unknown>;

beforeEach(() => {
  delete w().__AIJ_SWITCH_GRAPH__;
  delete w().__AIJ_EPOCH_RESUME_CALLS__;
  delete w().__AIJ_PACK_EXPORT_CALLS__;
  delete w().__AIJ_EPOCH_RESUME_FAIL__;
  delete w().__AIJ_PACK_EXPORT_FAIL__;
});

afterEach(() => {
  delete w().__AIJ_SWITCH_GRAPH__;
  delete w().__AIJ_EPOCH_RESUME_CALLS__;
  delete w().__AIJ_PACK_EXPORT_CALLS__;
  delete w().__AIJ_EPOCH_RESUME_FAIL__;
  delete w().__AIJ_PACK_EXPORT_FAIL__;
});

const TARGETS: SwitchTargetData[] = [
  {
    recipe_id: "r-work",
    account_id: "a-work",
    account_label: "Work Max",
    badge: "Full story, fresh start · Beta",
    validated: false,
    cross_provider: true,
    drops: ["The task list", "Subagents' work"],
    score: 0.62,
    top_factors: ["80% headroom", "used most here"],
    factors: [
      ["80% headroom", 0.36],
      ["used most here", 0.2],
      ["starts fresh from the story", 0.04],
      ["≈$0.12 replay", 0.07],
      ["quiet", 0.1],
    ],
    confidence: "Computed",
    tte_min: 262,
    filtered_reason: null,
    suggested: true,
  },
  {
    recipe_id: "r-lab",
    account_id: "a-lab",
    account_label: "Lab",
    badge: "Same conversation, another account · Beta",
    validated: false,
    cross_provider: true,
    drops: ["rewind history"],
    filtered_reason: "exhausted — resets in 3h",
    top_factors: [],
    factors: [],
    confidence: "Measured",
    score: null,
    tte_min: null,
    suggested: false,
  },
];

describe("AJ-E209 SwitchTargetRows — the badged ranked entry", () => {
  it("renders badge + Drop list + top factors on the cross-Provider row, a beta one marked Beta and never 'proven'", () => {
    const picks: SwitchTargetData[] = [];
    const { container } = render(
      <SwitchTargetRows targets={TARGETS} onPick={(target) => picks.push(target)} />,
    );
    const badge = container.querySelector('[data-testid="fidelity-badge"]')!;
    // D-127 (the maintainer, 2026-11-18: "why are we still saying things
    // have not been proven yet??"): a switch listed in beta says Beta,
    // in plain words, and nothing more.
    expect(badge.textContent).toBe("Full story, fresh start · Beta");
    expect(container.textContent).not.toMatch(/proven/i);
    expect(badge.getAttribute("data-validated")).toBe("false");
    expect(
      container.querySelector('[data-testid="target-drop-list"]')!.textContent,
    ).toContain("Doesn't carry: the task list, subagents' work");
    expect(container.textContent).toContain("80% headroom · used most here");
    expect(container.textContent).toContain("exhausts ≈262 min");
    expect(container.textContent).toContain("Computed");
    expect(container.textContent).toContain("Recommended");
  });

  it("a tested switch reads what it carries alone: no Beta, no 'proven'", () => {
    const tested: SwitchTargetData[] = [{ ...TARGETS[0]!, badge: "Full story, fresh start", validated: true }];
    const { container } = render(<SwitchTargetRows targets={tested} onPick={() => undefined} />);
    const badge = container.querySelector('[data-testid="fidelity-badge"]')!;
    expect(badge.textContent).toBe("Full story, fresh start");
    expect(badge.getAttribute("data-validated")).toBe("true");
    expect(container.textContent).not.toMatch(/proven|Beta/i);
  });

  it("the Why expander shows every input incl. switch cost; click is suggest-only", () => {
    const picks: SwitchTargetData[] = [];
    const { container } = render(
      <SwitchTargetRows targets={TARGETS} onPick={(target) => picks.push(target)} />,
    );
    fireEvent.click(container.querySelector("button[aria-expanded]")!);
    expect(container.textContent).toContain("≈$0.12 replay");
    // The suggested row's click is the ONLY action — it hands the
    // target to the host (the E205 flow), nothing executes here.
    fireEvent.click(container.querySelector("button[data-row]:not(:disabled)")!);
    expect(picks.map((target) => target.recipe_id)).toEqual(["r-work"]);
  });

  it("hard-filtered rows stay visible, greyed, with their reason — never clickable", () => {
    const picks: SwitchTargetData[] = [];
    const { container } = render(
      <SwitchTargetRows targets={TARGETS} onPick={(target) => picks.push(target)} />,
    );
    const filtered = Array.from(
      container.querySelectorAll<HTMLButtonElement>("button[data-row]"),
    ).find((button) => button.disabled)!;
    expect(filtered.textContent).toContain("exhausted — resets in 3h");
    fireEvent.click(filtered);
    expect(picks).toEqual([]);
  });
});

const LINEAR_BACK: WorkGraphData[] = [
  {
    title: "Login refactor",
    epochs: [
      { id: "ep-a", provider: "claude-code", account_label: "Work Max", kind: "terminal", resumable: true, session_id: "sess-1" },
      { id: "ep-b", provider: "codex", account_label: "Personal", kind: "terminal", resumable: true, session_id: "sess-2" },
      { id: "ep-a2", provider: "claude-code", account_label: "Work Max", kind: "terminal", resumable: true, session_id: "sess-3" },
    ],
    edges: [
      { from: "ep-a", to: "ep-b", label: "Full story, fresh start", switch_back: false },
      { from: "ep-b", to: "ep-a2", label: "Switched back · Full story, fresh start", switch_back: true },
    ],
    collapsed: 2,
    hop_note: "3 switches so far ≈41k tokens",
  },
];

describe("AJ-E209 SwitchGraph — the timeline", () => {
  it("renders the A→B→A shape: labelled arrows, the switch back, collapse pill, hop note", async () => {
    w().__AIJ_SWITCH_GRAPH__ = LINEAR_BACK;
    const { container } = render(<SwitchGraph projectId="p1" onOpenSession={() => {}} />);
    await waitFor(() =>
      expect(container.querySelectorAll('[data-testid="switch-graph-node"]').length).toBe(3),
    );
    const edges = Array.from(container.querySelectorAll('[data-testid="switch-graph-edge"]'));
    expect(edges.map((edge) => edge.getAttribute("aria-label"))).toEqual([
      "Full story, fresh start",
      "Switched back · Full story, fresh start",
    ]);
    expect(container.querySelector('[data-testid="switch-graph-collapse"]')!.textContent).toBe(
      "2 earlier switches, kept in its history",
    );
    expect(container.querySelector('[data-testid="switch-graph-hop-note"]')!.textContent).toBe(
      "3 switches so far ≈41k tokens",
    );
  });

  it("nodes are buttons (keyboard-first) with ↑/↓ roving focus", async () => {
    w().__AIJ_SWITCH_GRAPH__ = LINEAR_BACK;
    const { container } = render(<SwitchGraph projectId="p1" onOpenSession={() => {}} />);
    await waitFor(() =>
      expect(container.querySelectorAll('[data-testid="switch-graph-node"]').length).toBe(3),
    );
    const nodes = Array.from(
      container.querySelectorAll<HTMLButtonElement>('[data-testid="switch-graph-node"]'),
    );
    expect(nodes.every((node) => node.tagName === "BUTTON")).toBe(true);
    nodes[0]!.focus();
    fireEvent.keyDown(container.querySelector('ol[aria-label^="Timeline for"]')!, { key: "ArrowDown" });
    expect(document.activeElement).toBe(nodes[1]);
    fireEvent.keyDown(container.querySelector('ol[aria-label^="Timeline for"]')!, { key: "ArrowUp" });
    expect(document.activeElement).toBe(nodes[0]);
  });

  it("the node menu offers Resume only when the transcript survives; ⌘R resumes the open node", async () => {
    w().__AIJ_SWITCH_GRAPH__ = LINEAR_BACK;
    const opened: string[] = [];
    const { container } = render(
      <SwitchGraph projectId="p1" onOpenSession={(id) => opened.push(id)} />,
    );
    await waitFor(() =>
      expect(container.querySelectorAll('[data-testid="switch-graph-node"]').length).toBe(3),
    );
    const nodes = Array.from(
      container.querySelectorAll<HTMLButtonElement>('[data-testid="switch-graph-node"]'),
    );
    // Open the resumable middle node (B on Personal) and resume via ⌘R.
    fireEvent.click(nodes[1]!);
    const menu = container.querySelector<HTMLElement>('[data-testid="switch-graph-node-menu"]')!;
    expect(menu.dataset.step).toContain("Personal");
    const resume = container.querySelector('[data-testid="epoch-resume-button"]')!;
    expect(resume.textContent).toContain("Resume");
    expect(resume.getAttribute("aria-keyshortcuts")).toBeTruthy();
    fireEvent.keyDown(window, { key: "r", metaKey: true });
    await waitFor(() => expect(w().__AIJ_EPOCH_RESUME_CALLS__).toEqual(["ep-b"]));
    // The new instance opens (suggest-chosen: the user's click started it).
    expect(opened.length).toBe(1);
  });

  it("a failed edge is dashed-labelled, opens the §9 reason + source-safe recovery", async () => {
    w().__AIJ_SWITCH_GRAPH__ = [
      {
        title: "Payments fix",
        epochs: [
          { id: "ep-src", provider: "claude-code", account_label: "Work Max", kind: "terminal", resumable: true, session_id: "sess-src" },
          { id: "ep-dst", provider: "codex", account_label: "Personal", kind: "terminal", resumable: true, session_id: "sess-dst" },
        ],
        edges: [
          {
            from: "ep-src",
            to: null,
            label: "failed · target launch failed",
            failed_reason: "the session on the other account closed while it started",
            switch_back: false,
          },
        ],
        collapsed: 0,
      },
    ];
    const opened: string[] = [];
    const { container } = render(
      <SwitchGraph projectId="p1" onOpenSession={(id) => opened.push(id)} />,
    );
    await waitFor(() =>
      expect(container.querySelector('[data-testid="switch-graph-failed-edge"]')).not.toBeNull(),
    );
    fireEvent.click(container.querySelector('[data-testid="switch-graph-failed-edge"]')!);
    const detail = container.querySelector('[data-testid="switch-graph-failed-detail"]')!;
    expect(detail.textContent).toContain("the session on the other account closed while it started");
    expect(detail.textContent).toContain("the session it started from stayed resumable");
    fireEvent.click(
      Array.from(detail.querySelectorAll<HTMLButtonElement>("button")).find((button) =>
        button.textContent!.includes("Open the session it started from"),
      )!,
    );
    expect(opened).toEqual(["sess-src"]);
  });

  it("Export pack fires only from the click and lands its path in the toast", async () => {
    w().__AIJ_SWITCH_GRAPH__ = LINEAR_BACK;
    const { container } = render(<SwitchGraph projectId="p1" onOpenSession={() => {}} />);
    await waitFor(() =>
      expect(container.querySelectorAll('[data-testid="switch-graph-node"]').length).toBe(3),
    );
    fireEvent.click(container.querySelectorAll('[data-testid="switch-graph-node"]')[0]!);
    expect(w().__AIJ_PACK_EXPORT_CALLS__).toBeUndefined();
    fireEvent.click(container.querySelector('[data-testid="epoch-export-button"]')!);
    await waitFor(() => expect(w().__AIJ_PACK_EXPORT_CALLS__).toEqual(["ep-a"]));
    await waitFor(() =>
      expect(container.querySelector('[data-testid="pack-export-toast"]')!.textContent).toContain(
        "Handover saved to ",
      ),
    );
  });

  it("an edge whose switch wrote a handover opens what the other tool was told", async () => {
    w().__AIJ_SWITCH_GRAPH__ = [
      {
        ...LINEAR_BACK[0]!,
        edges: [
          { ...LINEAR_BACK[0]!.edges[0]!, id: "edge-1", handover: { to_tool: "Codex", line: "Hidden from Codex: 1 API key" } },
          ...LINEAR_BACK[0]!.edges.slice(1),
        ],
      },
    ];
    const { container } = render(<SwitchGraph projectId="p1" onOpenSession={() => {}} />);
    await waitFor(() => expect(container.querySelector('[data-handover="true"]')).not.toBeNull());
    // Only the edge with a handover is a button; the others stay labels.
    expect(container.querySelectorAll('button[data-testid="switch-graph-edge"]')).toHaveLength(1);
    const edge = container.querySelector<HTMLButtonElement>('[data-handover="true"]')!;
    expect(edge.getAttribute("aria-expanded")).toBe("false");
    fireEvent.click(edge);
    const detail = container.querySelector('[data-testid="switch-graph-edge-detail"]')!;
    expect(detail.textContent).toContain("What Codex was told");
    expect(detail.querySelector('[data-testid="handover-line"]')!.textContent).toBe("Hidden from Codex: 1 API key");
    expect(detail.querySelector('[data-testid="handover-open"]')!.textContent).toBe("Open the handover");
    expect(edge.getAttribute("aria-expanded")).toBe("true");
  });

  it("0.5.1 F78: each step is the switch's target card, one under another, the moves' words whole, a failed one in plain words", async () => {
    w().__AIJ_SWITCH_GRAPH__ = [
      {
        title: "Payments fix",
        epochs: [
          { id: "ep-src", provider: "claude-code", account_label: "Work Max", kind: "terminal", resumable: true, session_id: "sess-src" },
          { id: "ep-b", provider: "codex", account_label: "Personal", kind: "terminal", resumable: false, session_id: null },
          { id: "ep-c", provider: "codex", account_label: "Lab", kind: "terminal", resumable: true, session_id: "sess-c" },
        ],
        edges: [
          { from: "ep-src", to: "ep-b", label: "Full story, fresh start", switch_back: false },
          { from: "ep-src", to: "ep-c", label: "Same conversation, another account (a check failed)", switch_back: false },
          { from: "ep-src", to: null, label: "failed · target launch failed", failed_reason: "the session on the other account closed while it started", switch_back: false },
        ],
        collapsed: 0,
      },
    ];
    const { container } = render(<SwitchGraph projectId="p1" onOpenSession={() => {}} />);
    await waitFor(() => expect(container.querySelectorAll('[data-testid="switch-graph-node"]').length).toBe(3));
    const nodes = [...container.querySelectorAll<HTMLElement>('[data-testid="switch-graph-node"]')];
    // The switch dialog's target card: the App's logo and name, no outline.
    expect(nodes[0]!.querySelector('[data-testid="target-logo"]')).not.toBeNull();
    expect(nodes[0]!.querySelector('[data-testid="target-name"]')!.textContent).toBe("Claude Code CLI · Work Max");
    for (const node of nodes) expect(node.className).not.toMatch(/(^|\s)border(\s|-hairline)/);
    // Branching said in a neutral pill, never an amber outline.
    const fork = container.querySelector('[data-testid="node-fork-chip"]')!;
    expect(fork.textContent).toBe("Branches here");
    expect(fork.innerHTML).not.toMatch(/warning/);
    // One under another: no row that scrolls sideways; words whole.
    expect(container.querySelector(".overflow-x-auto")).toBeNull();
    const words = [...container.querySelectorAll('[data-testid="switch-graph-edge"]')].map((edge) => edge.getAttribute("aria-label"));
    expect(words).toContain("Same conversation, another account (a check failed)");
    for (const edge of container.querySelectorAll('[data-testid="switch-graph-edge"] span')) expect(edge.className).not.toMatch(/truncate/);
    // A step whose conversation wasn't kept offers no Resume (D-127).
    fireEvent.click(nodes[1]!);
    expect(container.querySelector('[data-testid="epoch-resume-button"]')).toBeNull();
    expect(container.querySelector('[data-testid="epoch-switch-from-button"]')).toBeNull();
    expect(container.querySelector('[data-testid="epoch-export-button"]')).not.toBeNull();
    // A failed move: a red mark and plain words, no red box or "failed ·".
    fireEvent.click(container.querySelector('[data-testid="switch-graph-failed-edge"]')!);
    const detail = container.querySelector<HTMLElement>('[data-testid="switch-graph-failed-detail"]')!;
    expect(detail.textContent).toContain("It didn't switch: the session on the other account closed while it started.");
    expect(detail.textContent).not.toMatch(/failed ·|Switch failed|epoch/);
    expect(detail.className).not.toMatch(/danger|border/);
  });

  it("renders the honest empty state when no switches exist", async () => {
    w().__AIJ_SWITCH_GRAPH__ = [];
    const { container } = render(<SwitchGraph projectId="p1" onOpenSession={() => {}} />);
    await waitFor(() =>
      expect(container.querySelector('[data-testid="switch-graph-empty"]')).not.toBeNull(),
    );
    expect(container.textContent).toContain("No switches yet — your work starts here.");
  });
});

describe("AJ-E209 copy lint — beta is never lossless (D-04/D-11)", () => {
  const switchSources = [graphSource, rowsSource, flowSource, backFlowSource];

  it("no switch surface copy claims lossless or exact fidelity", () => {
    // "lossless"/"exactly like"/"perfect copy" are banned below F4 —
    // and nothing is F4-validated yet, so they are banned outright.
    for (const source of switchSources) {
      expect(source, source.slice(0, 60)).not.toMatch(/lossless/i);
      expect(source, source.slice(0, 60)).not.toMatch(/exactly like/i);
      expect(source, source.slice(0, 60)).not.toMatch(/perfect cop/i);
    }
  });

  it("cross-Provider badges always carry the beta qualifier in copy and fixtures", () => {
    // Component copy never says "proven" (D-127)…
    expect(rowsSource).not.toMatch(/Not proven yet/);
    expect(rowsSource).toContain("What carries is checked for each pair of tools, never assumed.");
    // …and the bridge fixtures honour it (cross-Provider ⇒ Beta).
    const badges = Array.from(bridgeSource.matchAll(/badge: "([^"]*· [^"]*)"/g)).map(
      (m) => m[1] as string,
    );
    expect(badges.length).toBeGreaterThan(0);
    for (const badge of badges) {
      expect(badge).toMatch(/Beta/);
      expect(badge).not.toMatch(/proven/i);
      expect(badge).not.toMatch(/lossless/i);
    }
  });
});
