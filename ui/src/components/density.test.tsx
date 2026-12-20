import { needsOfRows } from "../test/needs-kit";
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { SessionRow } from "./WorkflowRail";
import { FoldedRail } from "./RailFolded";
import { rememberResourceSample } from "./indicator";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import { served } from "../test/fixtures";
import {
  DENSITY_ORDER,
  isDensityShortcut,
  isTypingTarget,
  nextDensity,
  readDensity,
  staleCaption,
  staleMinutes,
  storeDensity,
  type Density,
} from "../lib/density";

/**
 * AJ-E403 evidence: density modes (field presence per mode), the
 * aij.density persistence + migration from the legacy collapse boolean,
 * the keyboard cycle rules, and the 2×-interval stale threshold
 * (119 s fresh / 121 s stale at a 60 s interval).
 */

afterEach(cleanup);

const NOW = 1_728_800_000_000;

function mk(overrides: Partial<InstanceInfo> = {}): InstanceInfo {
  return served({
    id: "sess-density",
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
    quota: { used_percentage: 40, resets_at_ms: NOW + 3_600_000, confidence: "computed" },
    tokens: { input: 10_000, output: 5_000, cache_read: 0, cache_write: 0, reasoning: 0 },
    cpu_pct: 12,
    rss_bytes: 1_100_000_000,
    child_count: 3,
    subtask_count: null,
    git_branch: "main",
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

const fresh = { resources: NOW - 1_000, quota: NOW - 1_000 };

describe("AJ-E403 persistence + migration", () => {
  it("defaults to comfortable when nothing is stored", () => {
    const storage = new Map<string, string>();
    expect(readDensity(storageLike(storage))).toBe("comfortable");
  });

  it("migrates the legacy aij.rail.collapsed boolean into minimal and removes the old key", () => {
    const storage = new Map<string, string>([["aij.rail.collapsed", "1"]]);
    expect(readDensity(storageLike(storage))).toBe("minimal");
    expect(storage.has("aij.rail.collapsed")).toBe(false);
    expect(storage.get("aij.density")).toBe("minimal");
  });

  it("a legacy non-collapsed rail migrates without inventing minimal", () => {
    const storage = new Map<string, string>([["aij.rail.collapsed", "0"]]);
    expect(readDensity(storageLike(storage))).toBe("comfortable");
    expect(storage.has("aij.rail.collapsed")).toBe(false);
  });

  it("stores and reads back every mode", () => {
    for (const mode of DENSITY_ORDER) {
      const storage = new Map<string, string>();
      storeDensity(mode, storageLike(storage));
      expect(readDensity(storageLike(storage))).toBe(mode);
    }
  });

  it("unknown stored values fall back to comfortable, never crash", () => {
    const storage = new Map<string, string>([["aij.density", "cozy"]]);
    expect(readDensity(storageLike(storage))).toBe("comfortable");
  });
});

describe("AJ-E403 the stale-data rule (2× interval, integer minutes)", () => {
  it("119 s old at a 60 s interval is still fresh", () => {
    expect(staleMinutes(NOW - 119_000, 60_000, NOW)).toBeNull();
    expect(staleCaption(NOW - 119_000, 60_000, NOW)).toBeNull();
  });

  it("121 s old at a 60 s interval is stale with an integer-minute caption", () => {
    expect(staleMinutes(NOW - 121_000, 60_000, NOW)).toBe(2);
    expect(staleCaption(NOW - 121_000, 60_000, NOW)).toBe("stale - 2m");
  });

  it("exactly 2× the interval is the last fresh moment", () => {
    expect(staleMinutes(NOW - 120_000, 60_000, NOW)).toBeNull();
    expect(staleMinutes(NOW - 120_001, 60_000, NOW)).toBe(2);
  });

  it("renders the stale - Nm chip on an expired row, never on a fresh one", () => {
    const session = mk();
    const staleAt = { resources: NOW - 121_000, quota: NOW - 121_000 };
    const { container: staleContainer } = render(
      <SessionRow session={session} selected={false} onSelect={() => {}} freshness={{ [session.id]: staleAt }} now={NOW} />,
    );
    expect(staleContainer.textContent).toContain("stale - 2m");

    const { container: freshContainer } = render(
      <SessionRow session={session} selected={false} onSelect={() => {}} freshness={{ [session.id]: fresh }} now={NOW} />,
    );
    expect(freshContainer.textContent).not.toContain("stale -");
  });
});

describe("AJ-E403 density field presence per mode", () => {
  it("Comfortable shows all I-01..I-11", () => {
    // Seed a measured history (3 distinct samples) so the sparkline
    // draws — the store dedupes identical rapid samples by design.
    rememberResourceSample("sess-density", 8, 900_000_000, NOW - 10_000);
    rememberResourceSample("sess-density", 12, 1_000_000_000, NOW - 5_000);
    rememberResourceSample("sess-density", 11, 1_100_000_000, NOW);
    const { container } = render(
      <SessionRow session={mk()} selected={false} onSelect={() => {}} freshness={{ ["sess-density"]: fresh }} now={NOW} />,
    );
    const text = container.textContent ?? "";
    for (const field of ["Claude", "opus", "Working", "% left", "15.0k tokens", "main", "12% · 1.0 GB"]) {
      expect(text).toContain(field);
    }
    expect(container.querySelector("svg polyline")).not.toBeNull(); // sparkline
  });

  it("Compact shows I-01, I-02, I-04, I-05 bar-only, I-09, I-10 + CPU/RAM text; no sparkline, no % text", () => {
    const { container } = render(
      <SessionRow session={mk()} selected={false} onSelect={() => {}} density="compact" freshness={{ ["sess-density"]: fresh }} now={NOW} />,
    );
    // What's on screen: not the hidden description or screen-reader-only words.
    const shown = container.cloneNode(true) as HTMLElement;
    shown.querySelectorAll("[hidden], .sr-only").forEach((node) => node.remove());
    const text = shown.textContent ?? "";
    for (const field of ["Claude", "Working", "main", "12% · 1.0 GB"]) {
      expect(text).toContain(field);
    }
    // I-05 bar-only: the bar renders (title carries semantics), the
    // `% left` number text does not; the sparkline is replaced by text.
    expect(text).not.toContain("% left");
    expect(container.querySelector("svg polyline")).toBeNull();
    // I-02: the App's dot (colour is the Apps'), its name as its tooltip.
    expect(container.querySelector("[data-testid='profile-badge']")?.getAttribute("title")).toBe("Work Max");
  });

  it("Compact never hides the I-04 state text or the I-10 badge", () => {
    const waiting = mk({ status: "waiting_user", needs_attention: "waiting_user" });
    const { container } = render(
      <SessionRow session={waiting} selected={false} onSelect={() => {}} density="compact" freshness={{ ["sess-density"]: fresh }} now={NOW} />,
    );
    expect(container.textContent).toContain("Asks you");
  });

  it("Minimal shows each session's mark, its state and ! badge, and keeps the full text in its name and description", async () => {
    const rows = [mk(), mk({ id: "sess-wait", status: "waiting_user", needs_attention: "waiting_user" })];
    needsOfRows(rows); // D-49: the backend's list
    const view = render(<FoldedRail sessions={rows} selectedId={null} onSelect={() => {}} />);
    // The backend's count first (F2: the bell's), then one icon per session.
    const count = await view.findByTestId("rail-folded-needs-you");
    expect(count.getAttribute("aria-label")).toBe("Needs you: 1 thing needs you. Open Home");
    const rowsShown = view.container.querySelectorAll("button[data-rail-item]");
    expect(rowsShown.length).toBe(2);
    // Full I-01..I-11 text reachable in every minimal row (Req.3): the
    // name says how it is, what and where; the description carries the rest.
    const working = [...rowsShown].find((button) => button.getAttribute("data-instance-id") === "sess-density")!;
    const described = document.getElementById(working.getAttribute("aria-describedby") ?? "")?.textContent ?? "";
    expect(working.querySelector(".sr-only")!.textContent).toMatch(/^Working, .*Claude Code · Work Max$/);
    expect(described).toContain("60% left");
    expect(described).toContain("opus");
    // The ! badge: the one that needs you.
    expect(view.getAllByTestId("rail-folded-needs")).toHaveLength(1);
  });
});

describe("AJ-E403 keyboard cycle", () => {
  it("a key typed in a field, an editable element or the terminal isn't a shortcut", () => {
    const host = document.createElement("div");
    host.innerHTML =
      '<input id="i"><textarea id="t"></textarea><div contenteditable="true" id="e"><b id="eb">x</b></div>' +
      '<div class="xterm"><textarea class="xterm-helper-textarea" id="x"></textarea><span id="xs">$</span></div><button id="b">ok</button>';
    document.body.appendChild(host);
    for (const id of ["i", "t", "e", "eb", "x", "xs"]) expect(isTypingTarget(document.getElementById(id)), id).toBe(true);
    expect(isTypingTarget(document.getElementById("b"))).toBe(false);
    expect(isTypingTarget(document.body)).toBe(false);
    expect(isTypingTarget(null)).toBe(false);
    host.remove();
  });

  it("Ctrl+D qualifies everywhere; Cmd+D only inside the app (web bookmark stays free)", () => {
    const d = (overrides: Partial<KeyboardEvent>) =>
      ({ key: "d", ctrlKey: false, metaKey: false, shiftKey: false, altKey: false, ...overrides }) as KeyboardEvent;
    expect(isDensityShortcut(d({ ctrlKey: true }), false)).toBe(true);
    expect(isDensityShortcut(d({ metaKey: true }), true)).toBe(true);
    expect(isDensityShortcut(d({ metaKey: true }), false)).toBe(false); // web preview
    expect(isDensityShortcut(d({ ctrlKey: true, shiftKey: true }), true)).toBe(false);
    expect(isDensityShortcut(d({ key: "b", ctrlKey: true }), true)).toBe(false);
  });

  it("the cycle visits comfortable → compact → minimal → comfortable via dispatched keydowns", () => {
    // Harness: the same wiring App uses (predicate + cycle + store).
    let current: Density = "comfortable";
    const order: Density[] = [];
    const cycle = () => {
      current = nextDensity(current);
      order.push(current);
    };
    const onKey = (event: KeyboardEvent) => {
      if (isDensityShortcut(event, true)) cycle();
    };
    window.addEventListener("keydown", onKey);
    for (let i = 0; i < 3; i += 1) {
      window.dispatchEvent(new KeyboardEvent("keydown", { key: "d", ctrlKey: true, bubbles: true }));
    }
    window.removeEventListener("keydown", onKey);
    expect(order).toEqual(["compact", "minimal", "comfortable"]);
  });
});

/** Minimal Storage facade over a Map (localStorage test double). */
function storageLike(map: Map<string, string>): Storage {
  return {
    get length() {
      return map.size;
    },
    clear: () => map.clear(),
    getItem: (key: string) => map.get(key) ?? null,
    key: (index: number) => [...map.keys()][index] ?? null,
    removeItem: (key: string) => void map.delete(key),
    setItem: (key: string, value: string) => void map.set(key, value),
  };
}
