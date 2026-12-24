import { defineConfig } from "@playwright/test";
import { GATE_LOCAL, gateTime } from "./tests/visual/gate-time";

// Another checkout's suite may hold 4173 (see playwright.config.ts).
const PORT = Number(process.env.AIJ_PW_PORT ?? 4173);

/** AJ-E1522: the gallery specs whose families have a gate state. Only
 * these load in the gate (others read files outside `ui/`, which the
 * container doesn't mount). */
const GALLERY_SPECS = [
  "account-manage-gallery", "account-settings-gallery", "accounts-gallery", "budget-caps",
  "burn-down", "capture", "diagnostics", "fleet-launch", "home-gallery", "journey-first-run",
  "keep-going", "launch-advisor-gallery", "limit-ready", "marks-gallery", "menus-gallery",
  "notification-centre-gallery", "notifications", "open-pack", "outside-gallery", "overload-gallery", "pages-gallery",
  "privacy-gallery", "processes-gallery", "project-manage-gallery", "project-sync-gallery", "rail-narrow",
  "switch-setup-gallery",
  "rail-projects", "terminal-tools", "this-mac-gallery", "this-mac-page",
  // 0.2's own families: pools, agent tools, messages, tasks, more tools,
  // service accounts, and the Usage dashboard.
  "agent-tools-gallery", "messages-gallery", "more-tools-gallery", "pools-gallery",
  "service-accounts-gallery", "tasks-gallery", "usage-gallery",
  // 0.3's (E28): the shared controls, the header and its screens, the
  // pool canvas, what the other tool was told, and the Subagents tab.
  "controls-gallery", "handover-told-gallery", "nav-gallery", "pool-canvas-gallery", "subagents-gallery",
  // 0.4.6's (AJ-E3011, AJ-E3012): the pool setup, every step, and the
  // canvas with each kind selected; (AJ-E3013) desktop apps in a pool
  // through AI Juggler's connector.
  "pool-setup-gallery", "connector-gallery",
  // Families that tagged a gate state but were never listed, so CI never
  // compared them: 0.1.3's places and session pages (E21), 0.3.0's local
  // cache, and 0.4's new screens (account quality, cost cuts, first-run
  // confidence, the Floor's controls, the palette, Settings › Keyboard,
  // and the seven in release-04-screens).
  "places-gallery", "session-pages-gallery", "local-cache-gallery",
  "account-quality-gallery", "cost-cuts-gallery", "first-run-confidence-gallery", "floor-controls-gallery",
  "palette-gallery", "release-04-screens-gallery", "settings-keyboard-gallery",
  // 0.5's (D-118, E37): Home's two columns and its activity feed.
  "home-feed-gallery",
  // 0.5.4's (AJ-E3618, D-126): the making and editing kit on one page.
  "kit-gallery",
  // 0.5.9's (AJ-E3870): back after a night away with Bot reports posted.
  "away-reports-gallery",
  // 0.5.9's briefings step 4: a report's groups, one a project, on Home
  // and in Bot's Reports topic, after a night away.
  "briefings-gallery",
  // 0.5.10's standing loading rule (2026-12-18): Usage, a project's
  // Overview, Home and Accounts while their data is read.
  "loading-gallery",
  // Not here: a11y-glyph-names (scripts/a11y_gate.sh runs it) and
  // attention-budget (an assertion spec, no gate state).
];

// AJ-E803: the visual regression gate. Baselines are rendered in the
// pinned Playwright container (scripts/visual_gate.sh), so they are
// compared only there — never against a developer's own screen.
export default defineConfig({
  testDir: "./tests/visual",
  projects: [
    { name: "regression", testMatch: /regression\.spec\.ts/ },
    // Assertion specs with no baseline, run here so CI runs them: no
    // frame painted mostly white (AJ-E1549); no skeleton left 15 s after
    // a screen opens (AJ-E1552, a long walk); a 2,000-turn conversation
    // scrolled end to end mounts under 200 turns (0.5.5 J20, counts only);
    // an App row's long name stays whole in a narrow window (0.5.11).
    { name: "assertions", testMatch: /(no-white-flash|skeleton-sweep|growing-lists|accounts-long-name)\.spec\.ts/, timeout: gateTime(600_000) },
    // AJ-E1522: one state per evidence-gallery family (tagged with
    // `gate()` in its spec), compared like the screens above.
    {
      name: "gallery",
      testMatch: new RegExp(`(^|/)(${GALLERY_SPECS.join("|")})\\.spec\\.ts$`),
      grep: /@gate/,
      // A family's flow is longer than one screen's open (axe included).
      timeout: gateTime(120_000),
    },
  ],
  snapshotPathTemplate: "{testDir}/__baselines__/{platform}/{arg}{ext}",
  // The local container gate (AIJ_GATE_LOCAL, tests/visual/gate-time.ts):
  // 3× every limit and one retry; CI: as written, no retry. Four workers
  // either way, so a test that passes takes no longer.
  timeout: gateTime(30_000),
  expect: { timeout: gateTime(5_000) },
  retries: GATE_LOCAL ? 1 : 0,
  workers: 4,
  // Tests, not files, go to workers and CI's shards (ADR-0024): on one
  // worker regression.spec.ts alone took 16 minutes. Each test sets up
  // its own page, so none depends on another's order.
  fullyParallel: true,
  // 0.3.2: no WebGL, so the terminal keeps its DOM renderer (its fallback).
  // No partial raster: a tile redrawn in part kept a few edge pixels 1 off
  // from one load to the next (0.5 gate triage; as playwright.config.ts).
  use: { baseURL: `http://localhost:${PORT}`, launchOptions: { args: ["--disable-3d-apis", "--disable-partial-raster"] } },
  webServer: {
    command: `pnpm build && pnpm exec vite preview --port ${PORT} --strictPort`,
    url: `http://localhost:${PORT}`,
    reuseExistingServer: false,
    // The build runs inside the container; under emulation on a busy Mac
    // (an arm64 Mac running the amd64 image) it takes minutes.
    timeout: 600_000,
  },
  reporter: [["list"], ["json", { outputFile: "test-results/visual-gate.json" }]],
});
