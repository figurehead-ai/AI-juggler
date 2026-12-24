/**
 * 0.5 (D-117, AJ-E3601 R6) — the attention budget, as a gate. Each need is
 * loud once per area; colour, fills and motion are for what needs you.
 * On three fixtures (allStatuses; a typical day: 8 open on 4 Apps, 2 ask
 * and 1 to review; a flood: 7 that wait and 1 that broke), both themes,
 * per area (the header, the rail, Home), from computed styles:
 *
 *   (i)   text painted warning or danger ≤ the area's distinct L2/L3
 *         items, plus its Needs you count;
 *   (ii)  no amber fill (a 6 px level mark is a mark, not a fill);
 *   (iii) at most one danger-soft block per area (a row or card; a
 *         status chip or pill is a tag, PAT-SURF-6, not a block);
 *   (iv)  at most one filled accent button per view (the top bar's New
 *         session is tinted by design, `variant="accent"`, never filled,
 *         so it is outside this count; on Home the one fill is the first
 *         pinned need's primary, or the empty feed's New session only
 *         once the needs are read and none waits, D-118);
 *   (v)   no animation that runs for ever (0.4.5's rule, idle.spec.ts);
 *   (vi)  every row's data-level is attentionLevel() of its need and state;
 *   (vii) every collapsible in the rail keeps its chevron, visible at rest
 *         and when focused (D-117 point 3);
 *   (viii) selection is its own category, never loud: whatever is
 *         selected, chosen or current (aria-checked, -current, -selected,
 *         -pressed) wears the one selected look — a neutral edge 3:1 off
 *         what is around it on a raised fill, its words semibold
 *         (`--color-selected*`, controls/selected.ts); a segmented
 *         control's chosen segment wears its strong step, a solid neutral
 *         fill 3:1 off its track (`SELECTED_STRONG`, DESIGN-SYSTEM
 *         PAT-SURF-3, 0.5.1 F53) — never an amber,
 *         red or accent fill, so it never counts in (i)–(iv) and never
 *         spends the budget a need has. The top bar's current page is
 *         the one exception, as D-118's mock draws it: semibold words
 *         and no box (`NAV_CURRENT`), still never a fill.
 *
 * Each screen's calm pass (AJ-E3604…) adds its fixtures and areas here.
 *
 * AJ-E3603 (R3–R5, the rail and the header, calm): a fourth fixture,
 * L3-heavy (four sessions that stopped with an error, one limit, two that
 * ask), and (x) on every fixture, both themes and all three rail
 * densities (Comfortable, Compact, Minimal): the rail's and the header's
 * words are calm. Only Needs you's count (the folded rail's too) is
 * painted amber or red; every need's level is its small mark beside
 * words in calm ink, never a whole loud line, on every page (Settings
 * too); no amber fill, no tinted row, no filled badge; and axe finds no
 * critical or serious problem (colour contrast among them) in the rail
 * or the header.
 *
 * AJ-E3606 (Tasks) and AJ-E3608 (Usage), the first per-screen passes,
 * add (xi) and (xii) below: each screen on its gallery fixture
 * (`fixtures/calm-screens.ts`), both themes, 1280 and 1024, per area,
 * rules (i)–(viii) as above plus axe. Usage's chart marks (legends,
 * share bars, every `role="img"` chart) are data, not status: skipped by
 * that role or their `data-chart` mark, never by a colour exception.
 *
 * AJ-E3611 (a session's pages) adds (xiii): working, asking (one of AI
 * Juggler's and one another app runs), ended and stopped with an error,
 * its Usage and its Subagents unfolded, per area (the head, the shown
 * tab): the head says the state once at its rail row's level, the reply
 * area's Go to it is the one fill while a question waits, nothing loops
 * (the terminal's own cursor aside: the tool's output, not ours), every
 * fold keeps its chevron, axe clean.
 *
 * AJ-E3607 (Accounts and Apps) adds (xiv): the Accounts screen on a busy
 * and a quiet day (an Account at 8 % under a working session, one out
 * under open sessions, one out with nothing running), its Apps view, an
 * Account's page out and low, a desktop and a CLI App's page; per area
 * (each Account card, the Apps list, the page's header, What this
 * affects, Limits): each card's level is attentionLevel()'s quota rule
 * from its room and live work, only L2 and L3 cards say anything amber
 * or red, the Out line is tinted only under live work, an L1 room chip's
 * glyph quiet (H35: an Out with nothing running was red; so are the top
 * bar's out count and the rail's Out marks: red only under live work), every runway ring
 * draws the room's colour (never the accent; Out the whole ring), one
 * fill per view, nothing loops, the folds keep their chevrons, axe clean.
 *
 * AJ-E3612 (Settings) adds (xvii): every pane, both themes, 1280 and
 * 1024, inside D-126's rich look: nothing amber or red in a resting pane,
 * a fact about a setting a note (L1), the panes' one filled primary (a
 * switch's fill is its on state, counted apart), every fold's chevron,
 * nothing loops, axe clean; and a search that dims in quiet words.
 *
 * AJ-E3609 (History) adds (xv): the Ended list over a week (two days of
 * ended sessions, three that stopped with an error) at 1280 and 1024 and
 * the Archived list, both themes: each row's level is attentionLevel()'s
 * for its session, a row that stopped with an error is the one loud row
 * (its level's mark and red words, no tint), an ended one says nothing
 * loud, every row's corner dot is its App's (never a state's), no rule
 * between rows, the day labels without a band, one fill at most, nothing
 * loops, axe clean.
 *
 * AJ-E3610 (This Mac, Processes and your Macs) adds (xvi): This Mac calm,
 * warning and critical at 1280 (calm and warning at 1024 too), its
 * Processes tab, the Processes page and your Macs, both themes: the Mac's
 * level said once on the page's head in its colour and once by the state
 * line's glyph (calm a faint glyph and quiet words), a gauge neutral until
 * its own reason crosses a threshold, the memory gauge's parts never a
 * status hue or the accent, the heavy figure loud only under "Working your
 * Mac hard"; Processes' rows neutral words with their glyph's hue, only a
 * non-zero "didn't stop" loud (once, on its tally); your Macs' tags
 * neutral with their glyph's hue, the notes without an edge; one fill,
 * nothing loops, every fold keeps its chevron, axe clean.
 *
 * AJ-E3604 (Projects and a project's page) adds (xviii): twelve projects
 * on a typical day (one stuck session) at 1280 and 1024 and a busy one,
 * a project's Overview busy and typical, its Sessions and Apps, both
 * themes: each row's level is attentionLevel()'s highest over its
 * project's needs, only L2 and L3 rows loud and once (the most pressing
 * need's words), no rule under the heads or between rows, the working
 * dot still; the page's head says its needs once at that level, the
 * checkout's facts notes (L1, nothing amber), an App's room amber or red
 * only under live work; one fill per view, nothing loops, the folds keep
 * their chevrons, axe clean.
 *
 * AJ-E3614 (sheets, dialogs and toasts) adds (xix): every dialog and sheet
 * VALIDATION N1 opens (at 1280, the six busiest at 1024 too), the palette
 * (its preview, and while the service isn't answering), the update and
 * offline banners and the toasts, both themes, inside D-126's rich look:
 * amber or red words only on what is loud by its level (each once), no
 * amber fill, no tinted block but a failure's, one filled accent button at
 * most in what is shown (a note's banner none), nothing chosen in a loud
 * fill, a note the quiet glyph beside ink-2 words, nothing loops, every
 * fold keeps its chevron, axe clean.
 *
 * AJ-E3615 (the menu-bar menu, calm) adds (xx): the menu as the Rust
 * builder makes it (`fixtures/tray-scenes.json`: calm, a typical day, an
 * ask the user asked to be told about, one broken among six asks, notes
 * only), drawn like the system's menu, both themes: one marked line per
 * L2/L3 item listed and none for a note or anything calm, what broke
 * first, the icon's alert mark only for L3 or an asked-for L2, and axe
 * clean. The native menu's own rows and icon are held by `tray.rs`'s
 * Rust tests on the same builder.
 *
 * AJ-E3613 (first run) adds (xxi): the Welcome, every setup step, a copy
 * that couldn't come in, Add an app, its found step and Add a fresh app,
 * both themes, inside D-126's rich look: amber or red only on a failed
 * copy's ✕ in its outcome, an App still to sign in L2 once by its mark,
 * the step's one filled primary, every note quiet, nothing loops, every
 * fold keeps its chevron, axe clean.
 *
 * AJ-E3605 (Pools, on 0.4.6's calm pool redesign) adds (xxii): the Pools
 * screen, a pool's canvas, inspector and List view, a pool being set up and
 * the wizard, both themes: a member waiting on you amber once (its node's
 * word and dot), no amber fill on a node, an ask or a waiting message, every
 * node's level its need's, one fill at most, nothing loops, every fold keeps
 * its chevron, axe clean.
 *
 * AJ-E3616 (the Floor list, calm) adds (xxiii): the Floor list on the
 * preview's company (a crash, two asks, stuck, a limit, a review), both
 * themes, 1280 and 1024: each L2 or L3 row loud once (its mark and its
 * word), every row's level `attentionLevel()`'s for its state, the count
 * neutral but red while something broke, no fill, nothing loops, axe
 * clean. The Floor's own HUD is native: its levels and colours are held
 * by `juggler-floor`'s Rust tests (`scene/overlay_tests.rs`).
 *
 * D-118 (AJ-E3701, Home's calm pass): Home's loud copy of a need is its
 * pinned zone ("Needs you now"), whose count carries the level as the
 * rail's does; the feed under it is quiet (ix): an item about a need is a
 * history line, never amber or red, whatever its level was; and Home's
 * folds keep their chevrons too (vii).
 */
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { allStatuses, expectRail, goTo } from "./fixtures";
import { placesConversations } from "../../src/preview/places";
import { attentionLevel } from "../../src/lib/attention";
import { taskLevel } from "../../src/pages/tasks/words";
import { NARROW, openAccountPage, openAccounts, openAppPage, openSession, openTasks, openUsage, WIDE, type SessionPick, type Size } from "./fixtures/calm-screens";
import { TASK_NEEDS, TASKS } from "./fixtures/tasks-calm";
// AJ-E3609 and AJ-E3610 (History; This Mac, Processes and your Macs).
import { HISTORY_FIXTURE, openHistory, openMacs, openProcesses, openThisMac, type MacDay } from "./fixtures/calm-screens";
import { LOUD_ACCOUNTS } from "./fixtures/accounts-calm";
// AJ-E3615 (the menu-bar menu).
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { trayPage, type TrayMenu } from "./fixtures/tray-menu";
// AJ-E3612 (xvii): Settings.
import { openSettingsPane, SETTINGS_PANES } from "./fixtures/calm-screens";
// AJ-E3614 (xix): sheets, dialogs and toasts.
import { SHEET_SCENES } from "./fixtures/sheets-calm";
// AJ-E3604 (xviii): Projects and a project's page.
import { openProjectPage, openProjects } from "./fixtures/calm-screens";
import { PROJECTS_BUSY, PROJECTS_TYPICAL, type ProjectsDay } from "./fixtures/projects-calm";
// AJ-E3613 (xxi): first run.
import { FIRST_RUN_SCENES } from "./fixtures/first-run-calm";
// AJ-E3605 (xxii): Pools.
import { POOL_SCENES } from "./fixtures/pools-calm";
import { gateTime } from "./gate-time";

const T0 = new Date(2026, 9, 24, 15, 0, 0).getTime();
const ACCOUNTS = [
  { id: "claude-work", provider: "claude-code", label: "Work Max", plan: "max-20x", login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false },
  { id: "claude-personal", provider: "claude-code", label: "Personal", plan: null, login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false },
];
const PROJECTS = [{ id: "proj-ai-juggler", root: "/Users/you/Dev/ai-juggler", name: "ai-juggler", last_activity_ms: T0, active_instance: null, accounts_used: [], instance_count: 1, history_sessions: 0, history_last_used_ms: null, repo: null, missing: false }];

function own(id: string, over: Record<string, unknown> = {}) {
  return {
    id, launch_recipe_id: "p-1", adopted: false, provider: "claude-code", account_id: "claude-work", account_label: "Work Max", model: "opus", launch_model: "opus",
    running_model: null, model_source: "launch", status: "running", quota: null, tokens: null, cpu_pct: null, rss_bytes: null, child_count: null,
    subtask_count: null, git_branch: "feat/read-model", git_dirty_count: null, needs_attention: null, attention: null, started_at_ms: T0 - 600_000,
    last_activity_ms: T0 - 60_000, machine_id: "this-mac", cwd: "/Users/you/Dev/ai-juggler", kind: "terminal", isolation_label: null, project_id: "proj-ai-juggler", conversation_id: null, ...over,
  };
}

const waits = (n: number) => Array.from({ length: n }, (_, i) => own(`wait-${i}`, { status: "waiting_user", needs_attention: "waiting_user", last_activity_ms: T0 - (i + 1) * 120_000 }));

const broke = (n: number) => Array.from({ length: n }, (_, i) => own(`broke-${i}`, { status: "failed", needs_attention: "failed", title: ["Port the settings parser", "Migrate the billing webhooks", "Rename the photo exports", "Fix the flaky login test"][i % 4], last_activity_ms: T0 - (i + 1) * 300_000 }));

const FIXTURES = {
  "all-statuses": allStatuses,
  typical: { accounts: ACCOUNTS, projects: PROJECTS, sessions: [own("sess-1")], conversations: placesConversations(T0) },
  flood: { accounts: ACCOUNTS, projects: PROJECTS, sessions: [...waits(6), own("crash", { status: "failed", needs_attention: "failed" }), own("busy")], conversations: placesConversations(T0, 12) },
  // AJ-E3603 R5: a bad morning: four stopped with an error, one at its
  // limit, two that ask, one still working.
  "l3-heavy": { accounts: ACCOUNTS, projects: PROJECTS, sessions: [...broke(4), own("limit", { status: "quota_blocked", needs_attention: "quota_blocked", title: "Tidy the blog's images" }), ...waits(2), own("busy", { title: "Refactor the read model" })], conversations: placesConversations(T0) },
} as const;

async function open(page: Page, fixture: keyof typeof FIXTURES, theme: "dark" | "light", density: "comfortable" | "compact" | "minimal" = "comfortable") {
  await page.addInitScript(
    ({ set, theme: t, t0, density: d }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = set;
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.density", d);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { set: FIXTURES[fixture], theme, t0: T0, density },
  );
  // Motion allowed: the reduced-motion rule would hide what loops.
  await page.emulateMedia({ reducedMotion: "no-preference", colorScheme: theme });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
  await expectRail(page);
  await expect(page.getByTestId("home-heading")).not.toHaveText(/Checking/);
  await expect(page.locator("[data-testid='rail'] [data-level]").first()).toBeVisible();
}

/** (x) The words in an area painted amber or red, but for Needs you's
 * count (the rail's, the folded rail's): each "tag "words"". */
function loudWords(page: Page, selector: string, skip: string | null = null): Promise<string[]> {
  return page.evaluate(({ sel, skip: apart }) => {
    const area = document.querySelector(sel);
    const probe = document.createElement("span");
    document.body.appendChild(probe);
    const colour = (value: string) => {
      probe.style.color = value;
      return getComputedStyle(probe).color;
    };
    const loud = [colour("var(--color-warning)"), colour("var(--color-danger)")];
    probe.remove();
    if (!area) return [];
    const COUNT = "[data-testid='rail-needs-you'] [data-testid='section-count'], [data-testid='rail-folded-needs-you']";
    return [...area.querySelectorAll<HTMLElement>("*")]
      .filter((element) => [...element.childNodes].some((node) => node.nodeType === Node.TEXT_NODE && (node.textContent ?? "").trim() !== ""))
      .filter((element) => element.getBoundingClientRect().width > 0 && loud.includes(getComputedStyle(element).color))
      .filter((element) => !element.closest(COUNT) && !(apart && element.closest(apart)))
      .map((element) => `${element.tagName.toLowerCase()} "${(element.textContent ?? "").trim().slice(0, 40)}"`);
  }, { sel: selector, skip });
}

const AREAS = { header: "header", rail: "[data-testid='rail']", home: "[data-testid='home']" } as const;

interface Measured {
  loudText: string[];
  amberFills: string[];
  dangerBlocks: number;
  /** Each block's first tinted element, for the failure message. */
  blocks: string[];
  distinctLoud: number;
  needsCount: number;
}

/** One area's loud elements, read from computed styles against the
 * theme's own tokens. */
function measure(page: Page, selector: string, skipCharts = false, skip: string | null = null): Promise<Measured> {
  return page.evaluate(({ sel, skipCharts: charts, skip: apart }) => {
    const area = document.querySelector(sel);
    const probe = document.createElement("span");
    document.body.appendChild(probe);
    const colour = (value: string) => {
      probe.style.color = value;
      return getComputedStyle(probe).color;
    };
    const warning = colour("var(--color-warning)");
    const danger = colour("var(--color-danger)");
    const warningSoft = colour("var(--color-warning-soft)");
    const dangerSoft = colour("var(--color-danger-soft)");
    probe.remove();
    const out = { loudText: [] as string[], amberFills: [] as string[], dangerBlocks: 0, blocks: [] as string[], distinctLoud: 0, needsCount: 0 };
    if (!area) return out;
    // The facts at L2/L3: rows (a session, a notice, a tile), and a fact of
    // its own inside a calm row (a live session's Account out of room).
    const ROW = "[data-rail-row], [data-testid='rail-notice'], [data-testid='home-app-tile'], [data-testid^='home-need']";
    const MARK = "[data-testid='section-count'], [data-testid='place-needs'], [data-testid='home-app-needs'], [data-testid='rail-folded-needs'], [data-testid='need-word'], .level-mark";
    const facts = new Set<Element>();
    for (const el of area.querySelectorAll<HTMLElement>("[data-level]")) {
      if (Number(el.dataset.level) < 2) continue;
      if (el.matches(ROW)) facts.add(el);
      else if (!el.matches(MARK) && !el.parentElement?.closest(ROW + "[data-level='2'], " + ROW + "[data-level='3']")) facts.add(el);
    }
    out.distinctLoud = facts.size;
    const count = area.querySelector("[data-testid='rail-needs-you'] [data-testid='section-count'], [data-testid='home-needs-now-section'] [data-testid='section-count']");
    out.needsCount = count ? 1 : 0;
    const seen = new Set<Element>();
    const tinted: { box: DOMRect; what: string }[] = [];
    for (const element of area.querySelectorAll<HTMLElement>("*")) {
      // AJ-E3608: a chart's marks are data (by role or `data-chart`).
      if (charts && element.closest("[role='img'], [data-chart]")) continue;
      // AJ-E3614: what a screen counts apart (a destructive action's danger style).
      if (apart && element.closest(apart)) continue;
      const style = getComputedStyle(element);
      if (style.visibility === "hidden" || style.display === "none") continue;
      const box = element.getBoundingClientRect();
      if (box.width === 0 || box.height === 0) continue;
      const ownText = [...element.childNodes].some((node) => node.nodeType === Node.TEXT_NODE && (node.textContent ?? "").trim() !== "");
      // One loud mark per fact: words painted amber or red, counted once
      // per the level-carrying element they sit in.
      if (ownText && (style.color === warning || style.color === danger)) {
        const holder = element.closest("[data-level]") ?? element;
        if (!seen.has(holder)) {
          seen.add(holder);
          out.loudText.push(`${element.tagName.toLowerCase()} "${(element.textContent ?? "").trim().slice(0, 40)}"`);
        }
      }
      const fill = style.backgroundColor;
      const isMark = box.width <= 8 && box.height <= 8;
      if (!isMark && (fill === warning || fill === warningSoft)) out.amberFills.push(`${element.tagName.toLowerCase()}.${element.className.toString().slice(0, 60)}`);
      // A block is a row or card; a status chip or pill is a tag, its tint
      // its look (DESIGN-SYSTEM PAT-SURF-6; PAT-COLOR's runway: Out is "the
      // red Out chip", RoomChip): one line of label words, under 32 px
      // high (its display can't tell: a flex parent blockifies it), so
      // it is not a block. Every row or card is taller.
      if (fill === dangerSoft && box.height >= 32) tinted.push({ box, what: `${element.tagName.toLowerCase()}[${element.dataset.testid ?? ""}] "${(element.textContent ?? "").trim().slice(0, 40)}"` });
    }
    // L3 rows that sit together (≤ 6 px apart) read as one block; a tint
    // inside one (a severe need's mark on its card) is part of it, so a
    // box is measured against the lowest edge seen so far, not the last
    // box's (0.5.1: a mark's bottom split one block in two).
    tinted.sort((a, b) => a.box.top - b.box.top);
    let reach = -Infinity;
    for (const { box, what } of tinted) {
      if (box.top - reach > 6) {
        out.dangerBlocks += 1;
        out.blocks.push(what);
      }
      reach = Math.max(reach, box.bottom);
    }
    return out;
  }, { sel: selector, skipCharts, skip });
}

for (const theme of ["dark", "light"] as const) {
  for (const fixture of Object.keys(FIXTURES) as (keyof typeof FIXTURES)[]) {
    test(`the attention budget holds: ${fixture} — ${theme}`, async ({ page }) => {
      await open(page, fixture, theme);
      for (const [name, selector] of Object.entries(AREAS)) {
        const m = await measure(page, selector);
        // (i) loud once per fact per area (+ the Needs you count).
        expect(m.loudText.length, `${name}: amber/red words ${JSON.stringify(m.loudText)} for ${m.distinctLoud} needs`).toBeLessThanOrEqual(m.distinctLoud + m.needsCount);
        // (ii) no amber fills.
        expect(m.amberFills, `${name}: amber fills`).toEqual([]);
        // (iii) at most one L3 tint block (the L3 rows sit together on top).
        expect(m.dangerBlocks, `${name}: danger-soft blocks ${JSON.stringify(m.blocks)}`).toBeLessThanOrEqual(fixture === "typical" ? 0 : 1);
      }
      // (iv) one filled accent button per view, at most.
      const filled = await page.evaluate(() => {
        const probe = document.createElement("span");
        document.body.appendChild(probe);
        probe.style.color = "var(--color-accent-fill)";
        const fill = getComputedStyle(probe).color;
        probe.style.color = "var(--color-accent)";
        const accent = getComputedStyle(probe).color;
        probe.remove();
        return [...document.querySelectorAll<HTMLElement>("button")]
          .filter((button) => button.getBoundingClientRect().width > 0)
          .filter((button) => [fill, accent].includes(getComputedStyle(button).backgroundColor))
          .map((button) => (button.textContent ?? "").trim().slice(0, 30));
      });
      expect(filled.length, `filled accent buttons: ${JSON.stringify(filled)}`).toBeLessThanOrEqual(1);
      // (viii) selection, its own category: quiet, and never a loud fill.
      const selection = await page.evaluate((areas) => {
        const probe = document.createElement("span");
        document.body.appendChild(probe);
        const colour = (value: string) => {
          probe.style.color = value;
          return getComputedStyle(probe).color;
        };
        const loud = ["warning", "warning-soft", "danger", "danger-soft", "accent", "accent-fill", "accent-soft"].map((name) => colour(`var(--color-${name})`));
        // PAT-SURF-3: SELECTED's soft fill, or a chosen segment's strong step.
        const selected = [colour("var(--color-selected)"), colour("var(--color-selected-strong)")];
        probe.remove();
        const SEL = "[role='radio'][aria-checked='true'], [aria-current]:not([aria-current='false']), [aria-selected='true'], [aria-pressed='true']";
        const found = areas.flatMap((sel) => [...(document.querySelector(sel)?.querySelectorAll<HTMLElement>(SEL) ?? [])]);
        const page = document.querySelector<HTMLElement>("header [data-testid='main-nav'] [aria-current='page']");
        return {
          drawn: found.filter((element) => element.className.toString().includes("inset-ring-selected-edge") && selected.includes(getComputedStyle(element).backgroundColor)).length,
          // The current page: semibold, no fill (transparent).
          page: page ? { weight: Number(getComputedStyle(page).fontWeight), fill: getComputedStyle(page).backgroundColor } : null,
          loud: found
            .filter((element) => element.getBoundingClientRect().width > 0 && loud.includes(getComputedStyle(element).backgroundColor))
            .map((element) => `${element.tagName.toLowerCase()} "${(element.textContent ?? "").trim().slice(0, 30)}"`),
        };
      }, Object.values(AREAS));
      expect(selection.loud, "a selected item drawn with a loud fill").toEqual([]);
      // The header's current page is always marked, by weight, never a box.
      expect(selection.page, "the header's current page").not.toBeNull();
      expect(selection.page!.weight, "the current page's words semibold").toBeGreaterThanOrEqual(600);
      expect(selection.page!.fill, "the current page without a fill").toBe("rgba(0, 0, 0, 0)");
      // Every other chosen thing in sight (the rail's lens, a filter) wears the selected look.
      expect(selection.drawn, "selected items in the selected look").toBeGreaterThan(0);
      // (v) nothing loops for ever in the rail or on Home.
      await expect
        .poll(() =>
          page.evaluate(() =>
            document
              .getAnimations()
              .filter((animation) => animation.playState === "running" && animation.effect?.getComputedTiming().iterations === Infinity)
              .map((animation) => ((animation.effect as KeyframeEffect | null)?.target as Element | null)?.closest("[data-testid='rail'], [data-testid='home']") !== null).filter(Boolean).length,
          ),
        { timeout: 10_000 },
        )
        .toBe(0);
      // (ix) D-118: the feed's stream is quiet: no amber or red words in it.
      const loudInFeed = await page.locator("[data-testid='feed']").evaluateAll((feeds) => {
        const probe = document.createElement("span");
        document.body.appendChild(probe);
        const colour = (value: string) => {
          probe.style.color = value;
          return getComputedStyle(probe).color;
        };
        const loud = [colour("var(--color-warning)"), colour("var(--color-danger)")];
        probe.remove();
        return feeds.flatMap((feed) => [...feed.querySelectorAll<HTMLElement>("*")].filter((element) => loud.includes(getComputedStyle(element).color) && (element.textContent ?? "").trim() !== "").map((element) => (element.textContent ?? "").trim().slice(0, 40)));
      });
      expect(loudInFeed, "loud words in the feed").toEqual([]);
      // (vi) every row's level is attentionLevel()'s.
      const rows = await page.locator("[data-testid='rail'] [data-level][data-state]").evaluateAll((all) => all.map((row) => ({ level: Number((row as HTMLElement).dataset.level), need: (row as HTMLElement).dataset.need ?? null, state: (row as HTMLElement).dataset.state ?? null })));
      expect(rows.length).toBeGreaterThan(0);
      for (const row of rows) expect(row.level, JSON.stringify(row)).toBe(attentionLevel({ need: row.need, state: row.state }));
    });
  }

  // (x) AJ-E3603 R3–R5: the rail and the header in every density, on
  // every fixture: calm words, the level on its mark, axe clean; on Home
  // and on Settings (R5: "on every page, Settings included").
  for (const density of ["comfortable", "compact", "minimal"] as const) {
    for (const fixture of Object.keys(FIXTURES) as (keyof typeof FIXTURES)[]) {
      test(`the rail and the header are calm: ${fixture}, ${density} — ${theme}`, async ({ page }) => {
        await open(page, fixture, theme, density);
        await expect(page.getByTestId("rail")).toHaveAttribute("data-density", density);
        for (const where of ["Home", "Settings"] as const) {
          if (where === "Settings") {
            await goTo(page, "Settings");
            await expect(page.getByRole("navigation", { name: "Settings" })).toBeVisible();
          }
          for (const [name, selector] of [["rail", AREAS.rail], ["header", AREAS.header]] as const) {
            expect(await loudWords(page, selector), `${where}, ${name}: amber or red words other than Needs you's count`).toEqual([]);
            const m = await measure(page, selector);
            expect(m.amberFills, `${where}, ${name}: amber fills`).toEqual([]);
            expect(m.dangerBlocks, `${where}, ${name}: tinted rows`).toBe(0);
          }
          // Every need in the rail carries its level's mark (the words are calm).
          const unmarked = await page.locator("[data-testid='rail'] [data-level='2'][data-rail-row], [data-testid='rail'] [data-level='3'][data-rail-row]").evaluateAll((rows) => rows.filter((row) => !row.querySelector(".level-mark")).map((row) => (row.textContent ?? "").trim().slice(0, 40)));
          expect(unmarked, `${where}: a need's row without its level's mark`).toEqual([]);
          const axe = await new AxeBuilder({ page }).include(AREAS.rail).include(AREAS.header).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"]).analyze();
          const bad = axe.violations.filter((v) => v.impact === "critical" || v.impact === "serious");
          expect(bad.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`), `${where}: axe on the rail and the header`).toEqual([]);
        }
      });
    }
  }

  // (vii) D-117 point 3: every collapsible keeps its chevron (D-118:
  // Home's Needs you now and Your apps too).
  test(`every rail and Home collapsible keeps its chevron, at rest and focused — ${theme}`, async ({ page }) => {
    await open(page, "typical", theme);
    // Disclosures (a menu's button is a popup, not a fold; "+3 recent" is
    // words that show on hover, as before D-117).
    const toggles = page.locator("[data-testid='place-board'] button[aria-expanded]:not([aria-haspopup]):not([data-testid='place-recent']), [data-testid='home'] button[aria-expanded][data-testid$='-fold']");
    const n = await toggles.count();
    expect(n).toBeGreaterThan(2);
    for (let i = 0; i < n; i++) {
      const toggle = toggles.nth(i);
      if (!(await toggle.isVisible())) continue;
      const chevron = toggle.locator("svg").last();
      await expect(chevron, `chevron of ${await toggle.getAttribute("aria-label") ?? await toggle.textContent()}`).toBeVisible();
      const opacity = await chevron.evaluate((svg) => Number(getComputedStyle(svg).opacity));
      expect(opacity).toBeGreaterThan(0.3);
      await toggle.focus();
      await expect(chevron).toBeVisible();
    }
  });
}

/** (iv) and (viii) on a screen: filled accent buttons in the view, and
 * selected things drawn with a loud fill. */
async function fillsAndSelection(page: Page, area: string): Promise<{ filled: string[]; loudSelected: string[] }> {
  return page.evaluate((sel) => {
    const probe = document.createElement("span");
    document.body.appendChild(probe);
    const colour = (value: string) => {
      probe.style.color = value;
      return getComputedStyle(probe).color;
    };
    const accent = [colour("var(--color-accent-fill)"), colour("var(--color-accent)")];
    const loud = ["warning", "warning-soft", "danger", "danger-soft", "accent", "accent-fill", "accent-soft"].map((name) => colour(`var(--color-${name})`));
    probe.remove();
    const shown = (el: HTMLElement) => el.getBoundingClientRect().width > 0;
    const filled = [...document.querySelectorAll<HTMLElement>("button")].filter(shown).filter((b) => accent.includes(getComputedStyle(b).backgroundColor)).map((b) => (b.textContent ?? "").trim().slice(0, 30));
    const SEL = "[role='radio'][aria-checked='true'], [aria-current]:not([aria-current='false']), [aria-selected='true'], [aria-pressed='true']";
    // A making screen's live preview lights the line its field changes in
    // the accent's soft step (D-126: accent for choice, progress and the
    // preview; the mock's .pv-row.hl; FlowPreview's PreviewLine): a line
    // of the result, never a control, so it is not a selection here.
    const loudSelected = [...(document.querySelector(sel)?.querySelectorAll<HTMLElement>(SEL) ?? [])]
      .filter(shown)
      .filter((el) => !el.closest("[data-kit='preview']"))
      .filter((el) => loud.includes(getComputedStyle(el).backgroundColor))
      .map((el) => (el.textContent ?? "").trim().slice(0, 30));
    return { filled, loudSelected };
  }, area);
}

/** (v) nothing in `area` loops for ever. */
function loops(page: Page, area: string): Promise<number> {
  return page.evaluate(
    (sel) =>
      document
        .getAnimations()
        .filter((a) => a.playState === "running" && a.effect?.getComputedTiming().iterations === Infinity)
        .filter((a) => ((a.effect as KeyframeEffect | null)?.target as Element | null)?.closest(sel)).length,
    area,
  );
}

async function axeOn(page: Page, area: string): Promise<string[]> {
  const axe = await new AxeBuilder({ page }).include(area).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"]).analyze();
  return axe.violations.filter((v) => v.impact === "critical" || v.impact === "serious").map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`);
}

/** (i)–(iii) in one area: loud once per fact, no amber fill, no tint block. */
async function budgetHolds(page: Page, name: string, area: string, skipCharts = false, skip: string | null = null): Promise<void> {
  const m = await measure(page, area, skipCharts, skip);
  expect(m.loudText.length, `${name}: amber/red words ${JSON.stringify(m.loudText)} for ${m.distinctLoud} needs`).toBeLessThanOrEqual(m.distinctLoud);
  expect(m.amberFills, `${name}: amber fills`).toEqual([]);
  expect(m.dangerBlocks, `${name}: danger-soft blocks ${JSON.stringify(m.blocks)}`).toBe(0);
}

// (xi) AJ-E3606 — Tasks, calm: a need of yours on a task is its card's
// one loud mark (L2); in review and blocked are notes; the open task keeps
// one filled button; the plan's folds keep their chevrons.
const NEEDED = new Set(TASK_NEEDS.filter((need) => need.kind === "ask" || need.kind === "launch").map((need) => need.task_id));
for (const theme of ["dark", "light"] as const) {
  for (const size of [WIDE, NARROW]) {
    test(`(xi) Tasks: the board is calm — ${size.width}, ${theme}`, async ({ page }) => {
      await openTasks(page, theme, size, {}, true);
      await expect(page.getByTestId("task-card")).toHaveCount(TASKS.filter((t) => t.kind === "task" && t.status !== "cancelled" && t.status !== "todo").length);
      await budgetHolds(page, "board", "[data-testid='tasks-board']");
      // Exactly the needs are loud, and each is L2 by attentionLevel().
      const cards = await page.getByTestId("task-card").evaluateAll((all) => all.map((li) => ({ title: li.querySelector("[data-testid='task-card-open']")?.textContent ?? "", status: (li as HTMLElement).dataset.status!, level: Number((li as HTMLElement).dataset.level) })));
      for (const card of cards) {
        const row = TASKS.find((t) => t.title === card.title)!;
        expect(card.level, card.title).toBe(taskLevel(card.status, NEEDED.has(row.id)));
      }
      expect(cards.filter((c) => c.level === 2).length).toBe(NEEDED.size);
      const { filled, loudSelected } = await fillsAndSelection(page, "[data-testid='tasks-screen']");
      expect(filled, "filled accent buttons on the board").toEqual([]);
      expect(loudSelected, "a chosen filter or segment with a loud fill").toEqual([]);
      expect(await loops(page, "[data-testid='tasks-screen']")).toBe(0);
      expect(await axeOn(page, "[data-testid='tasks-screen']"), "axe on Tasks").toEqual([]);
    });
  }

  test(`(xi) Tasks: a task with a held change open — one fill, loud once per area — ${theme}`, async ({ page }) => {
    await openTasks(page, theme, WIDE, {}, true);
    await page.getByTestId("tasks-column-in_review").getByTestId("task-card-open").filter({ hasText: "Checkout copy pass" }).click();
    await expect(page.getByTestId("tasks-open").getByTestId("task-ask")).toBeVisible();
    await budgetHolds(page, "board", "[data-testid='tasks-board']");
    await budgetHolds(page, "open task", "[data-testid='tasks-open']");
    const { filled, loudSelected } = await fillsAndSelection(page, "[data-testid='tasks-screen']");
    expect(filled, "the view's one filled button: the held change's first answer").toEqual(["1Allow once"]);
    expect(loudSelected).toEqual([]);
    // The open card wears the selected fill, never a loud one.
    await expect(page.getByTestId("task-card").filter({ hasText: "Checkout copy pass" })).toHaveClass(/bg-selected/);
    expect(await axeOn(page, "[data-testid='tasks-screen']"), "axe on Tasks with a task open").toEqual([]);
  });

  test(`(xi) Tasks: a task in review with no held change — its Approve the one fill — ${theme}`, async ({ page }) => {
    await openTasks(page, theme, WIDE, {}, true);
    await page.getByTestId("tasks-column-in_review").getByTestId("task-card-open").filter({ hasText: "Proofread the install page" }).click();
    await expect(page.getByTestId("tasks-open").getByTestId("task-approve")).toBeVisible();
    await budgetHolds(page, "open task", "[data-testid='tasks-open']");
    const { filled } = await fillsAndSelection(page, "[data-testid='tasks-screen']");
    expect(filled).toEqual(["Approve"]);
  });

  test(`(xi) Tasks: the plan is calm and every fold keeps its chevron, at rest and focused — ${theme}`, async ({ page }) => {
    await openTasks(page, theme, WIDE, { "aij.tasks.view": "plan" }, true);
    await expect(page.getByTestId("tasks-plan")).toBeVisible();
    await budgetHolds(page, "plan", "[data-testid='tasks-plan']");
    const loud = await page.getByTestId("task-status").evaluateAll((tags) => tags.filter((tag) => /soft|warning|danger|accent/.test(tag.className)).length);
    expect(loud, "a status tag with a tint").toBe(0);
    const folds = page.getByTestId("tree-fold");
    const n = await folds.count();
    expect(n).toBeGreaterThan(2);
    for (let i = 0; i < n; i++) {
      const fold = folds.nth(i);
      const chevron = fold.locator("svg");
      await expect(chevron, `chevron of ${await fold.getAttribute("aria-label")}`).toBeVisible();
      expect(await chevron.evaluate((svg) => Number(getComputedStyle(svg).opacity))).toBeGreaterThan(0.3);
      await fold.focus();
      await expect(chevron).toBeVisible();
    }
    // ← folds an open fold from the keyboard, → unfolds it (the treegrid).
    const row = page.locator("[data-plan-row][data-folded='false']").first().getByTestId("task-row");
    await row.focus();
    await page.keyboard.press("ArrowLeft");
    await expect(page.locator("[data-plan-row]").first()).toHaveAttribute("data-folded", "true");
    await page.keyboard.press("ArrowRight");
    await expect(page.locator("[data-plan-row]").first()).toHaveAttribute("data-folded", "false");
    expect(await axeOn(page, "[data-testid='tasks-screen']"), "axe on the plan").toEqual([]);
  });
}

// (xii) AJ-E3608 — Usage, calm: the charts keep their colours (data,
// skipped by role); only a cap near or over its amount is loud, once per
// cap; the crashed-or-stuck sheet's levels are on their marks.
for (const theme of ["dark", "light"] as const) {
  for (const size of [WIDE, NARROW]) {
    test(`(xii) Usage: a busy week is calm — ${size.width}, ${theme}`, async ({ page }) => {
      await openUsage(page, theme, size, "7 days", true);
      await expect(page.getByTestId("cap-row")).toHaveCount(3);
      await budgetHolds(page, "usage", "[data-testid='usage-screen']", true);
      const levels = await page.getByTestId("cap-row").evaluateAll((rows) => rows.map((row) => Number((row as HTMLElement).dataset.level)));
      expect(levels, "near and over L2, under calm").toEqual([2, 2, 0]);
      expect(await loudWords(page, "[data-testid='usage-dashboard']"), "loud words among the figures and charts").toEqual([]);
      const { filled, loudSelected } = await fillsAndSelection(page, "[data-testid='usage-screen']");
      expect(filled, "filled accent buttons on Usage").toEqual([]);
      expect(loudSelected, "a chosen range or split with a loud fill").toEqual([]);
      expect(await loops(page, "[data-testid='usage-screen']")).toBe(0);
      expect(await axeOn(page, "[data-testid='usage-screen']"), "axe on Usage").toEqual([]);
    });
  }

  test(`(xii) Usage: the crashed-or-stuck sheet puts each level on its mark — ${theme}`, async ({ page }) => {
    await openUsage(page, theme, WIDE, "7 days", true);
    await page.getByTestId("usage-wasted-open").click();
    await expect(page.getByTestId("usage-wasted-row").first()).toBeVisible();
    expect(await loudWords(page, "[data-testid='usage-wasted']"), "loud words in the sheet").toEqual([]);
    const unmarked = await page.getByTestId("usage-wasted-state").evaluateAll((states) => states.filter((state) => !state.querySelector(`.level-mark[data-level='${(state as HTMLElement).dataset.level}']`)).length);
    expect(unmarked, "a state without its level's mark").toBe(0);
    expect(await axeOn(page, "[data-testid='usage-wasted']"), "axe on the sheet").toEqual([]);
  });

  test(`(xii) Usage: a quiet day and last week's review are calm — ${theme}`, async ({ page }) => {
    await openUsage(page, theme, WIDE, "24 h", true);
    await budgetHolds(page, "usage", "[data-testid='usage-screen']", true);
    await page.getByTestId("usage-review-open").click();
    await expect(page.getByTestId("review-cost")).toBeVisible();
    expect(await loudWords(page, "[data-testid='cost-review']"), "loud words in the review").toEqual([]);
    const deltas = await page.getByTestId("stat-delta").evaluateAll((all) => all.map((d) => d.firstElementChild!.className).filter((c) => /warning|success|danger/.test(c)));
    expect(deltas, "a figure's change in a status hue").toEqual([]);
  });
}

// (xiii) AJ-E3611 — a session's pages, calm: the head says its state once,
// at its level; the conversation is the brightest area; one fill per view.
const HEAD = "[data-testid='page-header']";
const shownPanel = "[data-testid^='page-panel-']:not([hidden])";
/** Each scene's level is the one rule's (`attentionLevel`) for its fixture
 * row's need or state (`session-calm.ts`): sess-2 works, sess-3 and the
 * Claude app's session ask, sess-8 stopped with an error, sess-6 finished. */
type SessionScene = { name: string; pick: SessionPick; tab?: string; sizes: Size[]; level: number; fill: string[] };
const SESSION_SCENES: SessionScene[] = [
  { name: "working", pick: { instance: "sess-2" }, sizes: [WIDE, NARROW], level: attentionLevel({ state: "working" }), fill: [] },
  { name: "asking, another app's", pick: { conversation: "Fix the flaky checkout test" }, sizes: [WIDE, NARROW], level: attentionLevel({ state: "asks_you" }), fill: ["Go to it"] },
  { name: "asking, AI Juggler's", pick: { instance: "sess-3" }, sizes: [WIDE], level: attentionLevel({ need: "asks" }), fill: [] },
  { name: "stopped with an error", pick: { instance: "sess-8" }, sizes: [WIDE], level: attentionLevel({ need: "failed" }), fill: ["Resume"] },
  { name: "finished", pick: { ended: "Add retries to the sync job" }, sizes: [WIDE], level: attentionLevel({ state: "ended" }), fill: ["Resume"] },
  { name: "its Usage", pick: { conversation: "Fix the flaky checkout test" }, tab: "Usage", sizes: [WIDE], level: attentionLevel({ state: "asks_you" }), fill: [] },
  { name: "its Subagents, unfolded", pick: { instance: "sess-2" }, tab: "Subagents", sizes: [WIDE, NARROW], level: attentionLevel({ state: "working" }), fill: [] },
];

for (const theme of ["dark", "light"] as const) {
  for (const scene of SESSION_SCENES) {
    for (const size of scene.sizes) {
      test(`(xiii) a session's page is calm: ${scene.name} — ${size.width}, ${theme}`, async ({ page }) => {
        await openSession(page, theme, size, scene.pick, scene.tab, true);
        if (scene.tab === "Subagents") {
          await page.getByRole("radio", { name: "All" }).click();
          await expect(page.getByTestId("tree-day").first()).toBeVisible();
        }
        const panel = await page.locator(shownPanel).first().getAttribute("data-testid");
        const body = `[data-testid='${panel}']`;
        // (v) nothing loops: the head, the tab (the terminal's own cursor is
        // the tool's). Checked once the page has settled, and before the
        // rest is read: what loads by itself (the page's code-split area,
        // the terminal's rows being read, an icon being read) pulses until
        // its answer lands and then stops, as idle.spec.ts waits for it; on
        // a loaded CI runner the page's area skeleton was still up when this
        // was read once (#264). What still loops after 10 s loops for ever.
        await expect
          .poll(
            () =>
              page.evaluate(
                (sels) =>
                  document
                    .getAnimations()
                    .filter((a) => a.playState === "running" && a.effect?.getComputedTiming().iterations === Infinity)
                    .map((a) => (a.effect as KeyframeEffect | null)?.target as Element | null)
                    .filter((el): el is Element => !!el && !el.closest(".xterm") && sels.some((sel) => el.closest(sel)))
                    .map((el) => `${el.tagName.toLowerCase()}.${String(el.className).split(" ").slice(0, 3).join(".")} in ${el.closest("[data-testid]")?.getAttribute("data-testid") ?? "?"}`),
                [HEAD, body],
              ),
            { message: "an endless animation on the page", timeout: 10_000 },
          )
          .toEqual([]);
        // (vi) the head's state at its rail row's level, said once.
        const level = scene.level;
        await expect(page.getByTestId("session-state-chip")).toHaveAttribute("data-level", String(level));
        // (i)–(iii) per area: the head, the shown tab.
        await budgetHolds(page, "head", HEAD);
        // The Subagents tree says a failure in red, and nothing else loud
        // (the approved drawing, 2026-12-24): apart from the needs.
        const failures = `${body} [data-testid='tree-day-counts'], ${body} [data-testid='subagent-status']`;
        await budgetHolds(page, "tab", body, false, scene.tab === "Subagents" ? failures : null);
        if (scene.tab === "Subagents") for (const words of await loudWords(page, body)) expect(words, "a loud word in the tree that is no failure").toMatch(/failed/i);
        const headLoud = await loudWords(page, HEAD);
        expect(headLoud.length, `the head's loud words ${JSON.stringify(headLoud)}`).toBeLessThanOrEqual(level >= 2 ? 1 + (await page.locator(`${HEAD} [data-testid='session-resources'][data-level='2']`).count()) : 0);
        // A chip or tag is never tinted with a status hue.
        const tinted = await page.locator(`${HEAD} [data-testid='session-state-chip'], ${body} [data-testid='subagent-status']`).evaluateAll((tags) => tags.filter((tag) => /-soft/.test(tag.className)).length);
        expect(tinted, "a status tag with a tint").toBe(0);
        // (iv) one fill per view: the reply area's Go to it while a question waits.
        const { filled, loudSelected } = await fillsAndSelection(page, "main");
        expect(filled.map((words) => words.replace(/[^A-Za-z ]/g, "").trim()), "filled accent buttons").toEqual(scene.fill);
        expect(loudSelected, "a chosen tab or segment with a loud fill").toEqual([]);
        // (vii) every fold keeps its chevron, at rest and focused. 0.5.6: the
        // folds are snapshotted first, as handles with their names read then.
        // A live `:visible` list indexed past a count read once waited 30 s
        // for a fold the settling page no longer showed (CI, cb2e99da9 and
        // cf78d54e2). One gone from the page since (a lazy area settling) is
        // skipped; one still there but hidden once focused is a product bug.
        await foldsKeepChevronsFocused(page, body);
        expect(await axeOn(page, HEAD), "axe on the head").toEqual([]);
        expect(await axeOn(page, body), "axe on the tab").toEqual([]);
      });
    }
  }
}

// (xiv) AJ-E3607 — Accounts and Apps, calm: the room's colour on every
// ring, a card's words loud only at L2 and L3, Out tinted only under live
// work; the Apps view's room chips loud only where that App's own work
// stops; the pages say low or out once per area.

/** Every runway ring in `area`: its tone, its stroke, and whether an Out
 * ring is drawn whole. */
function rings(page: Page, area: string): Promise<{ tone: string; stroke: string | null; whole: boolean }[]> {
  return page.locator(`${area} [data-testid='window-gauge'] svg`).evaluateAll((svgs) =>
    svgs.map((svg) => {
      const fill = svg.querySelector("circle[stroke-dasharray]");
      const [drawn, length] = (fill?.getAttribute("stroke-dasharray") ?? "0 1").split(" ").map(Number);
      return { tone: (svg as SVGElement).dataset.tone ?? "", stroke: fill?.getAttribute("stroke") ?? null, whole: Math.abs(drawn! - length!) < 0.01 };
    }),
  );
}

/** (vii) for a session's page (0.5.6): each fold in `area` shown when
 * snapshotted keeps its chevron at rest and focused, and stays shown when
 * focused. Handles, never a live list: a fold detached since (the page
 * settling) is skipped, at rest or after focus; each message names the
 * fold by the label read in the snapshot, so a failure never waits on a
 * fold that has gone. */
async function foldsKeepChevronsFocused(page: Page, area: string): Promise<void> {
  const folds = await page.locator(`${area} button[aria-expanded]:not([aria-haspopup])`).elementHandles();
  const labels = await Promise.all(folds.map((fold) => fold.evaluate((el) => (el.textContent ?? "").trim().slice(0, 30) || el.getAttribute("aria-label") || "a fold")));
  const attached = (fold: (typeof folds)[number]) => fold.evaluate((el) => el.isConnected);
  for (const [i, fold] of folds.entries()) {
    const label = labels[i]!;
    if (!(await attached(fold)) || !(await fold.isVisible())) continue;
    const chevron = await fold.$("svg");
    if (!chevron) continue;
    expect(await chevron.isVisible(), `chevron of ${label}, at rest`).toBe(true);
    expect(await chevron.evaluate((svg) => Number(getComputedStyle(svg).opacity)), `chevron of ${label}, at rest`).toBeGreaterThan(0.3);
    await fold.focus();
    if (!(await attached(fold))) continue;
    expect(await fold.isVisible(), `${label}: a fold disappears when focused`).toBe(true);
    expect(await chevron.isVisible(), `chevron of ${label}, focused`).toBe(true);
  }
  await Promise.all(folds.map((fold) => fold.dispose()));
}

/** The chevron of every fold in `area` stays seen at rest and focused (D-117 point 3). */
async function foldsKeepChevrons(page: Page, area: string): Promise<number> {
  const toggles = page.locator(`${area} button[aria-expanded]:not([aria-haspopup])`);
  const n = await toggles.count();
  for (let i = 0; i < n; i++) {
    const toggle = toggles.nth(i);
    if (!(await toggle.isVisible())) continue;
    const chevron = toggle.locator("svg").last();
    if ((await chevron.count()) === 0) {
      // A text fold ("Not measured yet ▸"): its arrow is its words.
      await expect(toggle).toContainText(/[▸▾]/);
      continue;
    }
    await expect(chevron).toBeVisible();
    expect(await chevron.evaluate((svg) => Number(getComputedStyle(svg).opacity))).toBeGreaterThan(0.3);
    await toggle.focus();
    await expect(chevron).toBeVisible();
  }
  return n;
}

/** How many things in `area` are said in amber or red: its loud words,
 * counted once per the level-carrying element they sit in (a chip's
 * visible words and its spoken title are one mark). */
function loudMarks(page: Page, area: string): Promise<number> {
  return page.evaluate((sel) => {
    const probe = document.createElement("span");
    document.body.appendChild(probe);
    const colour = (value: string) => {
      probe.style.color = value;
      return getComputedStyle(probe).color;
    };
    const loud = [colour("var(--color-warning)"), colour("var(--color-danger)")];
    probe.remove();
    const holders = new Set<Element>();
    for (const element of document.querySelector(sel)?.querySelectorAll<HTMLElement>("*") ?? []) {
      const own = [...element.childNodes].some((node) => node.nodeType === Node.TEXT_NODE && (node.textContent ?? "").trim() !== "");
      if (own && element.getBoundingClientRect().width > 0 && loud.includes(getComputedStyle(element).color)) holders.add(element.closest("[data-level]") ?? element);
    }
    return holders.size;
  }, area);
}

const CARD = (i: number) => `[data-testid='accounts-screen'] [data-testid='account-card']:nth-child(${i + 1})`;

/** H35 (0.5.4): every room chip at L1 in `area` (Out or low with nothing
 * running on it) and its glyph's colour against the theme's muted ink:
 * an L1 note's icon is quiet everywhere (D-117's L1), never red. */
function roomNoteGlyphs(page: Page, area: string): Promise<{ kind: string; quiet: boolean }[]> {
  return page.evaluate((sel) => {
    const probe = document.createElement("span");
    document.body.appendChild(probe);
    probe.style.color = "var(--color-muted)";
    const muted = getComputedStyle(probe).color;
    probe.remove();
    return [...(document.querySelector(sel)?.querySelectorAll<HTMLElement>("[data-kind][data-level='1']") ?? [])]
      .map((chip) => ({ chip, glyph: chip.querySelector("svg") }))
      .filter(({ glyph }) => glyph !== null)
      .map(({ chip, glyph }) => ({ kind: chip.dataset.kind ?? "", quiet: getComputedStyle(glyph!).color === muted }));
  }, area);
}

for (const theme of ["dark", "light"] as const) {
  for (const day of ["busy", "quiet"] as const) {
    for (const size of day === "busy" ? [WIDE, NARROW] : [WIDE]) {
      test(`(xiv) Accounts: a ${day} day is calm, loud only where live work stops — ${size.width}, ${theme}`, async ({ page }) => {
        await openAccounts(page, theme, size, day, "accounts", true);
        const cards = await page.getByTestId("account-card").evaluateAll((all) =>
          all.map((card) => ({
            level: Number((card as HTMLElement).dataset.level),
            live: Number((card as HTMLElement).dataset.live),
            lefts: [...card.querySelectorAll("[data-testid='window-gauge'] svg text")].map((t) => Number((t.textContent ?? "").replace("%", ""))).filter((n) => Number.isFinite(n)),
            tinted: card.querySelector("[data-testid='account-out']")?.className.includes("bg-danger-soft") ?? false,
            name: card.querySelector("[data-testid='account-name']")?.textContent ?? "",
          })),
        );
        expect(cards).toHaveLength(4);
        for (const card of cards) {
          // Its level is the one quota rule, from its tightest window and the sessions on it.
          expect(card.level, card.name).toBe(attentionLevel({ need: "quota", left: Math.min(...card.lefts), liveSessions: card.live }));
          // The Out line is tinted only while work runs on it.
          expect(card.tinted, `${card.name}: the Out line's tint`).toBe(card.level === 3);
        }
        expect(cards.filter((c) => c.level === 2).length).toBe(LOUD_ACCOUNTS[day][2]);
        expect(cards.filter((c) => c.level === 3).length).toBe(LOUD_ACCOUNTS[day][3]);
        for (let i = 0; i < cards.length; i++) {
          await budgetHolds(page, `card ${cards[i]!.name}`, CARD(i));
          if (cards[i]!.level < 2) expect(await loudWords(page, CARD(i)), `${cards[i]!.name}: amber or red words on a calm card`).toEqual([]);
          else expect(await loudMarks(page, CARD(i)), `${cards[i]!.name}: loud once`).toBe(1);
        }
        // H35: an Account out (or low) with nothing running is a note: its chip's glyph quiet.
        const notes = await roomNoteGlyphs(page, "[data-testid='accounts-screen']");
        expect(notes.length, "the out Account with nothing running draws its note chip").toBeGreaterThan(0);
        for (const note of notes) expect(note, "an L1 room chip's glyph").toEqual({ kind: note.kind, quiet: true });
        // H35: the top bar's out count is red only while work runs on an out
        // Account (busy: Personal under its open sessions); out with nothing
        // running (Side project) it is quiet, still saying how many.
        const count = await page.getByTestId("header-room-count").evaluate((el) => ({ level: Number((el as HTMLElement).dataset.level), loud: el.className.includes("text-danger"), words: el.textContent ?? "" }));
        expect(count, "the top bar's out count").toEqual({ level: day === "busy" ? 3 : 1, loud: day === "busy", words: expect.stringMatching(/\d accounts? out/) });
        // H35: the rail's icon-only Out marks: red at L3 only, a muted glyph at L1.
        const railMarks = await page.locator("[data-testid='rail'] [data-testid='place-room'], [data-testid='rail'] [data-testid='rail-idle-room']").evaluateAll((all) => all.map((el) => ({ kind: (el as HTMLElement).dataset.kind ?? "", level: Number((el as HTMLElement).dataset.level), loud: el.className.includes("text-danger") })));
        for (const mark of railMarks) expect(mark.loud, `a rail mark ${JSON.stringify(mark)}`).toBe(mark.kind === "out" && mark.level === 3);
        // (At 1024 the rail is folded away.)
        if (size.width === WIDE.width) expect(railMarks.some((mark) => mark.kind === "out" && mark.level === 3), "Claude app · Personal's Out mark red under its sessions").toBe(day === "busy");
        for (const note of await roomNoteGlyphs(page, "[data-testid='rail']")) expect(note, "an L1 rail mark's glyph").toEqual({ kind: note.kind, quiet: true });
        // The rings: the room's colour, never the accent; Out the whole ring in red.
        for (const ring of await rings(page, "[data-testid='accounts-screen']")) {
          expect(ring.stroke ?? "", "a ring in the accent").not.toContain("accent");
          if (ring.tone === "out") expect(ring.whole && (ring.stroke ?? "").includes("danger-strong"), "Out drawn whole in red").toBe(true);
          if (ring.tone === "healthy") expect(ring.stroke).toContain("success-strong");
        }
        const { filled, loudSelected } = await fillsAndSelection(page, "[data-testid='accounts-screen']");
        expect(filled, "the view's one fill").toEqual(["Add an app"]);
        expect(loudSelected).toEqual([]);
        expect(await loops(page, "[data-testid='accounts-screen']")).toBe(0);
        expect(await foldsKeepChevrons(page, "[data-testid='accounts-screen']")).toBeGreaterThan(0);
        expect(await axeOn(page, "[data-testid='accounts-screen']"), "axe on Accounts").toEqual([]);
      });
    }
  }

  test(`(xiv) Accounts' Apps view: a room chip is loud only where that App's own work stops — ${theme}`, async ({ page }) => {
    await openAccounts(page, theme, WIDE, "busy", "apps", true);
    await budgetHolds(page, "apps", "[data-testid='accounts-apps']");
    const chips = await page.getByTestId("accounts-app-room").evaluateAll((all) => all.map((chip) => ({ level: Number((chip as HTMLElement).dataset.level), loud: /text-(danger|warning)/.test(chip.className.split(" ").filter((c) => c.startsWith("text-")).join(" ")), kind: (chip as HTMLElement).dataset.kind })));
    expect(chips.length).toBeGreaterThan(2);
    for (const chip of chips) expect(chip.loud, JSON.stringify(chip)).toBe(chip.level >= (chip.kind === "out" ? 3 : 2));
    expect(chips.filter((c) => c.loud).length, "Claude app · Personal out under its sessions, ChatGPT at 8 % under its own").toBe(2);
    // H35: a chip at L1 (nothing of that App's own runs on it) has a quiet glyph.
    for (const note of await roomNoteGlyphs(page, "[data-testid='accounts-apps']")) expect(note, "an L1 room chip's glyph").toEqual({ kind: note.kind, quiet: true });
    // No frame, no rules (round 2); the kind chips are their fill.
    const list = await page.getByTestId("accounts-apps").evaluate((ul) => ({ border: getComputedStyle(ul).borderTopWidth, rules: [...ul.children].filter((li) => getComputedStyle(li).borderTopWidth !== "0px").length }));
    expect(list).toEqual({ border: "0px", rules: 0 });
    expect(await axeOn(page, "[data-testid='accounts-screen']"), "axe on the Apps view").toEqual([]);
  });

  for (const [name, which] of [["Claude Pro", "out"], ["Codex Pro", "low"]] as const) {
    test(`(xiv) an Account's page, ${which}: low or out said once per area, its limits calm — ${theme}`, async ({ page }) => {
      await openAccountPage(page, theme, WIDE, name, "busy", true);
      for (const area of ["[data-testid='page-header']", "[data-testid='account-affects']", "[data-testid='account-limits']"]) await budgetHolds(page, area, area);
      // What this affects and the header carry it; Limits keeps the room's colour in calm words.
      expect(await loudWords(page, "[data-testid='account-limits']"), "loud words in Limits").toEqual([]);
      expect(await loudMarks(page, "[data-testid='account-affects']"), "What this affects says it once").toBe(1);
      for (const ring of await rings(page, "[data-testid='account-limits']")) expect(ring.stroke ?? "").not.toContain("accent");
      const { filled } = await fillsAndSelection(page, "[data-testid='account-page']");
      expect(filled, "the page's one fill").toEqual(["New session"]);
      expect(await loops(page, "[data-testid='account-page']")).toBe(0);
      expect(await axeOn(page, "[data-testid='account-page']"), "axe on the Account's page").toEqual([]);
    });
  }

  for (const [app, size] of [["Claude app · Work Max", WIDE], ["Claude app · Work Max", NARROW], ["Claude Code CLI · Work Max", WIDE]] as const) {
    test(`(xiv) an App's page is calm: ${app} — ${size.width}, ${theme}`, async ({ page }) => {
      await openAppPage(page, theme, size, app, "busy", true);
      await budgetHolds(page, "header", "[data-testid='page-header']");
      expect(await loudWords(page, "[data-testid='account-limits']"), "loud words in Limits").toEqual([]);
      for (const ring of await rings(page, "[data-testid='app-page']")) expect(ring.stroke ?? "").not.toContain("accent");
      const kind = await page.getByTestId("page-header").getByTestId("app-kind").evaluate((chip) => getComputedStyle(chip).borderTopColor);
      expect(kind, "the kind chip without an edge").toBe("rgba(0, 0, 0, 0)");
      const { filled } = await fillsAndSelection(page, "[data-testid='app-page']");
      expect(filled.length, `one fill: ${JSON.stringify(filled)}`).toBe(1);
      expect(await loops(page, "[data-testid='app-page']")).toBe(0);
      expect(await axeOn(page, "[data-testid='app-page']"), "axe on the App's page").toEqual([]);
    });
  }
}

// (xvii) AJ-E3612 — Settings, calm, inside D-126's rich look: every pane
// on the Settings world (`openSettingsPane`: a Keep alive paused, an App
// that can't be started from here, an optional permission not asked, a
// paired Mac, two mutes), both themes, 1280 and 1024. Nothing in a resting
// pane is amber or red (no setting here stops work: the optional
// permissions say what works without them); a fact about a setting is a
// note (L1: data-level 1, ink-2 words, a muted glyph); one filled primary
// at most per pane, and exactly the panes that offer one (a switch's fill
// is its on state, the kit's, not a primary: counted apart, on exactly
// when checked); a chosen segment never a loud fill; nothing loops; every
// fold keeps its chevron, at rest and focused; axe clean.
const SETTINGS = "[data-testid='settings-screen']";
/** The one filled primary a pane offers at rest on the Settings world. */
const SETTINGS_PRIMARY: Partial<Record<(typeof SETTINGS_PANES)[number], string>> = {
  "Agent access": "Yes, let them work together",
  Advanced: "Connect account",
};

/** The filled accent buttons in Settings (switches apart), and each
 * switch's fill against its state. */
function settingsFills(page: Page): Promise<{ primaries: string[]; switches: { on: boolean; filled: boolean }[] }> {
  return page.evaluate((sel) => {
    const probe = document.createElement("span");
    document.body.appendChild(probe);
    const colour = (value: string) => {
      probe.style.color = value;
      return getComputedStyle(probe).color;
    };
    const accent = [colour("var(--color-accent-fill)"), colour("var(--color-accent)")];
    probe.remove();
    const shown = [...(document.querySelector(sel)?.querySelectorAll<HTMLElement>("button") ?? [])].filter((b) => b.getBoundingClientRect().width > 0);
    const filled = (b: HTMLElement) => accent.includes(getComputedStyle(b).backgroundColor);
    return {
      primaries: shown.filter((b) => b.getAttribute("role") !== "switch" && filled(b)).map((b) => (b.textContent ?? "").trim().slice(0, 40)),
      switches: shown.filter((b) => b.getAttribute("role") === "switch" && !(b as HTMLButtonElement).disabled).map((b) => ({ on: b.getAttribute("aria-checked") === "true", filled: filled(b) })),
    };
  }, SETTINGS);
}

for (const theme of ["dark", "light"] as const) {
  for (const size of [WIDE, NARROW]) {
    for (const pane of SETTINGS_PANES) {
      test(`(xvii) Settings › ${pane} is calm — ${size.width}, ${theme}`, async ({ page }) => {
        await openSettingsPane(page, theme, size, pane, true);
        // What a pane reads on open (Desktop apps' places, Accounts' tools).
        await page.waitForLoadState("networkidle");
        await budgetHolds(page, `Settings › ${pane}`, SETTINGS);
        expect(await loudWords(page, SETTINGS), `amber or red words in Settings › ${pane}`).toEqual([]);
        // A fact about a setting is a note: L1, its words ink-2, its glyph muted.
        const notes = await page.locator(`${SETTINGS} [data-tone='note']`).evaluateAll((all) => all.map((note) => ({ level: (note as HTMLElement).dataset.level, words: note.className.includes("text-ink-2"), glyph: (note.querySelector("svg")?.getAttribute("class") ?? "").includes("text-muted") })));
        for (const note of notes) expect(note, "a note's look").toEqual({ level: "1", words: true, glyph: true });
        if (pane === "Desktop apps") {
          await expect(page.getByTestId("desktop-place-paused")).toBeVisible();
          await expect(page.getByTestId("desktop-place-cannot-start")).toBeVisible();
          expect(notes.length, "the paused and the can't-start notes").toBe(2);
        }
        const { primaries, switches } = await settingsFills(page);
        expect(primaries, `the filled primary on ${pane}`).toEqual(SETTINGS_PRIMARY[pane] ? [SETTINGS_PRIMARY[pane]] : []);
        for (const one of switches) expect(one.filled, "a switch is filled exactly while it is on").toBe(one.on);
        const { loudSelected } = await fillsAndSelection(page, SETTINGS);
        expect(loudSelected, "a chosen segment or pane with a loud fill").toEqual([]);
        expect(await loops(page, SETTINGS)).toBe(0);
        // D-117 point 3: every fold (not a menu, not the search) keeps its chevron.
        const folds = page.locator(`${SETTINGS} [data-pane] button[aria-expanded]:not([aria-haspopup]):not([role='combobox'])`);
        for (let i = 0; i < (await folds.count()); i++) {
          const fold = folds.nth(i);
          if (!(await fold.isVisible())) continue;
          const chevron = fold.locator("svg").first();
          await expect(chevron, `chevron of ${(await fold.textContent())?.trim().slice(0, 40)}`).toBeVisible();
          expect(await chevron.evaluate((svg) => Number(getComputedStyle(svg).opacity))).toBeGreaterThan(0.3);
          await fold.focus();
          await expect(chevron).toBeVisible();
        }
        expect(await axeOn(page, SETTINGS), `axe on Settings › ${pane}`).toEqual([]);
      });
    }
  }

  test(`(xvii) Settings: the folds are there, each with its chevron — ${theme}`, async ({ page }) => {
    const counts: Record<string, number> = {};
    // Notifications has no fold since D-126 rebuilt it (AJ-E3619 rank 1,
    // 6386a3ba4): quiet hours, once behind "More", is a switch with its
    // hours in view, and the other parts are Sections.
    for (const pane of ["Sessions", "Agent access", "Privacy", "Advanced"] as const) {
      await openSettingsPane(page, theme, WIDE, pane);
      counts[pane] = await page.locator(`${SETTINGS} [data-pane] button[aria-expanded]:not([aria-haspopup]):not([role='combobox'])`).count();
    }
    // Terminal; each of three pools; the providers' terms; the cache's and
    // the timings'. J38 (0.5.5, D-168): a claim is a plain row now, its
    // tests no longer a fold of its own, so Privacy keeps the one fold.
    expect(counts.Sessions).toBeGreaterThanOrEqual(1);
    expect(counts["Agent access"]).toBeGreaterThanOrEqual(3);
    expect(counts.Privacy).toBe(1);
    expect(counts.Advanced).toBeGreaterThanOrEqual(2);
  });

  test(`(xvii) Settings: a search dims what it misses in quiet words, never loud — ${theme}`, async ({ page }) => {
    await openSettingsPane(page, theme, WIDE, "General", true);
    await page.getByRole("combobox", { name: "Search settings" }).fill("keep alive");
    await expect(page.getByTestId("settings-search-results")).toBeVisible();
    await expect(page.locator("[data-testid='settings-nav'] [data-dimmed='true']").first()).toBeVisible();
    await budgetHolds(page, "Settings, searching", SETTINGS);
    expect(await loudWords(page, SETTINGS)).toEqual([]);
    expect(await axeOn(page, SETTINGS), "axe on Settings while searching").toEqual([]);
  });
}

// (xix) AJ-E3614 — sheets, dialogs and toasts, calm (D-117 read with
// D-126 as Settings' (xvii) does): each scene's area (the dialog, the
// palette, the banner, the toast stack) holds (i)–(iii), says amber or red
// only where its level does (a failed toast's ✕, L3; the wrong account's,
// the recovery code's and the restore plan's need, L2, is its one
// needs-you Alert, whose bell is the amber mark beside ink words, since
// D-126 batches 2 and 3 rebuilt them: c9f7f9a71, 9289cc881, 37645b005),
// spends at most one filled accent button
// (the sheet's primary; a note's banner none), draws nothing chosen in a
// loud fill (viii), every note quiet, nothing loops (v), every fold with
// its chevron (vii), axe clean.
/** The words a scene may say in amber or red, each its level's one mark. */
const SHEET_LOUD: Record<string, string[]> = {
  "toast-error": ['span "✕"'],
};
/** The scenes whose need waits on the user (L2): said once, by one
 * needs-you Alert with its bell in amber. */
const SHEET_NEEDS = new Set(["dialog-the-wrong-account", "dialog-the-recovery-code", "dialog-the-restore-plan"]);
/** The filled accent buttons a scene shows at rest, when not one at most. */
const SHEET_FILLS: Record<string, number> = { "banner-offline": 0, palette: 0, "palette-offline": 0, "toast-undo": 0, "toast-error": 0 };

for (const theme of ["dark", "light"] as const) {
  for (const scene of SHEET_SCENES) {
    for (const size of scene.sizes) {
      test(`(xix) ${scene.name} is calm — ${size.width}, ${theme}`, async ({ page }) => {
        await scene.open(page, theme, size);
        // Motion allowed: the reduced-motion rule would hide what loops.
        await page.emulateMedia({ reducedMotion: "no-preference", colorScheme: theme });
        const area = page.locator(scene.area).last();
        await expect(area).toBeVisible();
        // The shown one, marked so every reading below is on it alone.
        await area.evaluate((el) => el.setAttribute("data-budget-area", ""));
        const AREA = "[data-budget-area]";
        // What arrives (a fade, a hover's transition) finished: axe reads
        // colours as they rest.
        await page.waitForFunction(() => document.getAnimations().every((a) => a.playState !== "running" || a.effect?.getComputedTiming().iterations === Infinity));
        // A destructive action keeps its danger style (the ruling): counted
        // apart, and only ever the kit's danger button.
        const DANGER = "[data-danger]";
        for (const tag of await page.locator(`${AREA} ${DANGER}`).evaluateAll((all) => all.map((el) => el.tagName))) expect(tag).toBe("BUTTON");
        await budgetHolds(page, scene.name, AREA, false, DANGER);
        expect(await loudWords(page, AREA, DANGER), `amber or red words in ${scene.name}`).toEqual(SHEET_LOUD[scene.name] ?? []);
        if (SHEET_NEEDS.has(scene.name)) {
          const needs = await page.locator(`${AREA} [data-level='needs-you']`).evaluateAll((all) => {
            const probe = document.createElement("span");
            document.body.appendChild(probe);
            probe.style.color = "var(--color-warning)";
            const amber = getComputedStyle(probe).color;
            probe.remove();
            return all.filter((alert) => alert.getBoundingClientRect().width > 0).map((alert) => getComputedStyle(alert.querySelector("svg")!).color === amber);
          });
          expect(needs, `${scene.name}: its need, one needs-you Alert with an amber mark`).toEqual([true]);
        }
        const fills = await page.evaluate((sel) => {
          const probe = document.createElement("span");
          document.body.appendChild(probe);
          const colour = (value: string) => {
            probe.style.color = value;
            return getComputedStyle(probe).color;
          };
          const accent = [colour("var(--color-accent-fill)"), colour("var(--color-accent)")];
          probe.remove();
          return [...(document.querySelector(sel)?.querySelectorAll<HTMLElement>("button") ?? [])]
            .filter((b) => b.getBoundingClientRect().width > 0 && b.getAttribute("role") !== "switch" && b.getAttribute("role") !== "checkbox" && accent.includes(getComputedStyle(b).backgroundColor))
            .map((b) => (b.textContent ?? "").trim().slice(0, 40));
        }, AREA);
        const want = SHEET_FILLS[scene.name];
        if (want === undefined) expect(fills.length, `filled accent buttons in ${scene.name}: ${JSON.stringify(fills)}`).toBeLessThanOrEqual(1);
        else expect(fills, `filled accent buttons in ${scene.name}`).toHaveLength(want);
        const { loudSelected } = await fillsAndSelection(page, AREA);
        expect(loudSelected, `something chosen in a loud fill in ${scene.name}`).toEqual([]);
        // A note: L1, ink-2 words, its glyph muted.
        const notes = await page.locator(`${AREA} [data-tone='note']`).evaluateAll((all) =>
          all.map((note) => {
            const glyph = note.querySelector("svg, [aria-hidden='true']");
            return { level: (note as HTMLElement).dataset.level, words: getComputedStyle(note).color, glyph: glyph ? getComputedStyle(glyph).color : null };
          }),
        );
        const quiet = await page.evaluate(() => {
          const probe = document.createElement("span");
          document.body.appendChild(probe);
          probe.style.color = "var(--color-ink-2)";
          const ink2 = getComputedStyle(probe).color;
          probe.style.color = "var(--color-muted)";
          const muted = getComputedStyle(probe).color;
          probe.remove();
          return { ink2, muted };
        });
        for (const note of notes) expect(note, `a note in ${scene.name}`).toEqual({ level: "1", words: quiet.ink2, glyph: quiet.muted });
        if (scene.name === "palette-offline") expect(notes, "the palette's offline line is a note").toHaveLength(1);
        expect(await loops(page, AREA), `something loops in ${scene.name}`).toBe(0);
        await foldsKeepChevrons(page, AREA);
        expect(await axeOn(page, AREA), `axe on ${scene.name}`).toEqual([]);
      });
    }
  }
}

// (xv) AJ-E3609 — History, calm: a quiet record, a failure marked once.
/** A History row's level, the one rule's: stopped with an error is L3,
 * every other ended session calm. */
function historyLevel(key: string): number {
  const session = HISTORY_FIXTURE.sessions.find((s) => `s/${s.id}` === key);
  return session?.status === "failed" ? attentionLevel({ need: "failed" }) : attentionLevel({ state: "ended" });
}

for (const theme of ["dark", "light"] as const) {
  for (const size of [WIDE, NARROW]) {
    test(`(xv) History: the Ended list is calm, a failure loud once — ${size.width}, ${theme}`, async ({ page }) => {
      await openHistory(page, theme, size, "ended", true);
      const LIST = "[data-testid='page-sessions-list']";
      await budgetHolds(page, "history", "[data-testid='history']");
      const rows = await page.locator(`${LIST} [data-testid='page-session-item']`).evaluateAll((all) =>
        all.map((li) => ({
          key: (li as HTMLElement).dataset.key ?? "",
          level: Number((li as HTMLElement).dataset.level),
          marked: li.querySelector("[data-testid='page-session-state'] .level-mark[data-level='3']") !== null,
          appDot: li.querySelector("[data-testid='page-session-app-dot'] [data-app]") !== null,
          rule: getComputedStyle(li.parentElement!).borderTopWidth,
        })),
      );
      expect(rows.length).toBeGreaterThan(6);
      for (const row of rows) {
        // (vi) its level is the one rule's.
        expect(row.level, row.key).toBe(historyLevel(row.key));
        // The L3 mark before its words; the corner dot the App's (root cause 6).
        expect(row.marked, `${row.key}: the level's mark`).toBe(row.level === 3);
        expect(row.appDot, `${row.key}: the App's dot at the icon's corner`).toBe(true);
        expect(row.rule, `${row.key}: a rule between rows`).toBe("0px");
      }
      // Exactly the failures are loud: one red word each, nothing else.
      const loud = await loudWords(page, LIST);
      expect(loud.length, JSON.stringify(loud)).toBe(rows.filter((r) => r.level === 3).length);
      for (const words of loud) expect(words).toContain("Stopped with an error");
      // The day labels: no band, no rule.
      const heads = await page.getByTestId("page-sessions-group").evaluateAll((all) => all.map((h) => ({ fill: getComputedStyle(h).backgroundColor, rule: getComputedStyle(h).borderBottomWidth })));
      expect(heads.length).toBeGreaterThan(1);
      for (const head of heads) expect(head).toEqual({ fill: "rgba(0, 0, 0, 0)", rule: "0px" });
      const { filled, loudSelected } = await fillsAndSelection(page, "[data-testid='history']");
      expect(filled, "filled accent buttons on History").toEqual([]);
      expect(loudSelected, "Ended or a filter chosen with a loud fill").toEqual([]);
      expect(await loops(page, "[data-testid='history']")).toBe(0);
      // No fold of History's own today; any it gains keeps its chevron.
      await foldsKeepChevrons(page, LIST);
      expect(await axeOn(page, "[data-testid='history']"), "axe on History").toEqual([]);
    });
  }

  test(`(xv) History: the Archived list is calm — ${theme}`, async ({ page }) => {
    await openHistory(page, theme, WIDE, "archived", true);
    await expect(page.getByTestId("page-session-row")).toHaveCount(1);
    await budgetHolds(page, "archived", "[data-testid='history']");
    expect(await loudWords(page, "[data-testid='page-sessions-list']")).toEqual([]);
    expect(await axeOn(page, "[data-testid='history']"), "axe on History's Archived").toEqual([]);
  });
}

// (xvi) AJ-E3610 — This Mac, calm: grey when the Mac is fine, amber when
// tight, red under pressure; Processes and your Macs quiet but for what
// waits on you.
/** Each day's expectations, from the preview's readings (`preview/machine.ts`):
 * the Mac's level, and each gauge's (its own reason's): tight has memory
 * pressure and a growing swap (tight); under pressure has the swap at
 * pressure and the processor tight. */
const MAC: Record<MacDay, { level: number; cpu: string; swap: string; heavy: number }> = {
  calm: { level: 0, cpu: "0", swap: "0", heavy: 0 },
  warning: { level: 2, cpu: "0", swap: "2", heavy: 1 },
  critical: { level: 3, cpu: "2", swap: "3", heavy: 1 },
};

for (const theme of ["dark", "light"] as const) {
  for (const day of ["calm", "warning", "critical"] as const) {
    for (const size of day === "critical" ? [WIDE] : [WIDE, NARROW]) {
      test(`(xvi) This Mac: ${day} — ${size.width}, ${theme}`, async ({ page }) => {
        await openThisMac(page, theme, size, day, undefined, true);
        const want = MAC[day];
        const OVERVIEW = "[data-testid='this-mac-overview']";
        // Said once on the head in its level's colour, and by the state line's glyph.
        await expect(page.getByTestId("this-mac-head-level")).toHaveAttribute("data-level", String(want.level));
        await expect(page.getByTestId("this-mac-level")).toHaveAttribute("data-level", String(want.level));
        expect(await loudMarks(page, "[data-testid='page-header']"), "the head says the level").toBe(want.level >= 2 ? 1 : 0);
        await budgetHolds(page, "head", "[data-testid='page-header']");
        await budgetHolds(page, "overview", OVERVIEW);
        // Calm: a faint, still glyph and quiet words; nothing loud anywhere on the page.
        if (day === "calm") {
          expect(await loudWords(page, "[data-testid='this-mac-page']"), "loud words on a calm Mac").toEqual([]);
          const glyph = await page.getByTestId("this-mac-level").locator("span[aria-hidden='true']").first().evaluate((el) => {
            const probe = document.createElement("span");
            document.body.appendChild(probe);
            probe.style.color = "var(--color-faint)";
            const faint = getComputedStyle(probe).color;
            probe.remove();
            return getComputedStyle(el).color === faint;
          });
          expect(glyph, "calm's glyph is the faint grey").toBe(true);
        }
        // The state line's glyph, the heavy figure: the overview's only loud marks.
        expect(await loudWords(page, "[data-testid='this-mac-using']"), "What's using it: the heavy figure in ink").toEqual([]);
        if (want.heavy > 0) expect((await loudWords(page, "[data-testid='this-mac-heavy']")).length, "the heavy figure, once").toBe(want.heavy);
        // Gauges neutral until their own threshold.
        await expect(page.getByTestId("this-mac-cpu").getByRole("meter")).toHaveAttribute("data-gauge-level", want.cpu);
        await expect(page.getByTestId("this-mac-swap").getByRole("meter")).toHaveAttribute("data-gauge-level", want.swap);
        // The memory gauge's parts: greys and stripes, never a status hue or the accent.
        const parts = await page.getByTestId("this-mac-memory-parts").locator("[data-part] > span").evaluateAll((marks) => {
          const probe = document.createElement("span");
          document.body.appendChild(probe);
          const loud = ["accent", "accent-fill", "warning", "warning-strong", "danger", "danger-strong", "success", "success-strong", "live", "live-strong"].map((name) => {
            probe.style.color = `var(--color-${name})`;
            return getComputedStyle(probe).color;
          });
          probe.remove();
          return marks.filter((mark) => loud.includes(getComputedStyle(mark).backgroundColor)).length;
        });
        expect(parts, "a memory part in a status hue or the accent").toBe(0);
        const { filled, loudSelected } = await fillsAndSelection(page, "[data-testid='this-mac-page']");
        expect(filled, "filled accent buttons on This Mac").toEqual([]);
        expect(loudSelected, "a tab chosen with a loud fill").toEqual([]);
        expect(await loops(page, "[data-testid='this-mac-page']")).toBe(0);
        expect(await foldsKeepChevrons(page, OVERVIEW)).toBeGreaterThan(0);
        expect(await axeOn(page, "[data-testid='this-mac-page']"), "axe on This Mac").toEqual([]);
      });
    }
  }

  test(`(xvi) This Mac's Processes tab: rows quiet, their glyphs carry the hue — ${theme}`, async ({ page }) => {
    await openThisMac(page, theme, WIDE, "warning", "processes", true);
    await expect(page.getByTestId("process-views")).toBeVisible();
    await budgetHolds(page, "processes", "[data-testid='this-mac-page'] [data-testid^='page-panel-']:not([hidden])");
    expect(await loudWords(page, "[data-testid='process-views']"), "the views' counts").toEqual([]);
    expect(await axeOn(page, "[data-testid='this-mac-page']"), "axe on This Mac's Processes").toEqual([]);
  });

  for (const size of [WIDE, NARROW]) {
    test(`(xvi) Processes: only a stop that didn't take is loud, once — ${size.width}, ${theme}`, async ({ page }) => {
      await openProcesses(page, theme, size, true);
      await budgetHolds(page, "processes", "[data-testid='processes-page']");
      // The tallies: figures in ink, "didn't stop" loud (L3, its mark), the rest quiet.
      expect(await loudMarks(page, "[data-testid='processes-tallies']"), "loud tallies").toBe(1);
      await expect(page.getByTestId("tally-didnt-stop")).toHaveAttribute("data-level", "3");
      expect(await loudWords(page, "[data-testid='tally-clean']"), "to clean up, a note").toEqual([]);
      // The rows: no loud words; each state's hue on its glyph, its words in ink-2.
      expect(await loudWords(page, "[data-testid='process-tree']"), "loud words in the table").toEqual([]);
      expect(await loudWords(page, "[data-testid='process-views']"), "the views' counts").toEqual([]);
      const chips = await page.getByTestId("process-state").evaluateAll((all) => {
        const probe = document.createElement("span");
        document.body.appendChild(probe);
        const colour = (name: string) => {
          probe.style.color = `var(--color-${name})`;
          return getComputedStyle(probe).color;
        };
        const want: Record<string, string> = { left_behind: colour("muted"), left_behind_closed: colour("muted"), didnt_stop: colour("danger"), working: colour("live") };
        const ink2 = colour("ink-2");
        probe.remove();
        return all.map((chip) => ({ state: (chip as HTMLElement).dataset.state ?? "", words: getComputedStyle(chip).color === ink2, glyph: want[(chip as HTMLElement).dataset.state ?? ""] ? getComputedStyle(chip.querySelector("svg")!).color === want[(chip as HTMLElement).dataset.state ?? ""] : true }));
      });
      expect(chips.length).toBeGreaterThan(5);
      for (const chip of chips) expect(chip, chip.state).toEqual({ state: chip.state, words: true, glyph: true });
      // No rule between the table's rows.
      const rules = await page.locator("[data-testid='process-tree'] [role='row'][data-row-index]").evaluateAll((all) => all.filter((row) => getComputedStyle(row).borderBottomWidth !== "0px").length);
      expect(rules, "rules between rows").toBe(0);
      const { filled, loudSelected } = await fillsAndSelection(page, "[data-testid='processes-page']");
      expect(filled, "filled accent buttons on Processes (the rules' switches are the kit's)").toEqual([]);
      expect(loudSelected).toEqual([]);
      expect(await loops(page, "[data-testid='processes-page']")).toBe(0);
      // The tree's folds keep their chevrons.
      const folds = page.locator("[data-testid='process-tree'] button[aria-label='Fold'], [data-testid='process-tree'] button[aria-label='Unfold']");
      expect(await folds.count()).toBeGreaterThan(2);
      for (let i = 0; i < (await folds.count()); i++) {
        const chevron = folds.nth(i).locator("svg");
        await expect(chevron).toBeVisible();
        expect(await chevron.evaluate((svg) => Number(getComputedStyle(svg).opacity))).toBeGreaterThan(0.3);
      }
      expect(await axeOn(page, "[data-testid='processes-page']"), "axe on Processes").toEqual([]);
    });
  }

  for (const [day, size] of [["paired", WIDE], ["paired", NARROW], ["none", WIDE]] as const) {
    test(`(xvi) your Macs: ${day} — ${size.width}, ${theme}`, async ({ page }) => {
      await openMacs(page, theme, size, day, true);
      await budgetHolds(page, "your Macs", "[data-testid='fleet-screen']");
      expect(await loudWords(page, "[data-testid='fleet-screen']"), "loud words with no sync diverged").toEqual([]);
      if (day === "paired") {
        await expect(page.getByTestId("fleet-peer")).toHaveCount(3);
        const tags = await page.locator("[data-testid='fleet-connection'], [data-testid='fleet-sync']").evaluateAll((all) => all.map((tag) => getComputedStyle(tag.firstElementChild!).backgroundColor));
        const neutral = await page.evaluate(() => {
          const probe = document.createElement("span");
          document.body.appendChild(probe);
          probe.style.backgroundColor = "var(--color-surface-2)";
          const fill = getComputedStyle(probe).backgroundColor;
          probe.remove();
          return fill;
        });
        for (const fill of tags) expect(fill, "a connection or sync tag tinted").toBe(neutral);
        const edges = await page.getByTestId("fleet-connection-banner").evaluateAll((all) => all.map((b) => getComputedStyle(b).borderTopWidth));
        expect(edges).toEqual(["0px", "0px"]);
      }
      const { filled, loudSelected } = await fillsAndSelection(page, "[data-testid='fleet-screen']");
      expect(filled, "the one fill").toEqual(["Add a machine…"]);
      expect(loudSelected).toEqual([]);
      expect(await loops(page, "[data-testid='fleet-screen']")).toBe(0);
      await foldsKeepChevrons(page, "[data-testid='fleet-screen']");
      expect(await axeOn(page, "[data-testid='fleet-screen']"), "axe on your Macs").toEqual([]);
    });
  }
}

// (xviii) AJ-E3604 — Projects, calm: twelve projects, only the ones that
// need you loud, once; a project's page says its needs once and its
// checkout's facts as notes.
/** A session's need on the needs list, by its status (the preview's). */
const NEED_OF: Record<string, string> = { failed: "failed", stuck: "stuck", waiting_user: "asks", quota_blocked: "limit" };
/** A project's level on `day`: the one rule's highest over its sessions' needs. */
function projectLevel(day: ProjectsDay, projectId: string): number {
  const world = day === "busy" ? PROJECTS_BUSY : PROJECTS_TYPICAL;
  return Math.max(0, ...world.sessions.filter((s) => s.project_id === projectId && NEED_OF[s.status]).map((s) => attentionLevel({ need: NEED_OF[s.status]! })));
}

for (const theme of ["dark", "light"] as const) {
  for (const [day, size] of [["typical", WIDE], ["typical", NARROW], ["busy", WIDE]] as const) {
    test(`(xviii) Projects: a ${day} day is calm, loud only where a project needs you — ${size.width}, ${theme}`, async ({ page }) => {
      await openProjects(page, theme, size, day, true);
      const SCREEN = "[data-testid='projects-screen']";
      await budgetHolds(page, "projects", SCREEN);
      const rows = await page.getByTestId("project-row-item").evaluateAll((all) =>
        all.map((li) => ({
          id: li.querySelector<HTMLElement>("[data-project-id]")!.dataset.projectId!,
          level: Number((li as HTMLElement).dataset.level),
          rule: `${getComputedStyle(li).borderTopWidth} ${getComputedStyle(li).borderBottomWidth}`,
          mark: li.querySelector("[data-testid='project-row-needs'] .level-mark")?.getAttribute("data-level") ?? null,
        })),
      );
      expect(rows).toHaveLength(12);
      for (const row of rows) {
        // (vi) its level is the one rule's; the mark says it (L2 dot, L3 ✕).
        expect(row.level, row.id).toBe(projectLevel(day, row.id));
        expect(row.mark, `${row.id}: its level's mark`).toBe(row.level >= 2 ? String(row.level) : null);
        expect(row.rule, `${row.id}: a rule between rows`).toBe("0px 0px");
      }
      const loudRows = rows.filter((r) => r.level >= 2).length;
      expect(loudRows, "the fixture's loud projects").toBe(day === "busy" ? 3 : 1);
      // Exactly one loud word per loud row: its most pressing need.
      const loud = await loudWords(page, "[data-testid='projects-list']");
      expect(loud.length, JSON.stringify(loud)).toBe(loudRows);
      // The heads without a rule; no tag tinted with a status hue.
      expect(await page.locator(`${SCREEN} [aria-hidden='true'].grid`).first().evaluate((head) => getComputedStyle(head).borderBottomWidth)).toBe("0px");
      const tinted = await page.locator(`${SCREEN} [data-testid='projects-list'] *`).evaluateAll((all) => all.filter((el) => /bg-(warning|danger|accent|live|success)-soft/.test(el.className.toString())).length);
      expect(tinted, "a tinted tag in the list").toBe(0);
      // (iv) New project, the one fill; (viii) nothing chosen in a loud fill.
      const { filled, loudSelected } = await fillsAndSelection(page, SCREEN);
      expect(filled.map((w) => w.trim()), "the one fill").toEqual(["New project"]);
      expect(loudSelected).toEqual([]);
      // (v) the working dot is still.
      expect(await loops(page, SCREEN)).toBe(0);
      await foldsKeepChevrons(page, SCREEN);
      expect(await axeOn(page, SCREEN), "axe on Projects").toEqual([]);
    });
  }

  for (const [name, day, size] of [["ai-juggler", "busy", WIDE], ["ai-juggler", "busy", NARROW], ["billing-api", "typical", WIDE]] as const) {
    test(`(xviii) a project's page: ${name} (${day}) says its needs once, its checkout's facts as notes — ${size.width}, ${theme}`, async ({ page }) => {
      await openProjectPage(page, theme, size, name, day, undefined, true);
      const id = (day === "busy" ? PROJECTS_BUSY : PROJECTS_TYPICAL).projects.find((p) => p.name === name)!.id;
      const level = projectLevel(day, id);
      const BODY = "[data-testid='project-overview']";
      // (vi) the head's needs at the one rule's level, said once.
      await expect(page.getByTestId("project-needs")).toHaveAttribute("data-level", String(level));
      expect(await loudMarks(page, HEAD), "the head says its needs once").toBe(level >= 2 ? 1 : 0);
      await budgetHolds(page, "head", HEAD);
      await budgetHolds(page, "overview", BODY, true);
      // Working: a still teal dot beside neutral words, never a pill.
      expect(await page.locator(`${HEAD} [data-testid='project-chips'] *`).evaluateAll((all) => all.filter((el) => /-soft/.test(el.className.toString())).length), "a tinted chip in the head").toBe(0);
      // The checkout's facts are notes: nothing amber or red, no level mark.
      await expect(page.getByTestId("project-checkout")).toBeVisible();
      expect(await loudWords(page, "[data-testid='project-checkout']"), "loud words in the checkout").toEqual([]);
      expect(await page.locator("[data-testid='project-checkout'] .level-mark").count()).toBe(0);
      expect(await page.locator("[data-testid='project-checkout'] [data-tone='note']").count(), "the checkout's notes").toBe(day === "busy" ? 2 : 1);
      // The facts line: the notes in quiet words.
      for (const sel of ["project-uncommitted", "project-rules"]) {
        const fact = page.locator(`${HEAD} [data-testid='${sel}']`);
        if ((await fact.count()) > 0) expect(await loudWords(page, `${HEAD} [data-testid='${sel}']`), sel).toEqual([]);
      }
      // An App's room: loud only at L2 and L3, and then in its words; Usual a neutral tag.
      const rooms = await page.getByTestId("project-launch-room").evaluateAll((all) => all.map((el) => ({ level: Number((el as HTMLElement).dataset.level), words: el.textContent ?? "", loud: /text-(warning|danger)/.test(el.className) })));
      for (const room of rooms) expect(room.loud, JSON.stringify(room)).toBe(room.level >= 2);
      expect(await page.getByTestId("project-launch-usual").evaluateAll((all) => all.filter((el) => /accent/.test(el.className)).length), "Usual in the accent").toBe(0);
      // Launch rows and the Agents doors on their tone, no outline.
      const edges = await page.locator("[data-testid='project-accounts'] li > button, [data-testid='project-agents'] li > button").evaluateAll((all) => all.map((b) => getComputedStyle(b).borderTopWidth));
      for (const edge of edges) expect(edge, "an outlined row").toBe("0px");
      const { filled, loudSelected } = await fillsAndSelection(page, "main");
      expect(filled, "filled accent buttons on the page").toEqual([]);
      expect(loudSelected, "a chosen tab or segment with a loud fill").toEqual([]);
      expect(await loops(page, "main"), "an endless animation on the page").toBe(0);
      await foldsKeepChevrons(page, BODY);
      expect(await axeOn(page, HEAD), "axe on the head").toEqual([]);
      expect(await axeOn(page, BODY), "axe on the Overview").toEqual([]);
    });
  }

  test(`(xviii) a project's Sessions and Apps tabs are calm — ${theme}`, async ({ page }) => {
    await openProjectPage(page, theme, WIDE, "ai-juggler", "busy", "sessions", true);
    const SESSIONS = "[data-testid='page-panel-sessions']";
    await expect(page.locator(`${SESSIONS} [data-testid='page-session-row']`).first()).toBeVisible();
    await budgetHolds(page, "sessions", SESSIONS);
    expect(await loops(page, SESSIONS)).toBe(0);
    await foldsKeepChevrons(page, SESSIONS);
    expect(await axeOn(page, SESSIONS), "axe on Sessions").toEqual([]);
    await page.getByTestId("page-tab-apps").click();
    await expect(page.getByTestId("project-apps-tab")).toBeVisible();
    expect(await page.getByTestId("project-apps-tab").evaluate((list) => getComputedStyle(list).borderTopWidth), "an edge round the Apps list").toBe("0px");
    await budgetHolds(page, "apps", "[data-testid='project-apps-tab']");
    expect(await axeOn(page, "[data-testid='project-apps-tab']"), "axe on Apps").toEqual([]);
  });
}

// AJ-E3615 (xx): the menu-bar menu, from the builder's own scenes.
for (const theme of ["dark", "light"] as const) {
  const scenes = JSON.parse(readFileSync(resolve(process.cwd(), "tests/visual/fixtures/tray-scenes.json"), "utf8")) as Record<string, TrayMenu>;
  for (const [name, menu] of Object.entries(scenes)) {
    test(`(xx) the menu-bar menu is calm: ${name} — ${theme}`, async ({ page }) => {
      await page.setContent(trayPage(menu, theme));
      const needs = menu.lines.filter((line) => line.type === "need");
      const counted = Number(/Needs you · (\d+)/.exec(menu.lines[0]?.text ?? "")?.[1] ?? 0);
      // One marked line per L2/L3 item listed (at most five), none else.
      await expect(page.getByTestId("tray-need")).toHaveCount(Math.min(counted, 5));
      expect(needs.every((line) => (line.level ?? 0) >= 2), "a need line below L2").toBe(true);
      expect(await page.locator("li:not([data-testid='tray-need']) .mark").count(), "a mark on a calm line").toBe(0);
      // What broke first.
      const levels = needs.map((line) => line.level ?? 0);
      expect(levels, "what broke first").toEqual([...levels].sort((a, b) => b - a));
      // The icon's mark: red only with an L3, never with nothing counted.
      const alert = page.getByTestId("tray-alert");
      if (levels.includes(3)) await expect(alert).toHaveAttribute("data-alert", "broken");
      else if (counted === 0) await expect(alert).toHaveCount(0);
      else if (menu.alert === "needs") await expect(alert).toHaveAttribute("data-alert", "needs");
      else await expect(alert).toHaveCount(0);
      expect(await axeOn(page, "main"), "axe on the menu").toEqual([]);
    });
  }
}

// (xxi) AJ-E3613 — first run, calm (D-117 read with D-126 as (xvii) and
// (xix) do): the Welcome, every setup step, a copy that couldn't come in,
// Add an app, its found step and Add a fresh app (`fixtures/first-run-calm.ts`),
// both themes, the five a newcomer meets first at 1024 too. Each scene's
// area holds (i)–(iii) and says amber or red only where its level does (a
// failed copy's ✕ in its outcome, nothing else); an App still to sign in
// is L2 once, by its mark beside ink words; exactly the step's one filled
// primary (Add an app's too since its chooser became radio cards with one
// "Continue with <tool>", AJ-E3619 rank 3, acd4b9336; a tick is a
// control's own fill, counted apart); nothing chosen in a loud fill; every note L1 (ink-2 words, a
// muted glyph); nothing loops; every fold keeps its chevron; axe clean.
/** The words a scene may say in amber or red, each its level's one mark. */
const FIRST_RUN_LOUD: Record<string, string[]> = { "wizard-apps-copies-failed": ['span "✕"'] };
/** The filled accent buttons a scene shows, when not exactly one. */
const FIRST_RUN_FILLS: Record<string, number> = {};
/** The notes a scene draws: Codex not installed and a place partly checked. */
const FIRST_RUN_NOTES: Record<string, number> = { "wizard-apps": 2, "wizard-apps-copies-failed": 1 };
/** The Apps still to sign in (L2), each marked once. */
const FIRST_RUN_WAITING: Record<string, number> = { "wizard-signin": 3 };

for (const theme of ["dark", "light"] as const) {
  for (const scene of FIRST_RUN_SCENES) {
    for (const size of scene.sizes) {
      test(`(xxi) first run's ${scene.name} is calm — ${size.width}, ${theme}`, async ({ page }) => {
        test.setTimeout(gateTime(60_000));
        await scene.open(page, theme, size);
        // Motion allowed: the reduced-motion rule would hide what loops.
        await page.emulateMedia({ reducedMotion: "no-preference", colorScheme: theme });
        const area = page.locator(scene.area).last();
        await expect(area).toBeVisible();
        await area.evaluate((el) => el.setAttribute("data-budget-area", ""));
        const AREA = "[data-budget-area]";
        // What arrives (the mark's rise, a fade) finished: axe reads colours at rest.
        await page.waitForFunction(() => document.getAnimations().every((a) => a.playState !== "running" || a.effect?.getComputedTiming().iterations === Infinity));
        await budgetHolds(page, scene.name, AREA);
        expect(await loudWords(page, AREA), `amber or red words in ${scene.name}`).toEqual(FIRST_RUN_LOUD[scene.name] ?? []);
        const fills = await page.evaluate((sel) => {
          const probe = document.createElement("span");
          document.body.appendChild(probe);
          const colour = (value: string) => {
            probe.style.color = value;
            return getComputedStyle(probe).color;
          };
          const accent = [colour("var(--color-accent-fill)"), colour("var(--color-accent)")];
          probe.remove();
          return [...(document.querySelector(sel)?.querySelectorAll<HTMLElement>("button") ?? [])]
            .filter((b) => b.getBoundingClientRect().width > 0 && b.getAttribute("role") !== "switch" && b.getAttribute("role") !== "checkbox" && accent.includes(getComputedStyle(b).backgroundColor))
            .map((b) => (b.textContent ?? "").trim().slice(0, 40));
        }, AREA);
        expect(fills, `the filled primary in ${scene.name}`).toHaveLength(FIRST_RUN_FILLS[scene.name] ?? 1);
        const { loudSelected } = await fillsAndSelection(page, AREA);
        expect(loudSelected, `something chosen in a loud fill in ${scene.name}`).toEqual([]);
        // A note in sight: L1, ink-2 words, its glyph muted (a closed fold's are not drawn).
        const notes = await page.locator(`${AREA} [data-tone='note']`).evaluateAll((all) =>
          all.filter((note) => note.getBoundingClientRect().width > 0).map((note) => ({ level: (note as HTMLElement).dataset.level, words: getComputedStyle(note).color, glyph: getComputedStyle(note.querySelector("svg")!).color })),
        );
        const quiet = await page.evaluate(() => {
          const probe = document.createElement("span");
          document.body.appendChild(probe);
          probe.style.color = "var(--color-ink-2)";
          const ink2 = getComputedStyle(probe).color;
          probe.style.color = "var(--color-muted)";
          const muted = getComputedStyle(probe).color;
          probe.remove();
          return { ink2, muted };
        });
        for (const note of notes) expect(note, `a note in ${scene.name}`).toEqual({ level: "1", words: quiet.ink2, glyph: quiet.muted });
        expect(notes, `the notes in ${scene.name}`).toHaveLength(FIRST_RUN_NOTES[scene.name] ?? 0);
        // A sign-in that waits: L2 once per App, its mark beside ink words.
        await expect(page.locator(`${AREA} [data-testid='first-run-signin-waiting'] .level-mark[data-level='2']`)).toHaveCount(FIRST_RUN_WAITING[scene.name] ?? 0);
        expect(await loops(page, AREA), `something loops in ${scene.name}`).toBe(0);
        // D-117 point 3: every fold keeps its chevron (a sign-in row's ⋯ is its menu of ways, not a fold).
        const folds = page.locator(`${AREA} button[aria-expanded]:not([aria-haspopup]):not([aria-label^='More for'])`);
        for (let i = 0; i < (await folds.count()); i++) {
          const fold = folds.nth(i);
          if (!(await fold.isVisible())) continue;
          const chevron = fold.locator("svg").first();
          await expect(chevron, `chevron of ${(await fold.textContent())?.trim().slice(0, 40)}`).toBeVisible();
          expect(await chevron.evaluate((svg) => Number(getComputedStyle(svg).opacity))).toBeGreaterThan(0.3);
          await fold.focus();
          await expect(chevron).toBeVisible();
        }
        expect(await axeOn(page, AREA), `axe on ${scene.name}`).toEqual([]);
      });
    }
  }
}

// (xxii) AJ-E3605 — Pools, calm, on 0.4.6's calm pool redesign: the Pools
// screen, a pool's canvas at fit and at 100 %, an ask and a paused line
// opened on their node, the inspector on a member, a line and the pool's
// settings, the List view, a pool being set up and the wizard's first and
// last steps (`fixtures/pools-calm.ts`), both themes, the screen, the
// canvas and the List view at 1024 too. Per area (the screen; the page's
// header, canvas and inspector; the List view; the wizard): (i)–(iii), so
// a member waiting on you is amber once (its node's word and dot) and an
// ask's block, answers and a waiting message carry no amber; every node's
// level its need's; at most one filled accent button (a switch or tick
// apart); nothing chosen in a loud fill; nothing loops on the canvas or
// its lines; every fold keeps its chevron; axe clean.
const POOL_AREAS: Record<string, string[]> = {
  screen: ["[data-testid='pools-screen']"],
  page: ["[data-testid='pool-header']", "[data-testid='pool-canvas']", "#pool-inspector"],
  list: ["[data-testid='pool-header']", "[data-testid='pool-list']", "#pool-inspector"],
  wizard: ["[data-testid='new-pool']"],
};
const poolAreasOf = (name: string): string[] => (name === "pools-screen" ? POOL_AREAS.screen! : name === "pool-list" ? POOL_AREAS.list! : name.startsWith("new-pool") ? POOL_AREAS.wizard! : POOL_AREAS.page!);

for (const theme of ["dark", "light"] as const) {
  for (const scene of POOL_SCENES) {
    for (const size of scene.sizes) {
      test(`(xxii) Pools: ${scene.name} is calm — ${size.width}, ${theme}`, async ({ page }) => {
        test.setTimeout(gateTime(60_000));
        await scene.open(page, theme, size);
        // Motion allowed: the reduced-motion rule would hide what loops.
        await page.emulateMedia({ reducedMotion: "no-preference", colorScheme: theme });
        await page.waitForFunction(() => document.getAnimations().every((a) => a.playState !== "running" || a.effect?.getComputedTiming().iterations === Infinity));
        for (const area of poolAreasOf(scene.name)) {
          if ((await page.locator(area).count()) === 0) continue;
          // A destructive action keeps its danger style (Delete pool…): counted apart.
          await budgetHolds(page, `${scene.name} ${area}`, area, false, "[data-danger]");
          expect(await loops(page, area), `something loops in ${scene.name} ${area}`).toBe(0);
          const { loudSelected } = await fillsAndSelection(page, area);
          expect(loudSelected, `something chosen in a loud fill in ${area}`).toEqual([]);
          await foldsKeepChevrons(page, area);
          expect(await axeOn(page, area), `axe on ${scene.name} ${area}`).toEqual([]);
        }
        // Every node's level is its need's: amber or red on its own node only.
        const nodes = await page.locator("[data-testid='canvas-node']").evaluateAll((all) => {
          const probe = document.createElement("span");
          document.body.appendChild(probe);
          const colour = (value: string) => {
            probe.style.color = value;
            return getComputedStyle(probe).color;
          };
          const loud = [colour("var(--color-warning)"), colour("var(--color-danger)"), colour("var(--color-warning-soft)")];
          probe.remove();
          return all.map((node) => ({
            level: Number((node as HTMLElement).dataset.level),
            need: node.querySelector("[data-testid='node-need'], [data-testid='node-state'] span:not([aria-hidden])") !== null && [...node.querySelectorAll<HTMLElement>("*")].some((el) => loud.includes(getComputedStyle(el).color) && (el.textContent ?? "").trim() !== ""),
            fills: [...node.querySelectorAll<HTMLElement>("*")].filter((el) => loud.includes(getComputedStyle(el).backgroundColor) && el.getBoundingClientRect().width > 8).length,
          }));
        });
        for (const node of nodes) {
          expect(node.fills, "an amber or red fill on a node").toBe(0);
          if (node.need) expect(node.level, "a node said loud carries its level").toBeGreaterThanOrEqual(2);
        }
        // The view's buttons: the wizard's own over the screen behind it.
        const fills = await page.evaluate((sel) => {
          const probe = document.createElement("span");
          document.body.appendChild(probe);
          const colour = (value: string) => {
            probe.style.color = value;
            return getComputedStyle(probe).color;
          };
          const accent = [colour("var(--color-accent-fill)"), colour("var(--color-accent)")];
          probe.remove();
          return [...document.querySelectorAll<HTMLElement>(sel)]
            .filter((b) => b.getBoundingClientRect().width > 0 && b.getAttribute("role") !== "switch" && b.getAttribute("role") !== "checkbox" && accent.includes(getComputedStyle(b).backgroundColor))
            .map((b) => (b.textContent ?? "").trim().slice(0, 40));
        }, scene.name.startsWith("new-pool") ? "[data-testid='new-pool'] button" : "main button");
        expect(fills.length, `filled accent buttons in ${scene.name}: ${JSON.stringify(fills)}`).toBeLessThanOrEqual(1);
      });
    }
  }
}

// (xxiii) AJ-E3616 — the Floor list, calm: the preview's company
// (`src/preview/floor.ts`) on two floors.
const FLOOR_NEED: Record<string, string | null> = { crashed: "failed", asks: "asks", stuck: "stuck", limit: "limit", ready: "resume", done: "review", working: null, idle: null, ended: null };
const FLOOR_PLACES = [
  { app_id: "cli:work", floor: 0, order: 0 },
  { app_id: "app:claude-app:work", floor: 0, order: 1 },
  { app_id: "cli:codex-home", floor: 0, order: 2 },
  { app_id: "cli:opencode-lab", floor: 1, order: 3 },
  { app_id: "cli:old", floor: 1, order: 4 },
];
for (const theme of ["dark", "light"] as const) {
  for (const size of [WIDE, NARROW]) {
    test(`(xxiii) the Floor list is calm — ${size.width}, ${theme}`, async ({ page }) => {
      await open(page, "typical", theme);
      await page.setViewportSize(size);
      await page.evaluate((places) => void ((window as unknown as Record<string, unknown>).__AIJ_FLOOR_PLACES__ = places), FLOOR_PLACES);
      await page.getByTestId("floor-menu-button").click();
      await page.getByTestId("floor-menu-list").click();
      await expect(page.getByTestId("floor-list-floor")).toHaveCount(2);
      const LIST = "[data-testid='floor-list']";
      // The count is the count (the rail's Needs you count is apart too): checked below.
      await budgetHolds(page, "the Floor list", LIST, false, "[data-testid='floor-list-waiting']");
      // Every row's level is the one rule's for its state; L2 and L3 carry the mark.
      const rows = await page.getByTestId("floor-list-row").evaluateAll((all) => all.map((row) => ({ state: (row as HTMLElement).dataset.state!, level: Number((row as HTMLElement).dataset.level), marked: row.querySelector(".level-mark") !== null })));
      expect(rows.length).toBeGreaterThan(5);
      for (const row of rows) {
        expect(row.level, row.state).toBe(attentionLevel({ need: FLOOR_NEED[row.state] ?? null }));
        expect(row.marked, `${row.state}: a mark only at L2 and L3`).toBe(row.level >= 2);
      }
      // The count: what waits (L2, L3), red while something broke (the crash).
      const loud = rows.filter((row) => row.level >= 2).length;
      await expect(page.getByTestId("floor-list-waiting")).toHaveText(`Waiting on you ${loud}`);
      expect(await loudWords(page, "[data-testid='floor-list-filters']"), "the count").toEqual([`span "${loud}"`]);
      const { filled, loudSelected } = await fillsAndSelection(page, LIST);
      expect(filled, "filled accent buttons").toEqual([]);
      expect(loudSelected).toEqual([]);
      expect(await loops(page, LIST)).toBe(0);
      expect(await foldsKeepChevrons(page, LIST)).toBe(0);
      expect(await axeOn(page, LIST), "axe on the Floor list").toEqual([]);
    });
  }
}
