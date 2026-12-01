/**
 * 0.3 gallery (redesign §5): Pools, one live canvas.
 *
 * - The Pools screen: every pool as a card with its canvas in small, what
 *   waits on you, tasks moving; a project's pool labelled.
 * - A pool's canvas: the lead on top, members around it, edges with what
 *   passes between them, an ask answered on its node, a message waiting
 *   for Deliver and a chain paused at the hop limit on their edges, the
 *   palette of sessions to add, the live activity in the inspector.
 * - The inspector on a member (its asks, tasks, who it talks to, usage),
 *   on an edge (the conversation), on the pool (what agents may do,
 *   rules, delivery, notifications).
 * - View as list; Tasks and Messages over the canvas; a new, empty pool.
 * - Semantic zoom (0.3 polish): at fit the nodes draw their words at
 *   screen size (compact), a node's waiting badge opens its ask to answer
 *   in place, an edge's waiting badge opens Deliver / Let it continue;
 *   at 100 % the full cards. Under 1100 px a pool opens in the List view
 *   until you choose (the choice is kept for that pool).
 * - Interaction: drag a session from the palette in, drag a node (its
 *   place kept), the keyboard (arrows between nodes, Enter, Delete with
 *   Undo, Option+arrows), an ask answered in place.
 *
 * 1280×800 and 1024×700, both themes; axe 0 critical/serious on each.
 */
import AxeBuilder from "@axe-core/playwright";
import { type Page } from "@playwright/test";
import { expect, gate, GATE_NOW, test } from "./axe-gallery";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { goTo } from "./fixtures";
import { canvasSeed } from "./fixtures/pool-canvas";

const OUT = resolve(process.cwd(), "../docs/qa/evidence/_gallery/97-pool-canvas");
test.beforeAll(() => mkdirSync(OUT, { recursive: true }));

const SIZES = [
  [1280, 800],
  [1024, 700],
] as const;

async function open(page: Page, theme: "dark" | "light", width: number, height: number, extra: Record<string, unknown> = {}) {
  await page.clock.setFixedTime(GATE_NOW);
  await page.addInitScript(
    ({ theme, seed }) => {
      Object.assign(window, seed);
      localStorage.setItem("aij.theme", theme);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      localStorage.setItem("aij.smoother.dismissed", JSON.stringify(["all"]));
      sessionStorage.setItem("aij.ready.skipped", "1");
    },
    { theme, seed: { ...canvasSeed(GATE_NOW), ...extra } },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize({ width, height });
  await page.goto("/");
  await expect(page.getByTestId("rail")).toBeVisible();
}

async function axe(page: Page, what: string) {
  const results = await new AxeBuilder({ page }).analyze();
  const bad = results.violations.filter((v) => v.impact === "critical" || v.impact === "serious");
  expect(bad.map((v) => `${v.id}: ${v.nodes[0]?.target}`), `axe on ${what}`).toEqual([]);
}

async function poolsScreen(page: Page) {
  await goTo(page, "Pools");
  await expect(page.getByTestId("pools-screen")).toBeVisible();
  await expect(page.getByTestId("pool-card-tile").first()).toBeVisible();
}

async function canvas(page: Page) {
  await poolsScreen(page);
  await page.getByTestId("pool-card-tile").filter({ hasText: "Checkout team" }).click();
  // Under 1100 px a pool opens as rows until you choose the canvas.
  if ((page.viewportSize()?.width ?? 1280) < 1100) {
    await expect(page.getByTestId("pool-card").first()).toBeVisible();
    await page.getByTestId("pool-mode-canvas").click();
  }
  await expect(page.getByTestId("pool-canvas")).toBeVisible();
  await expect(page.getByTestId("canvas-node")).toHaveCount(6);
}

/** Back to 100 %: the full cards. */
async function fullCards(page: Page) {
  await page.getByTestId("canvas-zoom").click();
  await expect(page.getByTestId("canvas-zoom")).toHaveText("100%");
  await expect(page.locator("[data-form='compact']")).toHaveCount(0);
}

/** The palette, unfolded (D-126: it starts as its Add a member button). */
async function palette(page: Page) {
  // D-126: a running pool shows its setup again by Edit setup.
  if (await page.getByTestId("pool-edit-setup").isVisible()) await page.getByTestId("pool-edit-setup").click();
  const fold = page.getByTestId("canvas-palette").getByRole("button", { name: /Add a member/ });
  if ((await fold.getAttribute("aria-expanded")) !== "true") await fold.click();
  await expect(page.getByTestId("canvas-palette-item").first()).toBeVisible();
}

const calls = (page: Page, seam: string) => page.evaluate((name) => (window as unknown as Record<string, string[] | undefined>)[name] ?? [], seam);

for (const theme of ["dark", "light"] as const) {
  for (const [width, height] of SIZES) {
    const size = `${width}x${height}`;

    test(`the Pools screen — ${size} ${theme}`, async ({ page }) => {
      await open(page, theme, width, height);
      await poolsScreen(page);
      const team = page.getByTestId("pool-card-tile").filter({ hasText: "Checkout team" });
      // AJ-E3602 (D-117): a parked session is calm, not counted.
      await expect(team.getByTestId("pool-card-words")).toHaveText("6 sessions · 3 need you · 2 tasks moving");
      await expect(page.getByTestId("pool-card-tile").filter({ hasText: "project pool" })).toHaveCount(2);
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(OUT, `pools-screen-${size}-${theme}.png`) });
      await axe(page, `pools screen ${size} ${theme}`);
    });

    test(`a pool's canvas — ${size} ${theme}`, width === 1280 ? gate("97-pool-canvas") : {}, async ({ page }) => {
      await open(page, theme, width, height);
      await canvas(page);
      // At fit, under 100 %: every node compact, its words at screen size.
      await expect(page.locator("[data-form='full']")).toHaveCount(0);
      await expect(page.locator('[data-node="s-plan"]').getByTestId("node-lead")).toBeVisible();
      // The rc3 critique (calm): what waits on you is one mark on its node,
      // its word in place of its state; a line says nothing at rest.
      await expect(page.locator('[data-node="s-copy"]').getByTestId("node-need")).toHaveText("Asks you");
      await expect(page.locator('[data-node="s-review"]').getByTestId("node-need")).toHaveText("Asks you +1");
      await expect(page.getByTestId("node-badge")).toHaveCount(0);
      await expect(page.getByTestId("edge-label")).toHaveCount(0);
      // Logos muted at rest, lit where a node needs you.
      await expect(page.locator('[data-node="s-cart"]').getByTestId("node-logo")).not.toHaveClass(/is-lit/);
      await expect(page.locator('[data-node="s-copy"]').getByTestId("node-logo")).toHaveClass(/is-lit/);
      // D-126 §3, as mocked: its setup done and its sessions in it, the
      // calm running view; no palette (Edit setup brings it back).
      await expect(page.getByTestId("pool-running")).toBeVisible();
      await expect(page.getByTestId("canvas-palette")).toHaveCount(0);
      await expect(page.getByTestId("pool-edit-setup")).toBeVisible();
      await expect(page.getByTestId("inspect-stream")).toContainText("Planner gave «Checkout copy» to Checkout copy pass");
      // Nothing on a node drawn under 12 px. Only what's drawn: a node's
      // words for screen readers (its hidden description, D-126) have no
      // height, and measured they'd read 0/0.
      const smallest = await page.locator("[data-node] *").evaluateAll((all) =>
        Math.min(...all.filter((el) => el.getBoundingClientRect().height > 0 && el.childNodes.length > 0 && [...el.childNodes].some((n) => n.nodeType === 3 && n.textContent!.trim())).map((el) => parseFloat(getComputedStyle(el).fontSize) * (el.getBoundingClientRect().height / ((el as HTMLElement).offsetHeight || el.getBoundingClientRect().height)))),
      );
      // (Measured through the transforms: a hair under 12 is rounding.)
      expect(smallest, "node text 12 px or more on screen").toBeGreaterThanOrEqual(11.5);
      // D-126 (the coordinator's critique at a 53 % fit: "Checkout …"): a
      // compact node's title wraps over two lines before it's cut, in the
      // real layout. No title is cut on one line, and these show two.
      const titles = await page.locator("[data-form='compact'] [data-node-name-text]").evaluateAll((all) =>
        all.map((el) => {
          const line = parseFloat(getComputedStyle(el).lineHeight);
          const height = el.getBoundingClientRect().height;
          return { text: el.textContent ?? "", lines: Math.round(height / line), cutOnOne: height < line * 1.5 && el.scrollWidth > el.clientWidth + 1, cutOnTwo: el.scrollHeight > el.clientHeight + 1 };
        }),
      );
      expect(titles.filter((one) => one.cutOnOne).map((one) => one.text), "no title cut on one line").toEqual([]);
      // The long ones wrap rather than cut: one line where it fits whole
      // (the rc3 fit, about 64 %), never more than two.
      for (const long of ["Fix the cart totals", "Checkout copy pass", "Review the checkout steps", "Spike: payment sandbox", "Tax rules research"]) {
        const lines = titles.find((one) => one.text === long)?.lines ?? 0;
        expect(lines >= 1 && lines <= 2, `${long}: on one or two lines (${lines})`).toBe(true);
      }
      // The rc3 critique ("Spike: payment…", "Review the checkout…" at
      // 53 %): at the default view of a 1280 window, the titles read whole.
      if (width === 1280) expect(titles.filter((one) => one.cutOnTwo).map((one) => one.text), "no title cut on two lines").toEqual([]);
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(OUT, `canvas-${size}-${theme}.png`) });
      await axe(page, `canvas ${size} ${theme}`);
    });

    test(`a node's need opened, its ask answered in place — ${size} ${theme}`, async ({ page }) => {
      await open(page, theme, width, height);
      await canvas(page);
      await page.locator('[data-node="s-copy"]').getByTestId("node-need").click();
      const panel = page.locator('[data-node="s-copy"]').getByTestId("node-popover");
      await expect(panel.getByTestId("node-ask")).toContainText("wants to message Planner");
      await expect(panel.getByTestId("node-ask-once")).toBeFocused();
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(OUT, `canvas-badge-open-${size}-${theme}.png`) });
      await axe(page, `node badge open ${size} ${theme}`);
    });

    // The rc3 critique: a line paused at the hop limit waits on the node
    // it was going to, answered from its one mark (the capture keeps its
    // name, so the gallery's set stays whole).
    test(`a paused line answered on its node — ${size} ${theme}`, async ({ page }) => {
      await open(page, theme, width, height);
      await canvas(page);
      const review = page.locator('[data-node="s-review"]');
      await review.getByTestId("node-need").click();
      const paused = review.getByTestId("node-popover").getByTestId("node-paused");
      await expect(paused).toContainText("Fix the cart totals: Paused after");
      await expect(paused.getByTestId("edge-deliver")).toHaveText("Let it continue");
      await expect(paused.getByTestId("edge-dont-deliver")).toBeVisible();
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(OUT, `canvas-edge-badge-open-${size}-${theme}.png`) });
      await axe(page, `paused line open ${size} ${theme}`);
    });

    test(`the canvas at 100 %: full cards — ${size} ${theme}`, async ({ page }) => {
      await open(page, theme, width, height);
      await canvas(page);
      await fullCards(page);
      // The canvas pans under its floating zoom bar (bottom left), so what
      // sits there is half hidden wherever 100 % lands: at 1024 x 700 the
      // lowest row's App link (axe target-size: 7 of its 24 px under the
      // bar). The frame scrolls that row 48 px clear, as a person would.
      if (height < 800) {
        const box = (await page.getByRole("region", { name: /: diagram$/ }).boundingBox())!;
        await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
        await page.mouse.wheel(0, 48);
      }
      await expect(page.locator('[data-node="s-copy"]').getByTestId("node-ask")).toContainText("wants to message Planner");
      // The paused line on the card it was going to; no line says it at rest.
      await expect(page.locator('[data-node="s-review"]').getByTestId("node-paused")).toBeVisible();
      await expect(page.getByTestId("edge-label")).toHaveCount(0);
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(OUT, `canvas-full-${size}-${theme}.png`) });
      await axe(page, `canvas full ${size} ${theme}`);
    });

    test(`a member in the inspector — ${size} ${theme}`, async ({ page }) => {
      await open(page, theme, width, height);
      await canvas(page);
      await page.locator('[data-node-name="s-copy"]').click();
      const inspector = page.getByTestId("inspect-node");
      await expect(inspector.getByTestId("ask-card")).toHaveCount(1);
      await expect(inspector.getByTestId("inspect-node-edges")).toContainText("To Planner");
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(OUT, `inspect-member-${size}-${theme}.png`) });
      await axe(page, `inspect member ${size} ${theme}`);
    });
  }

  // D-126 §3: the other view, as mocked — a pool being set up, before any
  // session joins: the planned team drawn, the checklist with its ring
  // and the team tools as its open item, "Setting up" in the header, Add
  // a member. Beside the running Checkout team (canvas-1280x800).
  for (const [width, height] of SIZES) {
    const size = `${width}x${height}`;
    test(`the setting-up canvas: the planned team and the checklist — ${size} ${theme}`, async ({ page }) => {
      const seed = canvasSeed(GATE_NOW);
      const rule = (member: string, kind: string, role: string) => ({ member, kind, role, level: null, joined_at: 1, sessions: 0, session_ids: [] });
      await open(page, theme, width, height, {
        __AIJ_POOLS__: { ...seed.__AIJ_POOLS__, pools: [...seed.__AIJ_POOLS__.pools, { id: "pool-web", name: "Web team", rules: [] }] },
        __AIJ_POOL_RULES__: { "pool-web": { members: [rule("app:cli:claude-work", "app", "member"), rule("app:cli:claude-personal", "app", "reviewer"), rule("all", "everyone", "member")], talk: [], lead_next: "cli:claude-work" } },
        __AIJ_AGENT_BRIDGE__: { asked: false, on: false },
      });
      await poolsScreen(page);
      await page.getByTestId("pool-card-tile").filter({ hasText: "Web team" }).click();
      // Under 1100 px a pool opens as rows until you choose the canvas.
      if (width < 1100) await page.getByTestId("pool-mode-canvas").click();
      await expect(page.getByTestId("planned-team").getByTestId("planned-card")).toHaveCount(3);
      // Each by its one short identity, as the mock's cards (the critique:
      // "Claude Code CLI · Wo…").
      await expect(page.locator("[data-planned-name]")).toHaveText(["Work Max", "Personal", "Everyone in every project"]);
      await expect(page.getByTestId("pool-header-setup")).toContainText("Setting up ·");
      await expect(page.getByTestId("pool-checklist-open")).toContainText("Let them message each other");
      await expect(page.getByTestId("canvas-palette").getByRole("button", { name: "Add a member" })).toBeVisible();
      // The open item's primary is whole in the panel's view, never under
      // its foot (the critique at 1280 × 800).
      const primary = page.getByTestId("pool-checklist-open").getByRole("button", { name: "Turn on team tools" });
      await expect(primary).toBeInViewport({ ratio: 1 });
      const [it, panel] = await Promise.all([primary.boundingBox(), page.getByTestId("inspector-body").boundingBox()]);
      expect(it!.y >= panel!.y && it!.y + it!.height <= panel!.y + panel!.height, "Turn on team tools whole in the panel's view").toBe(true);
      // The caption is under the team and over the toolbar, or not shown
      // (the rc3 critique at 1280 × 800: it sat on the row, then under the
      // toolbar); at the mock's 1440 × 900 it shows.
      // Read once the canvas has measured itself again (a resize lands a
      // frame later than the new window size).
      const captionClear = () =>
        expect
          .poll(
            async () => {
              const next = page.getByTestId("planned-team-next");
              if (!(await next.getAttribute("data-fits"))) return (await next.isVisible()) ? "shown though it doesn't fit" : "ok";
              const [box, bar] = await Promise.all([next.boundingBox(), page.locator("[data-canvas-toolbar]").boundingBox()]);
              const lowest = Math.max(...(await page.getByTestId("planned-card").evaluateAll((all) => all.map((one) => one.getBoundingClientRect().bottom))));
              if (box!.y < lowest + 16) return `into the cards (${box!.y} < ${lowest} + 16)`;
              if (box!.y + box!.height > bar!.y) return `under the toolbar (${box!.y + box!.height} > ${bar!.y})`;
              return "ok";
            },
            { message: "the caption under the team and over the toolbar, or hidden" },
          )
          .toBe("ok");
      await captionClear();
      if (width === 1280) {
        await page.setViewportSize({ width: 1440, height: 900 });
        await expect(page.getByTestId("planned-team-next")).toHaveAttribute("data-fits", "true");
        await captionClear();
        await page.setViewportSize({ width, height });
        await captionClear();
      }
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(OUT, `canvas-setup-${size}-${theme}.png`) });
      await axe(page, `setting-up canvas ${size} ${theme}`);
    });

    // H44 (AJ-E3605's finding): at 1024 the List view cut each member's
    // name to a letter or nothing ("Pl…", "F", " · Asks you"), the tool,
    // time and role menu taking the row. Each name shows whole, or at
    // least its first 8 characters' width, with the whole name on hover
    // and in its text; its state stays whole; nothing spills off the row.
    test(`the List view's member names get real room — ${size} ${theme}`, async ({ page }) => {
      await open(page, theme, width, height);
      await poolsScreen(page);
      await page.getByTestId("pool-card-tile").filter({ hasText: "Checkout team" }).click();
      // Under 1100 px a pool opens as rows; wider, as its diagram.
      if (width >= 1100) {
        await expect(page.getByTestId("pool-canvas")).toBeVisible();
        await page.getByTestId("pool-mode-list").click();
      }
      await expect(page.getByTestId("pool-card")).toHaveCount(6);
      const rows = await page.getByTestId("pool-card").evaluateAll((cards) =>
        cards.map((card) => {
          const name = card.querySelector<HTMLElement>("[data-testid='pool-card-name']")!;
          const state = card.querySelector<HTMLElement>("[data-testid='pool-card-state']")!;
          const text = name.textContent ?? "";
          // The width of its first 8 characters in its own font.
          const probe = document.createElement("span");
          probe.style.cssText = "position:absolute;visibility:hidden;white-space:pre";
          probe.textContent = text.slice(0, 8);
          name.parentElement!.appendChild(probe);
          const eight = probe.getBoundingClientRect().width;
          probe.remove();
          const row = card.firstElementChild as HTMLElement;
          return {
            text,
            title: name.getAttribute("title"),
            shown: name.getBoundingClientRect().width,
            whole: name.scrollWidth <= name.clientWidth + 1,
            eight,
            stateWhole: state.scrollWidth <= state.clientWidth + 1 && state.getBoundingClientRect().width > 0,
            spills: row.scrollWidth > row.clientWidth + 1,
          };
        }),
      );
      for (const row of rows) {
        expect(row.text.length, "a member has a name").toBeGreaterThan(0);
        expect(row.whole || row.shown >= row.eight - 1, `${row.text}: ${Math.round(row.shown)} px shown, its first 8 characters need ${Math.round(row.eight)}`).toBe(true);
        expect(row.title, `${row.text}: the whole name on hover`).toBe(row.text);
        expect(row.stateWhole, `${row.text}: its state shows whole`).toBe(true);
        expect(row.spills, `${row.text}: nothing spills off its row`).toBe(false);
      }
      // H45: the tool and the time sit in one column whatever each row's
      // role (the role menu was wider for Member than for Lead).
      for (const column of ["pool-card-tool", "pool-card-role"]) {
        const lefts = await page.getByTestId(column).evaluateAll((all) => all.map((el) => Math.round(el.getBoundingClientRect().left)));
        expect(new Set(lefts).size, `${column} lines up: ${lefts.join(", ")}`).toBe(1);
      }
      // And the column holds the widest role a member can hold, not only
      // the ones this pool shows: its menu, re-measured with each word.
      const fits = await page.getByTestId("pool-card-role").first().evaluate((slot, words) => {
        const button = slot.querySelector("button")!;
        const label = [...button.querySelectorAll<HTMLElement>("span")].find((el) => el.children.length === 0 && el.textContent?.trim())!;
        const was = label.textContent;
        const widths = words.map((word) => {
          label.textContent = word;
          return Math.ceil(button.getBoundingClientRect().width);
        });
        label.textContent = was;
        return { widths, slot: Math.floor(slot.getBoundingClientRect().width) };
      }, ["Lead", "Member", "Reviewer", "Observer"]);
      expect(Math.max(...fits.widths), `the role column (${fits.slot} px) holds every role: ${fits.widths.join(", ")}`).toBeLessThanOrEqual(fits.slot);
      await page.mouse.move(0, 0);
      await page.screenshot({ path: resolve(OUT, `list-names-${size}-${theme}.png`) });
    });
  }

  test(`an edge's conversation — 1280x800 ${theme}`, async ({ page }) => {
    await open(page, theme, 1280, 800);
    await canvas(page);
    await page.getByTestId("pool-mode-list").click();
    await page.getByTestId("pool-list-edges").getByRole("button", { name: /Planner → Fix the cart totals/ }).click();
    await page.getByTestId("pool-mode-canvas").click();
    const edge = page.getByTestId("inspect-edge");
    await expect(edge).toContainText("Planner → Fix the cart totals");
    await expect(edge.getByTestId("message-bubble")).toHaveCount(3);
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(OUT, `inspect-edge-1280x800-${theme}.png`) });
    await axe(page, `inspect edge ${theme}`);
  });

  test(`the pool's settings — 1280x800 ${theme}`, async ({ page }) => {
    await open(page, theme, 1280, 800);
    await canvas(page);
    // D-126: a running pool shows its setup again by Edit setup.
    if (await page.getByTestId("pool-edit-setup").isVisible()) await page.getByTestId("pool-edit-setup").click();
    await page.getByTestId("inspect-open-settings").click();
    await expect(page.getByTestId("inspect-pool")).toBeVisible();
    await expect(page.getByTestId("pool-rule")).toContainText("Take a task");
    await expect(page.getByTestId("pool-hop-limit")).toHaveAttribute("data-value", "5");
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(OUT, `inspect-pool-1280x800-${theme}.png`) });
    await axe(page, `pool settings ${theme}`);
  });

  test(`a narrow window opens a pool in the List view, until you choose — 1024x700 ${theme}`, async ({ page }) => {
    await open(page, theme, 1024, 700);
    await poolsScreen(page);
    await page.getByTestId("pool-card-tile").filter({ hasText: "Checkout team" }).click();
    await expect(page.getByTestId("pool-card")).toHaveCount(6);
    await expect(page.getByTestId("pool-canvas")).toHaveCount(0);
    await expect(page.getByTestId("pool-mode-list")).toHaveAttribute("aria-checked", "true");
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(OUT, `list-default-1024x700-${theme}.png`) });
    await axe(page, `list default ${theme}`);
    // Chosen once, kept for this pool.
    await page.getByTestId("pool-mode-canvas").click();
    await expect(page.getByTestId("pool-canvas")).toBeVisible();
    await page.reload();
    await poolsScreen(page);
    await page.getByTestId("pool-card-tile").filter({ hasText: "Checkout team" }).click();
    await expect(page.getByTestId("pool-canvas")).toBeVisible();
  });

  test(`View as list — 1280x800 ${theme}`, async ({ page }) => {
    await open(page, theme, 1280, 800);
    await canvas(page);
    await page.getByTestId("pool-mode-list").click();
    await expect(page.getByTestId("pool-card")).toHaveCount(6);
    await expect(page.getByTestId("pool-list-edges").locator("li")).toHaveCount(7);
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(OUT, `list-1280x800-${theme}.png`) });
    await axe(page, `list ${theme}`);
  });

  test(`Tasks and Messages over the canvas — 1280x800 ${theme}`, async ({ page }) => {
    await open(page, theme, 1280, 800);
    await canvas(page);
    await page.getByTestId("pool-panel-messages").click();
    await expect(page.getByTestId("pool-panel-messages-open")).toBeVisible();
    await expect(page.getByTestId("pool-panel-messages")).toHaveAttribute("aria-pressed", "true");
    await page.mouse.move(0, 0);
    await page.screenshot({ path: resolve(OUT, `messages-panel-1280x800-${theme}.png`) });
    await axe(page, `messages panel ${theme}`);
    await page.getByTestId("pool-panel-tasks").click();
    await expect(page.getByTestId("pool-panel-tasks-open")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("pool-panel-tasks-open")).toHaveCount(0);
  });

  for (const [width, height] of [[1280, 800], [1024, 720]] as const) {
    test(`the new pool setup, each step — ${width}x${height} ${theme}`, async ({ page }) => {
      // Nine steps, a full axe scan on each: near 30 s in the gate's
      // emulated container (it timed out at 1024 on rc3's render).
      test.slow();
      await open(page, theme, width, height);
      await poolsScreen(page);
      await page.getByTestId("pools-new").click();
      await expect(page.getByTestId("new-pool")).toBeVisible();
      // AJ-E3011: the steps in order, each with a heading and a line on why;
      // D-30's question is its own step while unanswered (round 4).
      for (const step of ["template", "where", "who", "lead", "everyone", "talk", "own", "tools", "review"]) {
        if (step === "tools" && (await page.getByTestId("new-pool-step-tools").count()) === 0) continue;
        await expect(page.getByTestId(`new-pool-step-${step}`)).toBeVisible();
        await page.mouse.move(0, 0);
        await page.screenshot({ path: resolve(OUT, `new-pool-${step}-${width}x${height}-${theme}.png`) });
        await axe(page, `new pool ${step} ${width} ${theme}`);
        // D-126: an App is a logo card (its checkbox in its label); the rc3
        // critique: Your apps first, the sessions open now their own section.
        if (step === "who") await page.getByTestId("new-pool-apps").getByTestId("new-pool-candidate").first().locator("label").first().click();
        if (step !== "review") await page.getByTestId("new-pool-next").click();
      }
      // Review: a short sentence a row (its full rules one click away).
      await expect(page.getByTestId("new-pool-review-rows")).toBeVisible();
      await page.keyboard.press("Escape");
      await expect(page.getByTestId("new-pool")).toHaveCount(0);
    });
  }
}

test("drag: a session from the palette in, a node to a new place", async ({ page }) => {
  await open(page, "dark", 1280, 800);
  await canvas(page);
  await palette(page);
  await expect(page.getByTestId("canvas-palette-item")).toHaveCount(2);
  const item = page.getByTestId("canvas-palette-item").filter({ hasText: "Price API tests" });
  const from = (await item.boundingBox())!;
  const area = (await page.getByTestId("pool-canvas").boundingBox())!;
  await page.mouse.move(from.x + 40, from.y + 12);
  await page.mouse.down();
  await page.mouse.move(area.x + area.width - 200, area.y + area.height - 120, { steps: 8 });
  await expect(page.getByTestId("canvas-drag-ghost")).toBeVisible();
  await page.mouse.up();
  await expect(page.getByTestId("canvas-node")).toHaveCount(7);
  // Adding a session keeps its other pools: a join, not a move (d5737c715, D-62 decision 10).
  expect(await calls(page, "__AIJ_POOL_CALLS__")).toContain("join:pool-checkout:session:s-tests:member:");
  // The first arrangement keeps every node where it is.
  const placed = (await calls(page, "__AIJ_POOL_CANVAS_CALLS__")).join("\n");
  expect(placed).toContain("s-tests@");
  expect(placed).toContain("s-plan@");

  const node = page.locator('[data-node="s-cart"]');
  const box = (await node.boundingBox())!;
  await page.mouse.move(box.x + 60, box.y + 14);
  await page.mouse.down();
  await page.mouse.move(box.x + 160, box.y + 74, { steps: 6 });
  await page.mouse.up();
  expect((await calls(page, "__AIJ_POOL_CANVAS_CALLS__")).at(-1)).toMatch(/^place:pool-checkout:s-cart@/);
});

test("a node dragged stays where it was put after a reload (AJ-E2808 R5)", async ({ page }) => {
  await open(page, "dark", 1280, 800);
  await canvas(page);
  const node = page.locator('[data-node="s-cart"]');
  const box = (await node.boundingBox())!;
  await page.mouse.move(box.x + 60, box.y + 14);
  await page.mouse.down();
  await page.mouse.move(box.x + 160, box.y + 74, { steps: 6 });
  await page.mouse.up();
  const saved = (await calls(page, "__AIJ_POOL_CANVAS_CALLS__")).at(-1) ?? "";
  const at = /s-cart@(-?\d+),(-?\d+)/.exec(saved);
  expect(at).not.toBeNull();
  await page.reload();
  await canvas(page);
  // Its own place on the canvas, exactly as saved.
  await expect(node).toHaveCSS("transform", `matrix(1, 0, 0, 1, ${at![1]}, ${at![2]})`);
});

test("keyboard: arrows between nodes, Enter, Option+arrows, Delete with Undo, an ask in place", async ({ page }) => {
  await open(page, "dark", 1280, 800);
  await canvas(page);
  const planner = page.locator('[data-node-name="s-plan"]');
  await planner.focus();
  await page.keyboard.press("ArrowDown");
  const focused = await page.evaluate(() => document.activeElement?.getAttribute("data-node-name"));
  expect(focused).not.toBe("s-plan");
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("inspect-node")).toBeVisible();
  await expect(page.locator("#pool-inspector-title")).toBeFocused();

  await page.locator('[data-node-name="s-cart"]').focus();
  await page.keyboard.press("Alt+ArrowRight");
  expect((await calls(page, "__AIJ_POOL_CANVAS_CALLS__")).join("\n")).toMatch(/s-cart@/);

  // Held, like Stop (round 4): the toast's Undo keeps it in the pool,
  // and nothing is sent.
  await page.locator('[data-node-name="s-spike"]').focus();
  await page.keyboard.press("Delete");
  await expect(page.getByTestId("canvas-removed-toast")).toBeVisible();
  await page.getByTestId("canvas-removed").click();
  await expect(page.getByTestId("canvas-removed-toast")).toHaveCount(0);
  await expect(page.getByTestId("canvas-node")).toHaveCount(6);
  expect((await calls(page, "__AIJ_POOL_CALLS__")).join("\n")).not.toMatch(/move:s-spike/);

  // At fit the node is compact: its one mark opens the ask, answered there.
  await page.locator('[data-node="s-copy"]').getByTestId("node-need").focus();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await expect(page.locator('[data-node="s-copy"]').getByTestId("node-ask")).toHaveCount(0);
  expect(await calls(page, "__AIJ_MESSAGES_CALLS__")).toContain("answer:ask-copy:once");
});

test("semantic zoom: Tidy up and Fit in both forms, places kept across the switch", async ({ page }) => {
  await open(page, "dark", 1280, 800);
  await canvas(page);
  const before = await page.locator('[data-node="s-cart"]').boundingBox();
  await fullCards(page);
  await page.getByTestId("canvas-fit").click();
  await expect(page.locator("[data-form='compact']").first()).toBeVisible();
  // The same box at fit, whichever form it was in before.
  const after = await page.locator('[data-node="s-cart"]').boundingBox();
  expect(Math.round(after!.width)).toBe(Math.round(before!.width));
  await page.getByTestId("canvas-tidy").click();
  await expect(page.getByTestId("canvas-node")).toHaveCount(6);
  await fullCards(page);
  await page.getByTestId("canvas-tidy").click();
  await expect(page.getByTestId("canvas-node")).toHaveCount(6);
});
