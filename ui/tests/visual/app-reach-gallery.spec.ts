/**
 * AJ-E1610 visual: a desktop App's page, "What works from here": the
 * Claude app's own links (New chat, New session in a project), sent only
 * while it runs, and one plain line for each part with no sound way in.
 * Fixtures only (the places preview, its reach as the adapter's data says
 * it), both themes, axe 0 critical/serious. Captures go to the task's
 * evidence folder and are looked at before they are committed by name.
 */
import { type Page } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { expect, scan, test } from "./axe-gallery";
import { knownPlacesPreview, placesConversations } from "../../src/preview/places";

const OUT = resolve(process.cwd(), "../docs/qa/evidence/AJ-E1610");
const T0 = new Date(2026, 10, 1, 15, 0, 0).getTime();

const ACCOUNTS = [
  { id: "claude-work", provider: "claude-code", label: "Work Max", plan: "max-20x", login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false },
  { id: "claude-personal", provider: "claude-code", label: "Personal", plan: null, login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false },
];
const PROJECTS = [
  { id: "proj-ai-juggler", root: "/Users/you/Dev/ai-juggler", name: "ai-juggler", last_activity_ms: T0, active_instance: null, accounts_used: [], instance_count: 1, history_sessions: 0, history_last_used_ms: null, repo: null, missing: false },
];

/** The Claude app's reach, as its adapter's table says it (AJ-E1610 R3,
 * R4: documented links offered, the unverified ones never; each
 * track-only part in one line). */
const CLAUDE_REACH = {
  seen: "installed",
  open_here: ["new_chat", "new_in_folder"],
  routes: [
    { action: "new_chat", status: "documented", usable: true },
    { action: "new_in_folder", status: "documented", usable: true },
    { action: "continue_session", status: "unverified", usable: false },
  ],
  track_only: [
    { part: "reply", why: "The Claude app has no way for another app to answer its sessions, so open the session and answer it there." },
    { part: "sessions", why: "Chat and Cowork conversations live on claude.ai, not on this Mac, so only Code sessions show here." },
  ],
};

test.beforeAll(() => mkdirSync(OUT, { recursive: true }));

async function seed(page: Page, theme: "dark" | "light") {
  const known = knownPlacesPreview(T0);
  known.places = known.places.map((place) => (place.app_id === "claude-app" ? { ...place, reach: CLAUDE_REACH } : place));
  await page.addInitScript(
    ({ fixture, known: k, theme: t, t0 }) => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_FIXTURE__ = fixture;
      w.__AIJ_PLACES__ = k;
      localStorage.setItem("aij.theme", t);
      localStorage.setItem("aij.onboarding.dismissed", "1");
      sessionStorage.setItem("aij.ready.skipped", "1");
      Date.now = () => t0;
    },
    { fixture: { accounts: ACCOUNTS, projects: PROJECTS, sessions: [], conversations: placesConversations(T0) }, known, theme, t0: T0 },
  );
  await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
  await expect(page.getByTestId("rail")).toBeVisible();
}

for (const theme of ["dark", "light"] as const) {
  test(`a desktop App's page: What works from here — ${theme}`, async ({ page }) => {
    await seed(page, theme);
    await page.locator(`[data-testid="place-page"][title="Open Claude app · Work Max's page"]`).click();
    await expect(page.getByTestId("app-page")).toBeVisible();
    const reach = page.getByTestId("app-reach");
    await reach.scrollIntoViewIfNeeded();
    await expect(reach).toContainText("What works from here");
    await expect(reach.getByTestId("app-reach-new-chat")).toBeEnabled();
    await expect(reach).toContainText("no way for another app to answer its sessions");
    await page.mouse.move(0, 0);
    await reach.screenshot({ path: resolve(OUT, `app-reach-${theme}.png`) });
    const bad = (await scan(page)).filter((finding) => finding.impact === "critical" || finding.impact === "serious");
    expect(bad.map((finding) => `${finding.id}: ${finding.targets[0]}`), "axe on the App page").toEqual([]);
  });
}
