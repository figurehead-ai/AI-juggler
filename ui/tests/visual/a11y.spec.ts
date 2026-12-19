import { expect, test } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
import { allStatuses, honestEmpty, type FixtureSet, goTo, openFilters, openSwitch, expectRail, openRailList, settingsPane, onlyMac, projectBoardByDefault, switchRows, openRailSession } from "./fixtures";
import { HOME_OUT_USE, showHomeOut } from "./fixtures/home-out";
import { canvasSeed } from "./fixtures/pool-canvas";

// AJ-E2104: these galleries read the project board, every status drawn.
projectBoardByDefault(test);

/**
 * AJ-E402 quality gate: axe-core reports 0 critical/serious violations on
 * the rail fixture page (all 9 states rendered) in BOTH themes (D-16).
 * Full a11y programme lands with AJ-E804; this is the row's entry gate.
 */

/**
 * AJ-E806 flake record (2026-10-16): under the FULL parallel suite,
 * axe color-contrast intermittently reports serious violations on the
 * kill sheet (refused) and the recovery dialog (light theme) — the
 * same tests pass in isolation and on the clean tree; the flagged
 * elements belong to dialogs whose transitions settle after the scan
 * under load. Fix: ONE confirmatory re-scan after a settle beat. A
 * real violation reproduces deterministically and still fails the
 * gate; a load-induced false positive does not survive the re-scan.
 */
async function scanSeriousWithConfirm(page: import("@playwright/test").Page) {
  const seriousOf = async () => {
    const results = await new AxeBuilder({ page }).analyze();
    return results.violations.filter((v) =>
      ["serious", "critical"].includes(v.impact ?? ""),
    );
  };
  let serious = await seriousOf();
  if (serious.length > 0) {
    await page.waitForTimeout(400);
    serious = await seriousOf();
  }
  return serious;
}

const T0 = 1_728_800_000_000;

declare global {
  interface Window {
    __AIJ_FIXTURE__?: Partial<FixtureSet>;
  }
}

for (const theme of ["dark", "light"] as const) {
  test(`rail — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t }) => {
        (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture: allStatuses, t0: T0, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await expect(page.locator('[data-instance-id="sess-9"]').first()).toContainText("Ended"); // handed over: AJ-E2104's word

    // AJ-E405: the badge tooltip carries the structured reason (rule +
    // measured inputs) — asserted in the DOM (native titles are not
    // screenshot-able).
    await expect(page.locator('[title*="waiting_prompt"]').first()).toBeVisible();
    await expect(page.locator('[title*="stuck_no_output"]').first()).toBeVisible();
    const results = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
      .analyze();
    let serious = results.violations.filter((v) =>
      ["serious", "critical"].includes(v.impact ?? ""),
    );
    if (serious.length > 0) {
        // AJ-E806: confirmatory re-scan — load-induced contrast false
        // positives do not survive; real violations still fail.
        await page.waitForTimeout(400);
        const confirm = await new AxeBuilder({ page })
          .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
          .analyze();
        serious = confirm.violations.filter((v) =>
          ["serious", "critical"].includes(v.impact ?? ""),
        );
    }
    if (serious.length > 0) {
      // Report honestly: id + impact + selectors, one line each.
      const summary = serious
        .map((v) => `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`)
        .join("\n");
      throw new Error(`axe serious/critical violations on the rail (${theme}):\n${summary}`);
    }
    expect(serious).toHaveLength(0);
  });
}

// AJ-E402 layout gate: no row may overflow its rail width — the provider
// abbrev, model, age and resource text yield (truncate) before the disc,
// state chip text or glyphs ever clip. Deliberately UNPINNED clock so
// pathological durations ("wait 730d") are exercised too.
test("rail — no row overflows its width", async ({ page }) => {
  await page.addInitScript((fixture) => {
    (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
    localStorage.setItem("aij.theme", "dark");
    localStorage.setItem("aij.onboarding.dismissed", "1");
    sessionStorage.setItem("aij.ready.skipped", "1");
  }, allStatuses);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
  await expectRail(page); // D-25: the list, or its icon column when narrow
  await expect(page.locator('[data-instance-id="sess-9"]').first()).toContainText("Ended"); // handed over: AJ-E2104's word
  const overflows = await page.evaluate(() => {
    const bad: string[] = [];
    for (const row of document.querySelectorAll("aside button")) {
      if (row.scrollWidth > row.clientWidth + 1) {
        bad.push(`${(row.getAttribute("aria-label") ?? "?").slice(0, 40)}: ${row.scrollWidth}px > ${row.clientWidth}px`);
      }
    }
    return bad;
  });
  expect(overflows).toEqual([]);
});


// AJ-E507 quality gate: axe-core 0 critical/serious on the kill
// sheet — the ready (interactive) state and the failed-verification
// explanation. The suite rides the Processes page's made-up Mac, as the
// 20-kill gallery does; the sheet opens the real way (the row's Stop…).
const KILL_VERIFY_OK = {
  pid: 8123,
  session: "s-1",
  verified: true,
  refusal: null,
  exe_path: "/usr/local/bin/node",
  cmdline: "node /srv/web/node_modules/.bin/vite dev",
  cwd: "/srv/web",
  ports: [5173],
  pgid: 8100,
  escaped_group: false,
  members: [
    {
      pid: 8123,
      pgid: 8100,
      exe: "node",
      cmdline: "node vite dev",
      role_guess: "dev server",
      unsaved_state_warning: null,
      from_ledger: true,
    },
  ],
  tree_pids: [8100, 8123],
  platform: "TERM → grace → KILL",
  grace_secs: 5,
  provider: "claude-code",
  account_id: "Work Max",
  project_id: "web",
};

const KILL_VERIFY_FAILED = {
  ...KILL_VERIFY_OK,
  verified: false,
  refusal: "This PID now belongs to a different program — Juggler will not touch it.",
  members: [],
};

for (const theme of ["dark", "light"] as const) {
  for (const state of ["ready", "refused"] as const) {
    test(`kill-sheet — ${state} — axe 0 critical/serious — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, t0, theme: t, verify }) => {
          const w = window as unknown as {
            __AIJ_FIXTURE__?: unknown;
            __AIJ_KILL_VERIFY__?: unknown;
          };
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_KILL_VERIFY__ = () => verify;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        {
          fixture: allStatuses,
          t0: T0,
          theme,
          verify: state === "ready" ? KILL_VERIFY_OK : KILL_VERIFY_FAILED,
        },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: 1440, height: 900 });
      await page.goto("/");
      await goTo(page, "Processes");
      await expect(page.getByTestId("processes-page")).toBeVisible();
      await page.getByTestId("process-stop-8123").click();
      await expect(
        page.getByTestId(state === "ready" ? "kill-ready-8123" : "kill-refused-8123"),
      ).toBeVisible();
      const results = await new AxeBuilder({ page })
        .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
        .analyze();
      let serious = results.violations.filter((v) =>
        ["serious", "critical"].includes(v.impact ?? ""),
      );
      if (serious.length > 0) {
        // AJ-E806: confirmatory re-scan — load-induced contrast false
        // positives do not survive; real violations still fail.
        await page.waitForTimeout(400);
        const confirm = await new AxeBuilder({ page })
          .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
          .analyze();
        serious = confirm.violations.filter((v) =>
          ["serious", "critical"].includes(v.impact ?? ""),
        );
      }
      if (serious.length > 0) {
        const summary = serious
          .map(
            (v) =>
              `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`,
          )
          .join("\n");
        throw new Error(`axe serious/critical violations on the kill sheet (${state}/${theme}):\n${summary}`);
      }
      expect(serious).toHaveLength(0);
    });
  }
}


// AJ-E508: axe-core 0 critical/serious on the tier surfaces — the
// per-Account toggles (the automation consent) and the Tier-2
// notification (the Undo window).
for (const theme of ["dark", "light"] as const) {
  test(`tiers — account toggles — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_CLEANUP_TIERS__ = { tier1_opt_in: true, tier2_opt_in: false };
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture: allStatuses, t0: T0, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("/");
    await goTo(page, "Accounts");
    // AJ-E2109: a profile's page opens from its row; the toggles are in
    // its Settings tab (an App's page has tabs).
    await page.getByTestId("profile-open").first().click();
    await page.getByRole("tablist", { name: "App tabs" }).getByRole("tab", { name: "Settings", exact: true }).click();
    await expect(page.getByTestId("account-cleanup-toggle")).toBeVisible();
    const results = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
      .analyze();
    let serious = results.violations.filter((v) =>
      ["serious", "critical"].includes(v.impact ?? ""),
    );
    if (serious.length > 0) {
        // AJ-E806: confirmatory re-scan — load-induced contrast false
        // positives do not survive; real violations still fail.
        await page.waitForTimeout(400);
        const confirm = await new AxeBuilder({ page })
          .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
          .analyze();
        serious = confirm.violations.filter((v) =>
          ["serious", "critical"].includes(v.impact ?? ""),
        );
    }
    if (serious.length > 0) {
      const summary = serious
        .map(
          (v) =>
            `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`,
        )
        .join("\n");
      throw new Error(`axe violations on the tier toggles (${theme}):\n${summary}`);
    }
    expect(serious).toHaveLength(0);
  });

  test(`tiers — tier-2 notification — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_CLEANUP_STATUS__ = {
          paused: true,
          suspended: false,
          suspended_until_ms: null,
          tier2_pending: [
            { pid: 8123, session: "s-1", cmdline_trunc: "node vite dev", deadline_ms: t0 + 30_000 },
          ],
        };
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture: allStatuses, t0: T0, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("/");
    await goTo(page, "Processes");
    await expect(page.getByTestId("cleanup-tier2-notice-8123")).toBeVisible();
    const results = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
      .analyze();
    let serious = results.violations.filter((v) =>
      ["serious", "critical"].includes(v.impact ?? ""),
    );
    if (serious.length > 0) {
        // AJ-E806: confirmatory re-scan — load-induced contrast false
        // positives do not survive; real violations still fail.
        await page.waitForTimeout(400);
        const confirm = await new AxeBuilder({ page })
          .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
          .analyze();
        serious = confirm.violations.filter((v) =>
          ["serious", "critical"].includes(v.impact ?? ""),
        );
    }
    if (serious.length > 0) {
      const summary = serious
        .map(
          (v) =>
            `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`,
        )
        .join("\n");
      throw new Error(`axe violations on the tier-2 notice (${theme}):\n${summary}`);
    }
    expect(serious).toHaveLength(0);
  });

  // #75 review: Re-confirm that fails says why on the banner and keeps
  // focus on Re-confirm.
  test(`cleanup — Re-confirm failed — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_CLEANUP_STATUS__ = { paused: false, suspended: true, suspended_until_ms: t0 + 86_400_000, tier2_pending: [] };
        w.__AIJ_CLEANUP_RESUME_ERROR__ = "the supervisor isn't answering";
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture: allStatuses, t0: T0, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await goTo(page, "Processes");
    const reconfirm = page.getByTestId("cleanup-resume-button");
    await reconfirm.click();
    await expect(page.getByTestId("cleanup-resume-error")).toHaveText("Couldn't resume: the supervisor isn't answering");
    await expect(page.getByTestId("cleanup-suspended-banner")).toBeVisible();
    await expect(reconfirm).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toEqual([]);
  });
}

// AJ-E510: axe-core 0 critical/serious on the one-time restart summary
// dialog (modal semantics + focus land inside it) — the crash moment's
// first surface.
for (const theme of ["dark", "light"] as const) {
  test(`recovery — summary dialog — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t, recovery }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_RECOVERY__ = recovery;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      {
        fixture: allStatuses,
        t0: T0,
        theme,
        recovery: {
          summary:
            "2 sessions picked up again, 1 helper left behind, 1 process could not be checked and was left alone.",
          adopted: 2,
          left_behind: 1,
          unverifiable: 1,
        },
      },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("/");
    await expect(page.getByTestId("recovery-summary")).toBeVisible();
    // Focus is INSIDE the dialog (not lost behind the overlay).
    const focusInDialog = await page.evaluate(() => {
      const dialog = document.querySelector('[data-testid="recovery-summary"]');
      return dialog !== null && dialog.contains(document.activeElement);
    });
    if (!focusInDialog) throw new Error("focus did not land inside the recovery dialog");
    const results = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
      .analyze();
    let serious = results.violations.filter((v) =>
      ["serious", "critical"].includes(v.impact ?? ""),
    );
    if (serious.length > 0) {
      // AJ-E806: confirmatory re-scan (same rationale as the kill sheet).
      await page.waitForTimeout(400);
      const confirm = await new AxeBuilder({ page })
        .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
        .analyze();
      serious = confirm.violations.filter((v) =>
        ["serious", "critical"].includes(v.impact ?? ""),
      );
    }
    if (serious.length > 0) {
      const summary = serious
        .map(
          (v) =>
            `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`,
        )
        .join("\n");
      throw new Error(`axe violations on the recovery dialog (${theme}):\n${summary}`);
    }
    expect(serious).toHaveLength(0);
  });
}

// AJ-E512: axe-core 0 critical/serious on the passive alert surfaces
// (hog alert with its staged-sheet affordance + the idle nudge).
for (const theme of ["dark", "light"] as const) {
  test(`alerts — hog + idle — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t, alerts }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_CLEANUP_ALERTS__ = alerts;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      {
        fixture: allStatuses,
        t0: T0,
        theme,
        alerts: {
          alerts: [
            {
              kind: "hog",
              text: "node (vite) under Claude Code · Work Max holds 3.1 GiB — review it in Processes.",
              pid: 8123,
              session: "s-1",
            },
            {
              kind: "idle",
              text: "python3 has been idle for 2h — review it in Processes.",
              pid: 8155,
              session: "s-1",
            },
          ],
        },
      },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("/");
    await goTo(page, "Processes");
    await expect(page.getByTestId("hog-alert-8123")).toBeVisible();
    const results = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
      .analyze();
    let serious = results.violations.filter((v) =>
      ["serious", "critical"].includes(v.impact ?? ""),
    );
    if (serious.length > 0) {
        // AJ-E806: confirmatory re-scan — load-induced contrast false
        // positives do not survive; real violations still fail.
        await page.waitForTimeout(400);
        const confirm = await new AxeBuilder({ page })
          .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
          .analyze();
        serious = confirm.violations.filter((v) =>
          ["serious", "critical"].includes(v.impact ?? ""),
        );
    }
    if (serious.length > 0) {
      const summary = serious
        .map(
          (v) =>
            `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`,
        )
        .join("\n");
      throw new Error(`axe violations on the alert surfaces (${theme}):\n${summary}`);
    }
    expect(serious).toHaveLength(0);
  });
}


// AJ-E511's machine column and filter retired with the Cleanup Centre
// (AJ-E2404): a paired Mac's leftovers are the Processes page's "Paired
// machines" section, scanned by the AJ-E707 test below.


// AJ-E611: axe-core 0 critical/serious on the ranking + notification
// surfaces — the NewSession ranked list (labelled listbox, expander)
// and the notification region (polite live-region, queue rows with an
// explicit Resume click) in BOTH themes.
for (const theme of ["dark", "light"] as const) {
  test(`ranking — ranked list + notifications — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t, ranked, events, rows }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_RANKING__ = ranked;
        w.__AIJ_NOTICES__ = events;
        w.__AIJ_RESET_QUEUE__ = rows;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      {
        fixture: allStatuses,
        t0: T0,
        theme,
        ranked: [
          {
            account: "claude-work",
            score: 0.87,
            top_factors: ["82% headroom (Measured)", "used most here"],
            factors: [["headroom 82%", 0.37], ["affinity", 0.2], ["fidelity", 0.075], ["cost fit", 0.1], ["calm", 0.1]],
            headroom_unknown: false,
            confidence: "Measured",
            tte_min: 210,
            suggested: true,
          },
          {
            account: "claude-lab",
            filtered_reason: "logged out — sign in from the Ready home",
            top_factors: [],
            factors: [],
            headroom_unknown: true,
            confidence: "Estimate",
            suggested: false,
          },
        ],
        // AJ-E2501: the account almost out of room, as the model keeps it.
        events: {
          app: [
            {
              id: 41,
              kind: "quota",
              needs: true,
              title: "Claude Max 20x is almost out of room",
              detail: "8% of its 5-hour window left",
              project_id: null,
              project: null,
              target: { session_id: null, conversation_id: null, account_id: "claude-work", project_id: null, page: null, task_id: null, pool_id: null },
              facts: { window: "5-hour", resets_at_ms: T0 + 95 * 60_000, sessions: 1, version: null, channel: null, attempt: null, tries: null, account: "Claude Max 20x" },
              action: "hand-over",
              meter: 8,
              created_ms: T0 - 60_000,
              unread: true,
              snoozed_until_ms: null,
              muted: false,
              dismissed: false,
            },
          ],
        },
        rows: [
          { id: "rq-1", session: "sess-1", account: "claude-work", resume_at_ms: T0 + 45 * 60_000, state: "queued" },
          { id: "rq-2", session: "sess-2", account: "claude-lab", resume_at_ms: T0 - 60_000, state: "ready" },
        ],
      },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("/");
    // The notification region renders in the work view (polite
    // live-region semantics assertable before the modal opens). D-118 R2:
    // past 3 pinned needs it waits behind "+n more need you", one click
    // away.
    await page.getByTestId("home-needs-more").click();
    await expect(page.getByTestId("home-need-quota")).toBeVisible();
    // D-87: a due reset reminder is on its session's own page, never in
    // the band over a screen.
    await expect(page.getByTestId("reminder-ready")).toHaveCount(0);
    await page.getByRole("banner").getByRole("button", { name: "New session", exact: true }).click();
    // AJ-E3207 (0.4): New session opens on the usual, said in a sentence.
    await expect(page.getByTestId("new-session-sheet")).toBeVisible();
    const serious = await scanSeriousWithConfirm(page);
    if (serious.length > 0) {
      const summary = serious
        .map(
          (v) =>
            `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`,
        )
        .join("\n");
      throw new Error(`axe violations on the ranking surfaces (${theme}):\n${summary}`);
    }
    expect(serious).toHaveLength(0);
  });
}


// AJ-E205/E206: axe-core 0 critical/serious on the switch flow —
// the door (wizard with focus-trapped dialog, two radio freeze
// choices), the 1-click popover, the undo toast, and the
// source-safe failure banner — in BOTH themes.
const DOOR_WIZARD_FIXTURE = {
  mechanism: "transplant",
  fidelity: "F2",
  fidelity_words: "Same conversation, another account",
  score: 0.78,
  warnings: ["Personal has about 8% left, about 45 min at its recent pace; another account may have more room. Switching never happens on its own — your call."],
  zombies: [],
  diff_snapshotted: true,
  source_live: true,
  experimental_copy: "Beta: the whole session moves, with its subagents and file history. The source stays resumable.",
  door: "wizard" as const,
  wizard_steps: ["Target", "What's carried", "Confirm"],
  wizard_reasons: ["This move hasn't been proven on a real setup yet."],
  usual_account: false,
  carry: {
    carried: ["The whole conversation", "Project rules", "Your uncommitted changes"],
    regenerated: [],
    dropped: ["The task list"],
  },
  carry_items: [
    { label: "The whole conversation", hint: "Every message from the start.", how: "moves" },
    { label: "The task list", hint: "It doesn't go along: the new session starts without it.", how: "stays" },
  ],
};

const DOOR_ONECLICK_FIXTURE = {
  ...DOOR_WIZARD_FIXTURE,
  fidelity: "F4",
  fidelity_words: "Continues exactly",
  warnings: [],
  door: "one-click" as const,
  wizard_steps: [],
  wizard_reasons: [],
  usual_account: true,
  carry: {
    carried: ["The whole conversation", "Project rules", "Your uncommitted changes", "Connected tools (MCP servers)", "Skills and commands", "Model choice"],
    regenerated: [],
    dropped: [],
  },
};

for (const theme of ["dark", "light"] as const) {
  test(`switch flow — wizard door + failure — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t, preflight, fail }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_SWITCH_PREFLIGHT__ = preflight;
        w.__AIJ_SWITCH_EXECUTE_FAIL__ = fail;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      {
        fixture: allStatuses,
        t0: T0,
        theme,
        preflight: DOOR_WIZARD_FIXTURE,
        fail: "The new session on Personal didn't start, so nothing moved. Try again, or resume it on Work where you left it.",
      },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await openRailSession(page, "sess-8");
    await openSwitch(page);
    await switchRows(page)
      .first()
      .click();
    await expect(page.getByTestId("switch-flow")).toBeVisible();
    // Scope to the dialog while a modal is open: the backdrop
    // intentionally dims the app behind it (a transient rendering
    // state, not the design's contrast); the dialog itself is
    // scanned in full.
    const dialogScan = async () => {
      const results = await new AxeBuilder({ page })
        .include("[data-testid='switch-flow']")
        .analyze();
      let serious = results.violations.filter((v) =>
        ["serious", "critical"].includes(v.impact ?? ""),
      );
      if (serious.length > 0) {
        await page.waitForTimeout(400);
        const confirm = await new AxeBuilder({ page })
          .include("[data-testid='switch-flow']")
          .analyze();
        serious = confirm.violations.filter((v) =>
          ["serious", "critical"].includes(v.impact ?? ""),
        );
      }
      return serious;
    };
    const serious = await dialogScan();
    // Keyboard traversal through the wizard (steps announced via
    // aria-live; the confirm click lives on the LAST step).
    await page.getByTestId("switch-continue").click();
    await expect(page.getByTestId("switch-steps")).toContainText("Step 2 of 3");
    const seriousCarried = await dialogScan();
    await page.getByTestId("switch-continue").click();
    await expect(page.getByTestId("switch-step-confirm")).toBeVisible();
    const seriousConfirm = await dialogScan();
    // Then the failure banner surface.
    await page.getByTestId("switch-confirm").click();
    await expect(page.getByTestId("switch-failed")).toBeVisible();
    const serious2 = await dialogScan();
    const all = [...serious, ...seriousCarried, ...seriousConfirm, ...serious2];
    if (all.length > 0) {
      const summary = all
        .map((v) => `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`)
        .join("\n");
      throw new Error(`axe violations on the switch wizard (${theme}):\n${summary}`);
    }
    expect(all).toHaveLength(0);
  });

  test(`switch flow — 1-click popover + undo toast — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t, preflight }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_SWITCH_PREFLIGHT__ = preflight;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      {
        fixture: allStatuses,
        t0: T0,
        theme,
        preflight: DOOR_ONECLICK_FIXTURE,
      },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await openRailSession(page, "sess-8");
    await openSwitch(page);
    await switchRows(page)
      .first()
      .click();
    await expect(page.getByTestId("switch-oneclick")).toBeVisible();
    const scan = async (scope: string) => {
      const results = await new AxeBuilder({ page })
        .include(`[data-testid='${scope}']`)
        .analyze();
      let serious = results.violations.filter((v) =>
        ["serious", "critical"].includes(v.impact ?? ""),
      );
      if (serious.length > 0) {
        await page.waitForTimeout(400);
        const confirm = await new AxeBuilder({ page })
          .include(`[data-testid='${scope}']`)
          .analyze();
        serious = confirm.violations.filter((v) =>
          ["serious", "critical"].includes(v.impact ?? ""),
        );
      }
      return serious;
    };
    const seriousPopover = await scan("switch-flow");
    // Execute → the undo window (toast at the app root).
    await page.getByTestId("switch-confirm").click();
    await expect(page.getByTestId("switch-undo-toast")).toBeVisible();
    const seriousToast = await scan("switch-undo-toast");
    const all = [...seriousPopover, ...seriousToast];
    if (all.length > 0) {
      const summary = all
        .map((v) => `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`)
        .join("\n");
      throw new Error(`axe violations on the 1-click door (${theme}):\n${summary}`);
    }
    expect(all).toHaveLength(0);
  });
}

// AJ-E207: axe-core 0 critical/serious on the switch-back flow —
// the review (delta preview, per-file conflict radio trios with
// file-path labels, freeze-or-fork), the S-F7 dead-original state,
// and the S-F8 forked failure — in BOTH themes; the conflict set is
// resolvable keyboard-only (radios carry their labels).
const BACK_CARDS_A11Y = ["sess-1", "sess-2", "sess-4", "sess-6", "sess-8"].map(
  (session_id) => ({
    session_id,
    original_account: "Work Max",
    away_account: "Personal",
    copy: "Claude Max 20x has reset. Resume the original conversation there? Work from Personal arrives as one 'while you were away' update.",
  }),
);

for (const theme of ["dark", "light"] as const) {
  test(`switch-back — review + conflict radios — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t, cards }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_SWITCH_BACK_SUGGESTIONS__ = cards;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture: allStatuses, t0: T0, theme, cards: BACK_CARDS_A11Y },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await openRailSession(page, "sess-8");
    await expect(page.getByTestId("switch-back-card")).toBeVisible();
    const cardScan = await new AxeBuilder({ page })
      .include("[data-testid='switch-back-card']")
      .analyze();
    await page.getByTestId("switch-back-card").click();
    await expect(page.getByTestId("switch-back-review")).toBeVisible();
    // Every conflict radio resolves by labelled name (keyboard path).
    await page.getByLabel("Take the away version").check();
    const dialogScan = await new AxeBuilder({ page })
      .include("[data-testid='switch-back-flow']")
      .analyze();
    // The failure surface (S-F8 forked).
    await page.getByTestId("switch-back-confirm").click();
    await expect(page.getByTestId("switch-back-done")).toBeVisible();
    const doneScan = await new AxeBuilder({ page })
      .include("[data-testid='switch-back-flow']")
      .analyze();
    const all = [cardScan, dialogScan, doneScan]
      .flatMap((result) => result.violations)
      .filter((violation) => ["serious", "critical"].includes(violation.impact ?? ""));
    if (all.length > 0) {
      const summary = all
        .map((v) => `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`)
        .join("\n");
      throw new Error(`axe violations on the switch-back flow (${theme}):\n${summary}`);
    }
    expect(all).toHaveLength(0);
  });
}

// AJ-E208: axe-core 0 critical/serious on the redaction surfaces —
// the first-run chooser (labelled radios, no default) and the
// per-item un-redact list (masked previews, checkbox per item) —
// in BOTH themes.
for (const theme of ["dark", "light"] as const) {
  test(`redaction — chooser + un-redact list — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_SWITCH_PREFLIGHT__ = {
          // A replay to another tool: the keys question applies.
          mechanism: "replay",
          fidelity: "F1",
          fidelity_words: "Full story, fresh start",
          score: 0.5,
          warnings: [],
          zombies: [],
          diff_snapshotted: true,
          source_live: true,
          experimental_copy: "Experimental copy.",
          door: "wizard",
          wizard_steps: ["Target", "What's carried", "Confirm"],
          wizard_reasons: [],
          usual_account: false,
          carry: { carried: ["The whole conversation"], regenerated: [], dropped: ["The task list"] },
          carry_items: [
            { label: "The whole conversation", hint: "The other tool reads it.", how: "moves" },
            { label: "The task list", hint: "It doesn't go along: the new session starts without it.", how: "stays" },
          ],
          secrets: { asks: true, reader: "Codex (OpenAI)" },
          source_tool: "codex",
          target_tool: "codex",
          redaction: { global: null, override: null, effective: null, source: "unset", line: "" },
          redaction_items: [{ kind: "sk-key", preview: "s•••5678", segment: 0 }],
        };
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture: allStatuses, t0: T0, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await openRailSession(page, "sess-8");
    await openSwitch(page);
    await switchRows(page)
      .first()
      .click();
    // Step 2 asks about the keys (another tool reads the words).
    await page.getByTestId("switch-continue").click();
    await expect(page.getByTestId("switch-keys")).toBeVisible();
    const chooserScan = await new AxeBuilder({ page })
      .include("[data-testid='switch-flow']")
      .analyze();
    // Hide them: the "show one anyway" list, and the keys' explainer open
    // (its own: the page under the dialog has one too since AJ-E3404,
    // d9aef861d, an ended session's "What does this mean?" in the
    // composer's spot, and the dialog another for what's carried).
    await page.getByTestId("switch-keys-hide").check();
    await page.getByTestId("switch-keys").getByRole("button", { name: "What does this mean?" }).click();
    await expect(page.getByTestId("switch-keys").getByTestId("switch-learn-more")).toBeVisible();
    await expect(page.getByTestId("switch-keys-items")).toBeVisible();
    const itemsScan = await new AxeBuilder({ page })
      .include("[data-testid='switch-flow']")
      .analyze();
    const all = [chooserScan, itemsScan]
      .flatMap((result) => result.violations)
      .filter((violation) => ["serious", "critical"].includes(violation.impact ?? ""));
    if (all.length > 0) {
      const summary = all
        .map((v) => `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`)
        .join("\n");
      throw new Error(`axe violations on the redaction surfaces (${theme}):\n${summary}`);
    }
    expect(all).toHaveLength(0);
  });
}

/**
 * AJ-E209 a11y gate: the ranked + badged switch entry and the Switch
 * Graph — axe 0 critical/serious on both surfaces (scoped includes,
 * the E806 confirmatory re-scan pattern), every graph node and failed
 * edge reachable + operable keyboard-only, arrows labelled, and the
 * badge state legible as TEXT (never colour-only, WCAG 2.2 / D-11).
 */
for (const theme of ["dark", "light"] as const) {
  test(`switch targets + graph — axe 0 critical/serious + keyboard — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_SWITCH_GRAPH__ = [
          {
            title: "Login refactor",
            epochs: [
              { id: "ep-a", provider: "claude-code", account_label: "Work Max", kind: "terminal", resumable: true, session_id: "sess-1" },
              { id: "ep-b", provider: "codex", account_label: "Personal", kind: "terminal", resumable: true, session_id: "sess-2" },
            ],
            edges: [
              { from: "ep-a", to: "ep-b", label: "Full story, fresh start", switch_back: false },
              {
                from: "ep-b",
                to: null,
                label: "failed · target launch failed",
                failed_reason: "the session on the other account closed while it started",
                switch_back: false,
              },
            ],
            collapsed: 1,
            hop_note: "3 switches so far ≈41k tokens",
          },
        ];
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture: allStatuses, t0: T0, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await openRailSession(page, "sess-8");

    // The ranked entry: scoped scan (the rows + their explanations).
    await openSwitch(page);
    await expect(page.getByTestId("switch-target-rows")).toBeVisible();
    const rowsScan = await new AxeBuilder({ page })
      .include("[data-testid='continue-dialog']") // 0.3.2: the list's dialog
      .analyze();
    // The dialog is modal: Esc closes it, changing nothing.
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("continue-dialog")).toBeHidden();

    // The graph: scoped scan on the project panel.
    await openRailList(page); // D-25: a project row needs the list
    await page.getByRole("button", { name: /^ai-juggler/ }).first().click();
    // AJ-E1533: the graph sits on the project's Overview tab.
    await page.getByRole("tablist", { name: "Project tabs" }).getByRole("tab", { name: "Overview" }).click();
    await expect(page.getByTestId("switch-graph")).toBeVisible();
    const graphScan = await new AxeBuilder({ page })
      .include("[data-testid='project-switch-graph-card']")
      .analyze();

    const all = [rowsScan, graphScan]
      .flatMap((result) => result.violations)
      .filter((violation) => ["serious", "critical"].includes(violation.impact ?? ""));
    if (all.length > 0) {
      await page.waitForTimeout(400);
      const recheck = await new AxeBuilder({ page })
        .include("[data-testid='project-switch-graph-card']")
        .analyze();
      const still = recheck.violations.filter((v) =>
        ["serious", "critical"].includes(v.impact ?? ""),
      );
      expect.soft(still, `axe violations survive the re-scan (${theme})`).toHaveLength(0);
    }
    expect(all).toHaveLength(0);

    // Keyboard-only: the failed edge is a reachable, labelled button
    // and opens its §9 reason; nodes follow by ↑/↓ roving focus.
    const failedEdge = page.getByTestId("switch-graph-failed-edge");
    await failedEdge.focus();
    await failedEdge.press("Enter");
    await expect(page.getByTestId("switch-graph-failed-detail")).toContainText("closed while it started");
    const nodes = page.getByTestId("switch-graph-node");
    await nodes.first().focus();
    await nodes.first().press("ArrowDown");
    await expect(nodes.nth(1)).toBeFocused();
  });
}

/**
 * AJ-E210 a11y gate: the Beta validation matrix is a REAL table —
 * row headers (scope=row), scoped columns, status in TEXT (never
 * colour-only), and axe reports 0 critical/serious on the card in
 * both themes.
 */
for (const theme of ["dark", "light"] as const) {
  test(`beta matrix — real table, axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture: allStatuses, t0: T0, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await goTo(page, "Accounts");
    await page.getByTestId("accounts-beta-matrix-toggle").click(); // D-25: behind a disclosure
    await expect(page.getByTestId("beta-matrix-table")).toBeVisible();
    // Real table semantics: scoped column + row headers.
    await expect(page.getByTestId("beta-matrix-table").locator("th[scope='col']").first()).toBeVisible();
    const rowHeader = page.getByTestId("beta-matrix-row").first().locator("th[scope='row']");
    await expect(rowHeader).toContainText("→");
    // Status in text, never colour-only.
    await expect(page.getByTestId("beta-matrix-row").first()).toContainText("Beta");
    const scan = await new AxeBuilder({ page })
      .include("[data-testid='beta-matrix']")
      .analyze();
    const serious = scan.violations.filter((v) =>
      ["serious", "critical"].includes(v.impact ?? ""),
    );
    if (serious.length > 0) {
      await page.waitForTimeout(400);
      const recheck = await new AxeBuilder({ page })
        .include("[data-testid='beta-matrix']")
        .analyze();
      const still = recheck.violations.filter((v) =>
        ["serious", "critical"].includes(v.impact ?? ""),
      );
      expect(still).toHaveLength(0);
    }
    expect(serious).toHaveLength(0);
  });
}

/**
 * AJ-E305 a11y gate: flow (b) completes FULLY from the keyboard
 * (⌘⇧N, D-50 → arrow keys over the tiles → Enter → Tab to Start session →
 * Enter), and every step of flow (a) scans axe-clean
 * (0 critical/serious) — D-16, confirmatory re-scan per AJ-E806.
 */
for (const theme of ["dark", "light"] as const) {
  test(`flow (b) — full keyboard completion, axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    // Summon by keyboard alone.
    // The ⌘⇧N handler mounts with the shell — wait for it (AJ-E806:
    // pressing during the first frames after load is a test race).
    await expect(page.getByRole("button", { name: "New project" }).first()).toBeVisible();
    await page.keyboard.press("Meta+Shift+N");
    await expect(page.getByRole("heading", { name: "New project" })).toBeVisible();
    const confirmed = await scanSeriousWithConfirm(page);
    expect(confirmed).toHaveLength(0);
    // AJ-E3619 rank 24: the folders are one radio group (recency order:
    // ai-juggler, sacrificial, storefront), the newest chosen; the arrows
    // move the choice, Return continues with it.
    await page.getByRole("radio", { name: "ai-juggler" }).focus();
    await page.keyboard.press("ArrowDown");
    await expect(page.getByRole("radio", { name: "sacrificial" })).toBeFocused();
    await page.keyboard.press("ArrowUp");
    await expect(page.getByRole("radio", { name: "ai-juggler" })).toBeChecked();
    await page.keyboard.press("Enter");
    // 0.5.1 F68: New session opens on that folder; its start, from the
    // keyboard, launches (preview mode's honest error proves it arrived).
    await expect(page.getByTestId("new-session-sheet")).toBeVisible();
    await page.getByTestId("launch-now").focus();
    await expect(page.getByTestId("launch-now")).toBeFocused();
    await page.keyboard.press("Meta+Enter");
    await expect(page.getByText("Preview mode — no backend connected.")).toBeVisible();
  });
}

/**
 * AJ-E306 a11y gates: the launch sheet traps focus and returns it on
 * close; both new surfaces scan axe-clean (0 critical/serious) —
 * confirmatory re-scan per AJ-E806 (D-16).
 */
for (const theme of ["dark", "light"] as const) {
  test(`launch sheet — focus trap, return focus, axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    // The summoning button is where focus must RETURN.
    const summon = page.getByRole("banner").getByRole("button", { name: "New session", exact: true });
    await summon.click();
    await expect(page.getByTestId("new-session-sheet")).toBeVisible();
    const confirmed = await scanSeriousWithConfirm(page);
    expect(confirmed).toHaveLength(0);
    // The trap: many Tabs keep focus inside the dialog.
    for (let tab = 0; tab < 12; tab += 1) {
      await page.keyboard.press("Tab");
    }
    const focusedInside = await page.evaluate(() => {
      const sheet = document.querySelector("[data-testid='new-session-sheet']");
      return sheet !== null && sheet.contains(document.activeElement);
    });
    expect(focusedInside).toBe(true);
    // Esc cancels cleanly and focus returns to the summoner.
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("new-session-sheet")).toHaveCount(0);
    await expect(summon).toBeFocused();
  });

  test(`Add account's tool choice — axe 0, cards reachable by keyboard — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, installs, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_PROVIDER_INSTALLS__ = installs;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      {
        fixture: honestEmpty,
        theme,
        installs: [
          {
            provider: "claude-code",
            display_name: "Claude Code",
            install_url: "https://claude.com/download",
            status: "installed",
            version: "2.1.296",
            binary: "/usr/local/bin/claude",
            notes: [],
            verified_against: ["2.1.x"],
            kind: "terminal",
            single_instance_note: null,
          },
          {
            provider: "codex",
            display_name: "Codex",
            install_url: "https://developers.openai.com/codex",
            status: "installed",
            version: "0.9.4",
            binary: "/opt/homebrew/bin/codex",
            notes: [],
            verified_against: [],
            kind: "terminal",
            single_instance_note: null,
          },
        ],
      },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await goTo(page, "Accounts");
    // AJ-E1023: with two tools installed, Add account asks which first.
    await page.getByTestId("add-account").click();
    await expect(page.getByTestId("provider-cards")).toBeVisible();
    const confirmed = await scanSeriousWithConfirm(page);
    expect(confirmed).toHaveLength(0);
    // Keyboard operable (AJ-E3619): the cards are one radio group, the
    // arrows choose, and Continue goes on for the chosen tool — real
    // controls, not click-only divs.
    const first = page.getByRole("radiogroup", { name: "Which tool" }).getByRole("radio").first();
    await first.focus();
    await expect(first).toBeFocused();
    await page.keyboard.press("ArrowDown");
    const go = page.getByTestId("provider-continue");
    await expect(go).toHaveText("Continue with Codex");
    await go.focus();
    await page.keyboard.press("Enter");
    await expect(page.getByTestId("first-run")).toHaveAttribute("data-mode", "add");
    await expect(page.getByTestId("first-run-fresh-name")).toHaveValue("Codex");
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/**
 * AJ-E307 a11y gate (first run's folder step since AJ-E1022): the
 * check of a picked folder — the breakdown is
 * real list markup, failure states announce via role="alert", and
 * the step scans axe-clean (0 critical/serious) in both themes.
 */
for (const theme of ["dark", "light"] as const) {
  test(`confirm-source — list semantics, alerts, axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_PROVIDER_INSTALLS__ = [
          {
            provider: "claude-code",
            display_name: "Claude Code",
            install_url: "https://claude.com/download",
            status: "installed",
            version: "2.1.296",
            binary: "/usr/local/bin/claude",
            notes: [],
          },
        ];
        w.__AIJ_SCAN_REPORT__ = {
          installs: [
            {
              harness: "claude-code",
              path: "/Users/you/.claude-work",
              origin: "home-pattern",
              login: "logged_in",
              bytes: 9_000_000,
              last_used_secs: 86_400,
              managed: false,
              notes: [],
              inference: {
                purpose: "Work",
                purpose_confidence: "found",
                login: "signed-in",
                login_confidence: "found",
                activity: "active",
                activity_confidence: "found",
                activity_words: "Active this week",
                keychain_bound: true,
              },
              signals: ["home-pattern"],
            },
          ],
          probes: [],
          seeds: [],
          desktop_apps: [],
          cancelled: false,
        };
        w.__AIJ_PICK_DIRECTORY__ = "/Users/you/.claude-manual";
        w.__AIJ_SOURCE_INSPECT__ = {
          total_bytes: 46_000_000,
          file_count: 128,
          folders: [
            { name: "projects/", bytes: 40_000_000 },
            { name: "settings.json", bytes: 60 },
          ],
          truncated: false,
          ceiling_bytes: 2_147_483_648,
          is_config: true,
          already_managed: false,
          login: "logged_in",
          keychain_bound: true,
          kept_back: [],
        };
        localStorage.setItem("aij.theme", t);
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: honestEmpty, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    // AJ-E1022: first run's folder step (picker → check → copy), in the
    // setup wizard (AJ-E1545): the Welcome's Get started, then Your apps'
    // Add from another folder… in the wizard's foot (0.5.1 F47).
    await page.getByTestId("welcome-get-started").click();
    await expect(page.getByTestId("setup-wizard")).toHaveAttribute("data-step", "apps");
    // AJ-E3619 rank 5: it is in the wizard's "Other ways to add" menu.
    await page.getByRole("button", { name: /Other ways to add/ }).click();
    await page.getByRole("menuitem", { name: "Add from another folder…" }).click();
    const panel = page.getByTestId("first-run-folder-check");
    await expect(panel).toBeVisible();
    // AJ-E3619 rank 16: what it copies is in view (no fold); a real list
    // with items a screen reader counts.
    const breakdown = page.getByTestId("source-breakdown");
    await expect(breakdown).toBeVisible();
    expect(await breakdown.locator("li").count()).toBeGreaterThan(0);
    // Sizes are text (never colour-only).
    await expect(breakdown).toContainText("projects/");
    const confirmed = await scanSeriousWithConfirm(page);
    expect(confirmed).toHaveLength(0);
    // A rejected folder announces itself (role=alert) and stays axe-clean.
    await page.evaluate(() => {
      const w = window as unknown as Record<string, unknown>;
      w.__AIJ_SOURCE_INSPECT__ = { ...(w.__AIJ_SOURCE_INSPECT__ as object), is_config: false };
      w.__AIJ_PICK_DIRECTORY__ = "/Users/you/notes";
    });
    await page.getByTestId("first-run-folder-again").click();
    await expect(page.getByRole("alert").filter({ hasText: "doesn't look like" })).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/**
 * AJ-E309 a11y gate (D-16, both themes): Accounts → Pack secrets and
 * the env overrides scan axe-clean. (The first-run pack question went
 * with the old account wizard — D-14: the first switch asks.)
 */
for (const theme of ["dark", "light"] as const) {
  test(`Accounts → Pack secrets + env overrides — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_RECIPE_ENV__ = { "p-1": { CLAUDE_CODE_MAX_OUTPUT_TOKENS: "8000" } };
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await goTo(page, "Accounts");
    // AJ-E2109: a profile's launch settings open from its menu.
    await page.getByTestId("account-menu").first().click();
    await page.getByRole("menuitem", { name: "Edit launch settings" }).click();
    await page.getByTestId("recipe-env-toggle").first().click();
    // AJ-E3619 (rank 8): the variables are behind their own fold.
    await page.getByTestId("recipe-env-fold-toggle").first().click();
    await expect(page.getByLabel("Variable name 1")).toHaveValue("CLAUDE_CODE_MAX_OUTPUT_TOKENS");
    await page.getByTestId("expert-hatch").first().click();
    await expect(page.getByTestId("expert-panel").first()).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    // D-25: the pack-secrets choice is one link away, in Settings.
    await page.getByTestId("accounts-pack-settings").click();
    // AJ-E3619 rank 21: the choice for every tool is a radio group of cards.
    await expect(page.getByRole("radiogroup", { name: "Keys and passwords, for every tool" })).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E702 a11y (both themes): the Fleet screen with peers, the
 * labelled, keyboard-focusable fingerprint, and the Unpair
 * confirmation (an alertdialog with Cancel focused) scan axe-clean. */
for (const theme of ["dark", "light"] as const) {
  test(`fleet — identity + unpair confirm — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_FLEET_PEERS__ = [
          { machine_id: "m1", label: "Mac mini", fingerprint: "11AA 22BB 33CC 44DD 55EE 66FF 7788 99AA", permission: "view", permission_label: "View only", ask_each_time: false, paired_via: "code", paired_at_ms: 1, last_seen_ms: null },
        ];
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await goTo(page, "Fleet");
    // 0.1.5: the fingerprint folds away while Link is off; open it to check it.
    const fold = page.getByRole("button", { name: "Fingerprint, to check when you pair" });
    if (!(await page.getByLabel("Machine fingerprint").isVisible())) await fold.click();
    const fingerprint = page.getByLabel("Machine fingerprint");
    await expect(fingerprint).toBeVisible();
    await fingerprint.focus();
    await expect(fingerprint).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.getByRole("button", { name: "Unpair Mac mini" }).click();
    const sheet = page.getByRole("alertdialog", { name: "Unpair Mac mini?" });
    await expect(sheet).toBeVisible();
    await expect(sheet.getByRole("button", { name: "Cancel" })).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}


/** AJ-E704 a11y (both themes): the Link switch and every pairing step —
 * code, Verify, Permissions (radio group), a failure (alert) and the
 * joiner's labelled 6-digit code group — scan axe-clean. */
for (const theme of ["dark", "light"] as const) {
  test(`fleet — pairing wizard — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_FLEET_PEERS__ = [];
        w.__AIJ_LINK__ = { enabled: true, port: 47821, error: null };
        w.__AIJ_DISCOVERED__ = [{ instance_id: "a1b2c3d4", label: "Unnamed machine (a1b2c3d4)", version: "1.0" }];
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await goTo(page, "Fleet");
    await expect(page.getByRole("switch", { name: /Link on/ })).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);

    await page.getByTestId("fleet-add").click();
    await expect(page.getByRole("dialog", { name: "Add a machine" })).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.evaluate(() => (window as unknown as { __AIJ_PAIR_SIMULATE__: (e: string) => void }).__AIJ_PAIR_SIMULATE__("joiner"));
    await expect(page.getByTestId("pairing-verify")).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.getByTestId("pairing-fingerprints-match").click();
    // The Permissions step's radio group (the rail has its own, "Group sessions by").
    await expect(page.getByRole("dialog", { name: "Add a machine" }).getByRole("radiogroup")).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.keyboard.press("Escape");

    await page.getByTestId("fleet-join").click();
    await expect(page.getByRole("group", { name: "Pairing code" })).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.getByRole("textbox", { name: "Digit 1 of 6" }).focus();
    await page.keyboard.type("000000");
    await page.getByTestId("pairing-connect").click();
    await expect(page.getByRole("alert").filter({ hasText: "The code didn't match" })).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E1203 a11y (both themes): Settings in every Account & Cloud
 * state — the Appearance radio group, the labelled feature switches,
 * the consent screen and the Unlink alertdialog — scan axe-clean. */
for (const theme of ["dark", "light"] as const) {
  test(`settings — appearance + account & cloud — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    // Wait for the shell (its key listener) before the shortcut.
    await expect(page.getByTestId("user-menu-button")).toBeVisible();
    await page.keyboard.press("ControlOrMeta+Comma");
    await expect(page.getByTestId("settings-screen")).toBeVisible();
    await expect(page.getByRole("radiogroup", { name: "Appearance" })).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await settingsPane(page, "Advanced");
    await page.getByTestId("cloud-connect").click();
    await expect(page.getByTestId("cloud-linking")).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.evaluate(() => {
      (window as unknown as Record<string, unknown>).__AIJ_FIGUREHEAD_APPROVE__ = "approved";
    });
    await expect(page.getByTestId("cloud-consent")).toBeVisible({ timeout: 5000 });
    await expect(page.getByRole("switch", { name: "Cloud backup" })).toHaveAttribute("aria-checked", "true");
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.getByTestId("cloud-turn-on").click();
    await page.getByTestId("cloud-unlink").click();
    const sheet = page.getByRole("alertdialog", { name: "Unlink this Mac from Figurehead?" });
    await expect(sheet.getByRole("button", { name: "Cancel" })).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.keyboard.press("Escape");
    // Offline + a paid-locked feature (warning text, disabled switch, Upgrade).
    await page.evaluate(() => {
      const w = window as unknown as { __AIJ_FIGUREHEAD__: Record<string, unknown> & { features: unknown[] } };
      w.__AIJ_FIGUREHEAD__ = {
        ...w.__AIJ_FIGUREHEAD__,
        offline: true,
        // A shipped feature, locked to a paid plan (an unshipped one is
        // never shown since 0.5.8's privacy fix, #37).
        features: (w.__AIJ_FIGUREHEAD__.features as { key: string }[]).map((f) =>
          f.key === "cloudBackup" ? { ...f, access: "upgrade", tier: "paid", on: false } : f,
        ),
      };
    });
    await goTo(page, "Fleet");
    await goTo(page, "Settings");
    await expect(page.getByTestId("cloud-offline")).toBeVisible();
    await expect(page.getByTestId("cloud-upgrade")).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E705 a11y (both themes): the remote inspector — breadcrumb,
 * polite freshness line, the six tabs and the disabled-with-reason
 * Stop — scans axe-clean. */
for (const theme of ["dark", "light"] as const) {
  test(`fleet — remote inspector — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const now = Date.now();
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_LINK__ = { enabled: true, port: 47821, error: null };
        w.__AIJ_FLEET_PEERS__ = [{
          machine_id: "machine-mini", label: "Mac mini", fingerprint: "11AA 22BB 33CC 44DD 55EE 66FF 7788 99AA",
          permission: "view", permission_label: "View only", ask_each_time: false, paired_via: "code",
          paired_at_ms: now, last_seen_ms: now, connection: "connected", protocol: "v1.0", connection_detail: null,
        }];
        w.__AIJ_FLEET_REMOTE__ = [{
          machine_id: "machine-mini", label: "Mac mini", connection: "connected", freshness: "stale",
          last_heard_ms: now - 40_000, permission: "view",
          resources: { cpu_percent: 12, memory_used_bytes: 1e9, memory_total_bytes: 8e9, measured_at_ms: now },
          instances: [{
            id: "inst-1", provider: "claude-code", account_label: "Work Max", status: "running",
            model: "claude-opus-4", model_source: "transcript", project_name: "web-shop", started_at_ms: now - 60_000,
            last_activity_ms: now, cpu_percent: 3.1, rss_bytes: 3e8, process_count: 2, measured_at_ms: now,
          }],
        }];
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await goTo(page, "Fleet");
    await page.getByTestId("fleet-remote-instance").click();
    await expect(page.getByRole("navigation", { name: "Breadcrumb" })).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.getByRole("tab", { name: "Actions" }).click();
    await expect(page.getByTestId("remote-stop")).toBeDisabled();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.getByRole("navigation", { name: "Breadcrumb" }).getByRole("button", { name: "Mac mini" }).click();
    await expect(page.getByTestId("remote-machine-overview")).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E709 a11y (both themes): the board with a paired machine's rows,
 * the Access sheet (radio group) and the "Ask each time" alertdialog. */
for (const theme of ["dark", "light"] as const) {
  test(`fleet — board machines, access, prompt — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const now = Date.now();
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_LINK__ = { enabled: true, port: 47821, error: null };
        w.__AIJ_FLEET_PEERS__ = [{
          machine_id: "machine-mini", label: "Mac mini", fingerprint: "11AA 22BB 33CC 44DD 55EE 66FF 7788 99AA",
          permission: "control", permission_label: "View + control", ask_each_time: true, paired_via: "code",
          paired_at_ms: now, last_seen_ms: now, connection: "connected", protocol: "v1.0", connection_detail: null,
        }];
        w.__AIJ_FLEET_REMOTE__ = [{
          machine_id: "machine-mini", label: "Mac mini", connection: "connected", freshness: "live",
          last_heard_ms: now, permission: "view", resources: null, alerts: [],
          instances: [{
            id: "inst-1", provider: "claude-code", account_label: "Work Max", status: "running",
            model: "claude-opus-4", model_source: "transcript", project_name: "web-shop", started_at_ms: now,
            last_activity_ms: now, cpu_percent: 1, rss_bytes: 1e8, process_count: 1, measured_at_ms: now,
          }],
        }];
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    // AJ-E2104: other Macs fold after this Mac; unfolded, its rows show.
    await page.getByTestId("rail-other-mac").first().getByRole("button", { name: /^Unfold/ }).click();
    await expect(page.getByTestId("board-remote-row")).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await goTo(page, "Fleet");
    await page.getByTestId("fleet-access").click();
    await expect(page.getByTestId("fleet-access-sheet")).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.keyboard.press("Escape");
    await page.evaluate(() => {
      (window as unknown as Record<string, unknown>).__AIJ_FLEET_PROMPTS__ = [
        { id: 1, peer_label: "Mac mini", action: "stop “Fix the flaky login test” in Claude Code CLI · Work Max", expires_at_ms: Date.now() + 20_000 },
      ];
    });
    await expect(page.getByRole("alertdialog", { name: "Mac mini asks to act on this Mac" })).toBeVisible({ timeout: 8000 });
    await expect(page.getByTestId("fleet-prompt-deny")).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E711 a11y (both themes): the palette listing a paired machine's
 * desktop Instance and the remote Focus outcome scan axe-clean. */
for (const theme of ["dark", "light"] as const) {
  test(`fleet — remote focus palette + outcome — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const now = Date.now();
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_LINK__ = { enabled: true, port: 47821, error: null };
        w.__AIJ_FLEET_PEERS__ = [{
          machine_id: "machine-mini", label: "Mac mini", fingerprint: "11AA 22BB 33CC 44DD 55EE 66FF 7788 99AA",
          permission: "view", permission_label: "View only", ask_each_time: false, paired_via: "code",
          paired_at_ms: now, last_seen_ms: now, connection: "connected", protocol: "v1.0", connection_detail: null,
        }];
        w.__AIJ_FLEET_REMOTE__ = [{
          machine_id: "machine-mini", label: "Mac mini", connection: "connected", freshness: "live",
          last_heard_ms: now, permission: "control", resources: null, alerts: [],
          instances: [{
            id: "inst-desk", provider: "claude-code", account_label: "Desk", status: "running",
            model: null, model_source: "unknown", project_name: "web-shop", started_at_ms: now,
            last_activity_ms: now, cpu_percent: null, rss_bytes: null, process_count: null,
            kind: "desktop", measured_at_ms: now,
          }],
        }];
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expect(page.getByRole("button", { name: "New project" }).first()).toBeVisible();
    await page.keyboard.press("Meta+k");
    await expect(page.getByTestId("goto-remote-machine").first()).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.getByTestId("goto-row-remote-inst-desk").click();
    await page.getByRole("tab", { name: "Actions" }).click();
    // 0.1.5: a row opens the session; focusing it on its Mac is its own button.
    await page.getByTestId("remote-focus").click();
    await expect(page.getByTestId("remote-outcome")).toContainText("Focused window");
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E707 a11y (both themes): paired machines on the Processes page and
 * the Clean confirmation (alertdialog, Cancel focused). */
for (const theme of ["dark", "light"] as const) {
  test(`fleet — remote cleanup — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const now = Date.now();
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_LINK__ = { enabled: true, port: 47821, error: null };
        w.__AIJ_FLEET_REMOTE__ = [{
          machine_id: "machine-mini", label: "Mac mini", connection: "connected", freshness: "live",
          last_heard_ms: now, permission: "control", resources: null, instances: [], alerts: [],
          processes: [
            { instance_id: "inst-1", provider: "claude-code", account_label: "Work Max", pid: 4242, role: "helper", state: "orphaned",
              state_label: "Still running after its session closed", verified: true, name: "node", age_ms: 60000,
              rss_bytes: null, cpu_percent: null, ports: "3000", measured_at_ms: now },
            { instance_id: "inst-1", provider: "claude-code", account_label: "Work Max", pid: 4250, role: "helper", state: "unverifiable",
              state_label: "Unverifiable — will not be touched", verified: false, name: "python3", age_ms: 60000,
              rss_bytes: null, cpu_percent: null, ports: "", measured_at_ms: now },
          ],
        }];
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await goTo(page, "Processes");
    await expect(page.getByTestId("remote-cleanup")).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.getByTestId("remote-cleanup-clean").click();
    await expect(page.getByRole("alertdialog", { name: "Clean node on Mac mini?" })).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E708 a11y (both themes): an away machine — the sync chip with its
 * queued count, the clock-skew note, last-known rows on Fleet and on the
 * board — scans axe-clean; state is in words, never colour alone. */
for (const theme of ["dark", "light"] as const) {
  test(`fleet — sync chip, skew, last known — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const now = Date.now();
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_LINK__ = { enabled: true, port: 47821, error: null };
        w.__AIJ_FLEET_PEERS__ = [{
          machine_id: "machine-mini", label: "Mac mini", fingerprint: "11AA 22BB 33CC 44DD 55EE 66FF 7788 99AA",
          permission: "view", permission_label: "View only", ask_each_time: false, paired_via: "code",
          paired_at_ms: now, last_seen_ms: now - 3_600_000, connection: "offline", protocol: null,
          connection_detail: null, queued_changes: 12,
        }];
        w.__AIJ_FLEET_REMOTE__ = [{
          machine_id: "machine-mini", label: "Mac mini", connection: "offline", freshness: "offline",
          last_heard_ms: now - 3_600_000, permission: "view", resources: null, alerts: [], processes: [],
          clock_skew_ms: 12 * 60_000, synced_at_ms: now - 3_600_000,
          instances: [{
            id: "inst-1", provider: "claude-code", account_label: "Work Max", status: "running",
            model: "claude-opus-4", model_source: "transcript", project_name: "web-shop", started_at_ms: now - 60_000,
            last_activity_ms: now - 3_600_000, cpu_percent: null, rss_bytes: null, process_count: null,
            kind: "terminal", measured_at_ms: now - 3_600_000,
          }],
        }];
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await goTo(page, "Fleet");
    await expect(page.getByTestId("fleet-sync")).toHaveText("⇡ 12 changes queued");
    await expect(page.getByTestId("fleet-clock-skew")).toBeVisible();
    await expect(page.getByTestId("fleet-last-known")).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.reload();
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await onlyMac(page, "machine-mini");
    await expect(page.getByTestId("board-remote-row").first()).toContainText("was working"); // AJ-E2104 Req.3
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E706 / AJ-E708 a11y (both themes): cross-machine destinations, the
 * wizard (radio groups with descriptions, path mapping), and the conflict
 * sheet (radio group, "Review later" focused) — axe-clean, keyboard-only
 * completable. */
for (const theme of ["dark", "light"] as const) {
  test(`fleet — cross-machine switch and conflict sheet — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        const base = {
          machine_id: "machine-mini", machine_label: "Mac mini", recipe_id: "rec-mini", recipe_name: "Main",
          account_label: "Team", provider: "claude-code", mechanism: "transplant", readiness: "needs_mapping",
          blockers: ["ai-juggler isn't at the same path on Mac mini — pick its copy there (you confirm the mapping) or use “Full story, fresh start”."],
          fidelity: "F3", badge: "Same conversation, another account · Beta", validated: false, carried: ["The whole conversation"], regenerated: [],
          dropped: ["The task list"], same_path_project: null,
          projects: [{ project_id: "proj-m1", name: "ai-juggler", same_path: false, same_name: true }],
          replay_available: true, version_here: "2.1.0", version_there: "2.1.0",
        };
        w.__AIJ_FLEET_SWITCH_TARGETS__ = [base];
        w.__AIJ_FLEET_SWITCH_BACK_PLAN__ = {
          original_machine_id: "machine-laptop", original_machine_label: "Laptop", original_account_label: "Work Max",
          away_account_label: "Desktop Max", new_turns: 2, delta_preview: "While you were away on Desktop Max — 2 new turns",
          blockers: [],
        };
        w.__AIJ_FLEET_SWITCH_BACK_OUTCOMES__ = [{
          accepted: false, reason_code: "diverged", message: "moved on", instance_id: null, edge_id: "e",
          divergence: { turns_since: 1, last_activity_ms: Date.now() - 60_000, summary: "1 new turns" },
        }];
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await openRailSession(page, "sess-8");
    await expect(page.getByTestId("remote-switch-target")).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    // The wizard, keyboard-only: open, step, map, confirm.
    await page.getByTestId("remote-switch-target").focus();
    await page.keyboard.press("Enter");
    await expect(page.getByTestId("cross-switch-flow")).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.getByTestId("cross-switch-next").click();
    await page.getByTestId("cross-switch-project-option").focus();
    await page.keyboard.press("Space");
    await page.getByTestId("cross-switch-confirm-mapping").focus();
    await page.keyboard.press("Space");
    await expect(page.getByTestId("cross-switch-next")).toBeEnabled();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.keyboard.press("Escape");
    // The conflict sheet: "Review later" holds focus; a choice is a radio.
    await page.getByTestId("cross-back-card").click();
    await page.getByTestId("cross-back-go").click();
    await expect(page.getByTestId("conflict-later")).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.getByTestId("conflict-keep_mine").locator("input").focus();
    await page.keyboard.press("Space");
    await expect(page.getByTestId("conflict-apply")).toBeEnabled();
  });
}

/** AJ-E1001 a11y (both themes): the rail's identity marker (focusable,
 * named in words) and the wrong-account pause (alertdialog, actions in
 * order, Esc cancels) scan axe-clean. */
for (const theme of ["dark", "light"] as const) {
  test(`identity — rail marker and wrong-account pause — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        const base = fixture as { sessions: Array<Record<string, unknown>> };
        w.__AIJ_FIXTURE__ = {
          ...base,
          sessions: base.sessions.map((s, i) => ({
            ...s,
            identity_state: ["verified", "first_seen", "unverified", "signed_out"][i % 4],
            identity_label: "o…@work.example · Acme",
          })),
        };
        w.__AIJ_IDENTITY_CHECK__ = {
          "p-1": {
            state: "mismatch", provider: "claude-code", account_id: "claude-work", account_label: "Work Max",
            model: "opus", expected: "o…@work.example · Acme", detected: "o…@home.example", reason: null,
            alternatives: [{ recipe_id: "p-2", recipe_name: "Main", account_label: "Personal" }],
          },
        };
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await expect(page.getByTestId("rail-identity").first()).toHaveAttribute("aria-label", /verified|first seen|unverified|Not signed in/);
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    // AJ-E1533: relaunch an ended Work Max session from its page header.
    await page.locator('[data-instance-id="sess-6"]').first().click(); // finished
    await page.getByTestId("header-relaunch").click();
    await expect(page.getByTestId("identity-mismatch")).toBeVisible();
    // AJ-E3619 rank 10: focus starts on the chosen card; Tab leaves the
    // group for Cancel, then the one primary.
    await expect(page.getByTestId("identity-mismatch").locator("input:checked")).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.keyboard.press("Tab");
    await expect(page.getByTestId("identity-cancel")).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByTestId("identity-switch")).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("identity-mismatch")).toHaveCount(0);
  });
}

/** AJ-E1002 a11y (both themes): the git badge in words, the worktree
 * offer (radio group, default focus on the safe choice) and the dirty
 * removal dialog (typed confirmation) scan axe-clean. */
for (const theme of ["dark", "light"] as const) {
  test(`worktree — offer and removal — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        const base = fixture as { sessions: Array<Record<string, unknown>> };
        w.__AIJ_FIXTURE__ = {
          ...base,
          sessions: base.sessions.map((s) => ({ ...s, git_branch: "juggler/a1b2c3", git_dirty_count: 3, git_ahead: 1, git_worktree: true, cwd: "/Users/dev/ai-juggler" })),
        };
        w.__AIJ_GIT_STATUS__ = Object.fromEntries(
          base.sessions.map((s) => [s.id as string, {
            branch: "juggler/a1b2c3", changed: 2, untracked: 1, ahead: 1, behind: 0, worktree: true,
            created_by_juggler: true, path: "/Users/dev/ai-juggler.juggler/a1b2c3",
          }]),
        );
        w.__AIJ_ISOLATION_OFFER__ = {
          project_name: "ai-juggler",
          in_use: [{ id: "s-1", label: "Personal", git_branch: null, cwd: "/Users/dev/ai-juggler", account_label: "Personal", kind: "terminal", provider: "claude-code", started_at_ms: 0 }],
          available: true, unavailable_reason: null,
          proposed_path: "/Users/dev/ai-juggler.juggler/a1b2c3", proposed_branch: "juggler/a1b2c3", base_branch: "main",
        };
        w.__AIJ_WORKTREE_REMOVAL__ = {
          path: "/Users/dev/ai-juggler.juggler/a1b2c3", folder: "a1b2c3", branch: "juggler/a1b2c3",
          changed: 2, untracked: 1, needs_confirmation: true, in_use: false, summary: "Discards 2 changed and 1 untracked files.",
        };
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await expect(page.getByTestId("git-badge").first()).toHaveAttribute("title", /3 uncommitted files/);
    await openRailSession(page, "sess-8");
    await page.getByTestId("worktree-remove").click();
    await expect(page.getByTestId("worktree-remove-confirm")).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.keyboard.press("Escape");
    // AJ-E1533: relaunch an ended session from its page header.
    await page.locator('[data-instance-id="sess-6"]').first().click(); // finished
    await page.getByTestId("header-relaunch").click();
    await expect(page.getByTestId("isolation-worktree").locator("input")).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E1003 a11y (both themes): the parked row (countdown as text) and
 * the reset offer (Resume and a distinct snooze, both keyboard
 * reachable) scan axe-clean. */
for (const theme of ["dark", "light"] as const) {
  test(`parked — row and reset offer — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        const base = fixture as { sessions: Array<Record<string, unknown>> };
        w.__AIJ_FIXTURE__ = {
          ...base,
          sessions: base.sessions.map((s) =>
            s.status === "quota_blocked" ? { ...s, parked: "estimated", parked_resets_at_ms: Date.now() + 3_600_000, open: false } : s,
          ),
        };
        // D-87: the offer is on the parked session's own page.
        const parked = base.sessions.find((s) => s.status === "quota_blocked");
        w.__AIJ_PARKED_OFFERS__ = [
          { session_id: parked?.id ?? "x", account_label: "p…@example.com", text: "p…@example.com has reset. Resume the work you parked.", last: false },
        ];
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expectRail(page); // D-25: the list, or its icon column when narrow
    await expect(page.getByTestId("rail-parked").first()).toContainText("Parked (est.)");
    await page.getByTestId("rail-parked").first().click();
    await page.getByTestId("session-notice-resume").focus();
    await page.keyboard.press("Tab");
    await expect(page.getByTestId("session-notice-parked-snooze")).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E1004 / D-118 a11y (both themes): the away digest (it replaced the
 * morning summary card) — a labelled article under the feed's divider,
 * "Mark all seen" reachable by keyboard — scans axe-clean. */
for (const theme of ["dark", "light"] as const) {
  test(`the away digest — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        // A pinned clock: nothing here depends on today's date.
        const now = new Date(2026, 9, 26, 10, 0, 0).getTime();
        Date.now = () => now;
        w.__AIJ_SUMMARY__ = { since_ms: now - 9 * 3_600_000, generated_ms: now, default_window: false, rows: [], counts: {}, leftovers: 0 };
        const author = { kind: "app", name: null, provider: "claude-code", folder: "claude-work", folder_label: "Work Max", desktop: false };
        const facts = { project: "ai-juggler", project_id: null, cwd: "/Users/you/Dev/ai-juggler", duration_ms: 600_000, detail: null, attempt: null, tries: null, window: null, resets_at_ms: null, meter: null, sessions: null, credits: null, version: null, from_label: null, from_provider: null, to_label: null, to_provider: null, mechanism: null, fidelity: null, pool: null, pool_id: null, thread: null, thread_count: null, quote: null, change: null, need: null, line: null };
        const target = { session_id: null, conversation_id: null, account_id: null, project_id: null, page: null, task_id: null, pool_id: null, thread_id: null };
        const item = (id: string, ago: number, kind: string, subject: string) => ({
          id, at_ms: now - ago, kind, category: kind === "failed" ? "needs" : "finished", level: kind === "failed" ? 3 : 0, mine: false,
          coalesce: id, rollup: null, rollup_window_ms: 0, scope: null, subject, author, facts, target,
        });
        w.__AIJ_FEED__ = [
          item("l:1", 1 * 3_600_000, "finished", "Refactor the router"),
          item("l:2", 2 * 3_600_000, "failed", "Migrate the schema"),
          item("l:3", 3 * 3_600_000, "finished", "Write the docs"),
          item("l:4", 20 * 3_600_000, "finished", "Older session"),
        ];
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expect(page.getByTestId("feed-away")).toBeVisible();
    await page.getByTestId("feed-digest-item").last().focus();
    for (let step = 0; step < 4; step++) {
      if (await page.getByTestId("feed-digest-seen").evaluate((node) => node === document.activeElement)) break;
      await page.keyboard.press("Tab");
    }
    await expect(page.getByTestId("feed-digest-seen")).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E1005 a11y (both themes): the triage view — labelled groups, the
 * action named on each row with its shortcut — scans axe-clean and
 * needs no mouse: j moves, A runs the action. */
for (const theme of ["dark", "light"] as const) {
  test(`triage on Home — axe 0 and keyboard only — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    // AJ-E1021 / D-118: the triage is Home's pinned zone, "Needs you now".
    await expect(page.getByTestId("home-needs-now-section").getByRole("region", { name: /Needs you/ })).toBeVisible();
    const rows = page.getByTestId("home").locator("[data-home-row]");
    await rows.first().focus();
    await page.keyboard.press("j");
    await expect(rows.nth(1)).toBeFocused();
    await page.keyboard.press("k");
    await expect(rows.first()).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E1007 a11y (both themes): History (search, tabs, row actions) and
 * the delete dialog scan axe-clean; the delete button cannot be reached
 * armed without typing the word. */
for (const theme of ["dark", "light"] as const) {
  test(`history and delete dialog — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    // The top bar's History (the rail's foot has one too, AJ-E2104).
    await page.locator("header").getByRole("button", { name: "History", exact: true }).click();
    await expect(page.getByTestId("history-search")).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    // AJ-E1536: Delete is in the row's menu.
    await page.getByTestId("page-session-item").first().click({ button: "right" });
    await page.getByTestId("action-delete").click();
    // AJ-E3619 rank 25: Cancel first; one session needs no typed word.
    await expect(page.getByTestId("delete-cancel")).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E1009 a11y (both themes): the Backup & restore card and the
 * restore plan dialog scan axe-clean; the plan opens with Restore
 * focused and Escape closes it without restoring. */
for (const theme of ["dark", "light"] as const) {
  test(`backup and restore plan — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_BACKUP_FILE__ = "/Users/dev/b.ajbackup";
        w.__AIJ_RESTORE_PLAN__ = {
          path: "", other_machine: true, token: "t", notes: ["Sign in to each Account again afterwards."],
          manifest: {
            format: "ai-juggler-backup", format_version: 1, schema_version: 27, app_version: "0.0.1", created_at_ms: Date.now(),
            origin: { fingerprint: "x", label: "Studio Mac" }, counts: { instances: 3 }, files: [], withheld: [], excluded: [],
          },
        };
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await goTo(page, "Settings");
    await settingsPane(page, "Advanced");
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.getByTestId("backup-restore").click();
    await expect(page.getByTestId("restore-go")).toBeFocused();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("restore-plan")).toHaveCount(0);
  });
}

/** AJ-E1010 a11y (both themes): every About & updates state scans
 * axe-clean — available (long notes: the notes box is a focusable,
 * named region), failed (an alert, Details, Try again), a failed check,
 * the restart held back, ready to restart — and so do both prompts on
 * Home. The controls are reachable by keyboard; nothing is a modal, so
 * nothing traps focus. */
const A11Y_UPDATE_BASE = {
  current_version: "0.1.0", channel: "beta", edition: "main", app_name: "AI Juggler",
  channels: ["stable", "beta"], configured: true, check_on_launch: true, state: "idle",
  available: null, progress: null, error: null, error_kind: null, error_detail: null, restart_wait: null,
  backup_path: null, checked_at_ms: null,
};
const A11Y_LONG_NOTES = {
  version: "0.2.0",
  date_ms: null,
  notes: `Plenty changed.\n\n## New\n${Array.from({ length: 14 }, (_, i) => `- **Change ${i + 1}**: what you can now do.`).join("\n")}`,
};
const A11Y_UPDATE_STATES: Record<string, Record<string, unknown>> = {
  available: { ...A11Y_UPDATE_BASE, state: "available", available: A11Y_LONG_NOTES },
  failed: {
    ...A11Y_UPDATE_BASE, state: "failed", available: A11Y_LONG_NOTES,
    error: "The download didn't pass the signature check, so it wasn't installed. AI Juggler 0.1.0 is untouched.",
    error_kind: "signature", error_detail: "the signature verification failed: Invalid signature",
  },
  "check-failed": {
    ...A11Y_UPDATE_BASE, state: "failed",
    error: "Couldn't reach the update server. Check your internet connection, then try again.",
    error_kind: "network", error_detail: "error sending request",
  },
  "restart-waiting": {
    ...A11Y_UPDATE_BASE, state: "installed", available: A11Y_LONG_NOTES, progress: 100,
    restart_wait: "A switch is in progress. Restart to update is offered once it finishes.",
  },
  "restart-ready": { ...A11Y_UPDATE_BASE, state: "installed", available: A11Y_LONG_NOTES, progress: 100 },
  "going-back": { ...A11Y_UPDATE_BASE, state: "up_to_date" },
};
for (const theme of ["dark", "light"] as const) {
  for (const [name, status] of Object.entries(A11Y_UPDATE_STATES)) {
    test(`updates card — ${name} — axe 0 — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, theme: t, seeded }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_UPDATE_STATUS__ = seeded;
          w.__AIJ_GOING_BACK__ = [{ schema: 27, version: "0.0.7", kept_at_ms: 1_792_000_000_000 }];
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
        },
        { fixture: allStatuses, theme, seeded: status },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: 1280, height: 800 });
      await page.goto("/");
      await goTo(page, "Settings");
      await expect(page.getByTestId("channel-label")).toBeVisible();
      if (name === "going-back") {
        // Keyboard only: open the disclosure, choose, confirm is focused,
        // Cancel returns to the choice.
        const fold = page.getByRole("button", { name: "Go back to an earlier version" });
        await fold.focus();
        await page.keyboard.press("Enter");
        await page.getByTestId("going-back-27").focus();
        await page.keyboard.press("Enter");
        await expect(page.getByText("Go back to 0.0.7?", { exact: true })).toBeFocused();
        expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
        await page.getByTestId("going-back-cancel").focus();
        await page.keyboard.press("Enter");
        await expect(page.getByTestId("going-back-27")).toBeFocused();
      }
      if (name === "available") {
        // AJ-E3619 rank 22: Install, then the notes' fold; open, the notes
        // box scrolls, and is reachable and named for it.
        await page.getByTestId("update-install").focus();
        await page.keyboard.press("Tab");
        await expect(page.getByTestId("update-notes-fold-toggle")).toBeFocused();
        await page.keyboard.press("Enter");
        const notes = page.getByRole("region", { name: "What's new in 0.2.0" });
        await notes.focus();
        await expect(notes).toBeFocused();
        expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
      }
      if (name === "failed") {
        await expect(page.getByRole("alert").filter({ hasText: "untouched" })).toBeVisible();
        await page.getByText("Details", { exact: true }).click();
        await page.getByTestId("update-install").focus();
        await page.keyboard.press("Enter");
      }
      if (name === "restart-ready") {
        await page.getByTestId("update-restart").focus();
        await expect(page.getByTestId("update-restart")).toBeFocused();
      }
      expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    });
  }
  // 0.5.4 (D-161): the update is the mark beside the version, its popover
  // opened from the keyboard; Tab steps into it and out again (no trap).
  for (const [name, status, label] of [
    ["available", A11Y_UPDATE_STATES.available, "AI Juggler 0.2.0 is available: review the update"],
    ["security fix", { ...A11Y_UPDATE_STATES.available, available: { ...A11Y_LONG_NOTES, severity: "security" } }, "AI Juggler 0.2.0 is a security fix: review the update"],
    ["restart", A11Y_UPDATE_STATES["restart-ready"], "AI Juggler 0.2.0 is installed: restart to update"],
  ] as const) {
    test(`update mark ${name} — axe 0 — ${theme}`, async ({ page }) => {
      await page.addInitScript(
        ({ fixture, theme: t, seeded }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          w.__AIJ_UPDATE_STATUS__ = seeded;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
        },
        { fixture: allStatuses, theme, seeded: status },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: 1280, height: 800 });
      await page.goto("/");
      const mark = page.getByRole("button", { name: label, exact: true });
      await expect(mark).toBeVisible();
      // Keyboard focus opens it (a Tab first, so focus is from the keyboard).
      await page.keyboard.press("Tab");
      await mark.focus();
      const region = page.getByRole("dialog", { name: /^Update (available|installed)$/ });
      await expect(region).toBeVisible();
      await expect(mark).toHaveAttribute("aria-expanded", "true");
      await expect(region.getByText("Beta", { exact: true })).toBeVisible();
      const buttons = region.getByRole("button");
      await page.keyboard.press("Tab");
      await expect(buttons.first()).toBeFocused();
      await page.keyboard.press("Tab");
      await page.keyboard.press("Tab");
      // Past the last: back on the mark, closed; the next Tab moves on.
      await expect(mark).toBeFocused();
      await expect(region).toBeHidden();
      await page.keyboard.press("Tab");
      await expect(mark).not.toBeFocused();
      await mark.click();
      await expect(region).toBeVisible();
      expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    });
  }
}

/** AJ-E1204 a11y (both themes): the recovery-code sheet scans
 * axe-clean; the code is focusable selectable text, Copy and Save are
 * reachable by keyboard, and "Start backups" stays disabled until the
 * confirmation is ticked. */
for (const theme of ["dark", "light"] as const) {
  test(`recovery code sheet — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_FIGUREHEAD__ = {
          state: "linked", email: "you@example.com", plan: "Free", device_name: "Studio Mac",
          features: [{ key: "cloudBackup", access: "included", tier: "free", on: true }],
          link: null, refreshed_at_ms: Date.now(), offline: false, notice: null, consent_version: 1, consent_current: 1,
        };
        w.__AIJ_VAULT_STATUS__ = { has_key: false, code_saved: false };
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await goTo(page, "Settings");
    await settingsPane(page, "Advanced");
    await expect(page.getByTestId("recovery-code")).toBeFocused();
    // Copy waits for the code; a Tab before it arrives skips the disabled button.
    await expect(page.getByTestId("recovery-copy")).toBeEnabled();
    await page.keyboard.press("Tab");
    await expect(page.getByTestId("recovery-copy")).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByTestId("recovery-save")).toBeFocused();
    await expect(page.getByTestId("recovery-done")).toBeDisabled();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E1205 a11y (both themes): the Cloud backup panel and its backup
 * list (with the recovery-code field) scan axe-clean. */
for (const theme of ["dark", "light"] as const) {
  test(`cloud backup panel and list — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_FIGUREHEAD__ = {
          state: "linked", email: "you@example.com", plan: "Free", device_name: "Studio Mac",
          features: [{ key: "cloudBackup", access: "included", tier: "free", on: true }],
          link: null, refreshed_at_ms: Date.now(), offline: false, notice: null, consent_version: 1, consent_current: 1,
        };
        w.__AIJ_VAULT_STATUS__ = { has_key: false, code_saved: true };
        w.__AIJ_CLOUD_BACKUPS__ = [
          { id: "bak_1", label: "AI Juggler · Studio Mac", size_bytes: 400000, created_at: "2026-10-18T09:00:00Z", this_mac: false },
        ];
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await goTo(page, "Settings");
    await settingsPane(page, "Advanced");
    await page.getByTestId("cloud-backup-restore").click();
    await expect(page.getByTestId("cloud-backup-code")).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

/** AJ-E1206 a11y (both themes): Your Macs on Figurehead and the
 * fingerprint comparison scan axe-clean; "Pair" stays disabled until the
 * match is confirmed; Escape closes without pairing. */
for (const theme of ["dark", "light"] as const) {
  test(`account macs and compare — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_FIGUREHEAD__ = {
          state: "linked", email: "you@example.com", plan: "Free", device_name: "Studio",
          features: [{ key: "fleetDiscovery", access: "included", tier: "free", on: true }],
          link: null, refreshed_at_ms: Date.now(), offline: false, notice: null, consent_version: 1, consent_current: 1,
        };
        w.__AIJ_ACCOUNT_MACS__ = {
          this_fingerprint: "7Q3K-M9XA-R2PD-W8HN", read_at_ms: Date.now(),
          macs: [{ device_id: "dev_mini", name: "Mac mini", platform: "macos", fingerprint: "C4TJ-V6LE-Y1QZ-B5SF", state: "not_paired", last_seen_at: null }],
        };
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await goTo(page, "Fleet");
    await expect(page.getByTestId("account-mac")).toHaveCount(1);
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.getByTestId("account-mac-compare").click();
    await expect(page.getByTestId("compare-pair")).toBeDisabled();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("account-compare")).toHaveCount(0);
  });
}

// AJ-E1105: Settings › Privacy with everything listed and a report open.
for (const theme of ["dark", "light"] as const) {
  test(`settings — privacy, populated, report open — axe 0 — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, theme: t }) => {
        const w = window as unknown as Record<string, unknown>;
        w.__AIJ_FIXTURE__ = fixture;
        w.__AIJ_USAGE_STATS__ = {
          info: {
            included: true,
            chosen: "share",
            effective: "share",
            can_upload: true,
            reason: null,
            decided_at_ms: 1,
            consent_version: 1,
            current_consent_version: 1,
          },
          week: "2026-W42",
          rows: [
            { category: "environment", metric: "projects.count", dims: "", value: "4-5" },
            { category: "features", metric: "app.launch", dims: "", value: "6" },
            { category: "reliability", metric: "perf.cold_start_ms", dims: "bucket: 750-1500", value: "6" },
          ],
          reports: [
            { week: "2026-W41", status: "pending", reason: null, upload_at_ms: 2, next_try_ms: 3, attempts: 1, bytes: 1204, synced: false },
            { week: "2026-W40", status: "skipped", reason: "Sharing didn't cover the whole week — never sent", upload_at_ms: null, next_try_ms: null, attempts: 0, bytes: 988, synced: true },
          ],
          next_upload_ms: 2,
          last_error: "Couldn't reach Figurehead.",
          docs_url: "https://github.com/figurehead-ai/AI-juggler/blob/main/docs/usage-stats.md",
          sync: { offered: true, on: true, email: "you@example.com", notice: null },
        };
        w.__AIJ_USAGE_STATS_REPORTS__ = { "pending/2026-W41": '{"schema":1,"week":"2026-W41","entries":[]}' };
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { fixture: allStatuses, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expect(page.getByTestId("user-menu-button")).toBeVisible();
    await page.keyboard.press("ControlOrMeta+Comma");
    await settingsPane(page, "Privacy");
    await expect(page.getByTestId("settings-privacy")).toBeVisible();
    await page.getByTestId("privacy-report-view").first().click();
    await expect(page.getByTestId("privacy-report-json")).toBeVisible();
    expect(await scanSeriousWithConfirm(page)).toHaveLength(0);
  });
}

// AJ-E1503 Req.5: the one toast, the quit sheet and the loading
// placeholders — axe 0 critical/serious, the toast announced through the
// polite live region and never taking focus, the quit sheet a modal
// dialog that holds focus.
for (const theme of ["dark", "light"] as const) {
  test(`feedback — toast, quit sheet, placeholders — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    const openWith = async (seams: Record<string, unknown>) => {
      await page.addInitScript(
        ({ fixture, t0, theme: t, seams }) => {
          const w = window as unknown as Record<string, unknown>;
          w.__AIJ_FIXTURE__ = fixture;
          for (const [key, value] of Object.entries(seams)) w[key] = value;
          localStorage.setItem("aij.theme", t);
          localStorage.setItem("aij.onboarding.dismissed", "1");
          sessionStorage.setItem("aij.ready.skipped", "1");
          Date.now = () => t0;
        },
        { fixture: allStatuses, t0: T0, theme, seams },
      );
      await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
      await page.setViewportSize({ width: 1280, height: 800 });
      await page.goto("/");
    };
    await openWith({ __AIJ_TOAST_PAUSED__: true });
    await page.locator('[data-instance-id="sess-2"]').first().click();
    const stop = page.getByTestId("inspector-stop");
    await stop.click();
    await expect(page.getByTestId("stop-undo-toast")).toBeVisible();
    // Never steals focus: the Stop button keeps it.
    await expect(stop).toBeFocused();
    const announcer = page.getByTestId("toast-announcer");
    await expect(announcer).toHaveAttribute("aria-live", "polite");
    await expect(announcer).toContainText("Undo is available for 5 seconds.");
    const toastViolations = await scanSeriousWithConfirm(page);

    await page.evaluate(() =>
      window.dispatchEvent(new CustomEvent("aij:quit-requested", { detail: { live: 2, end_on_quit: 2, keep_running: 0 } })),
    );
    const sheet = page.getByRole("dialog", { name: "Quit AI Juggler?" });
    await expect(sheet).toBeVisible();
    await expect(page.getByTestId("quit-cancel")).toBeFocused(); // D-113: the safe choice is the default
    // Tab stays inside the sheet.
    for (let i = 0; i < 6; i += 1) await page.keyboard.press("Tab");
    expect(await sheet.evaluate((node) => node.contains(document.activeElement))).toBe(true);
    const sheetViolations = await scanSeriousWithConfirm(page);
    await page.keyboard.press("Escape");
    await expect(sheet).toBeHidden();

    await openWith({ __AIJ_LOAD_HANG__: true });
    await expect(page.getByRole("status", { name: "Loading Home" })).toBeVisible();
    const loadingViolations = await scanSeriousWithConfirm(page);

    const all = [...toastViolations, ...sheetViolations, ...loadingViolations];
    const summary = all.map((v) => `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`).join("\n");
    expect(all, summary).toHaveLength(0);
  });
}

// AJ-E1504: the ? sheet — a named modal dialog, focus inside, Tab held,
// Esc closes and focus returns — axe 0 critical/serious; the folded
// inspector's toggle says what it does.
for (const theme of ["dark", "light"] as const) {
  test(`keys — the ? sheet and the folded inspector — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t }) => {
        (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture: allStatuses, t0: T0, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expect(page.getByTestId("home")).toBeVisible();
    await page.keyboard.press("Shift+Slash");
    const sheet = page.getByRole("dialog", { name: "Keyboard shortcuts" });
    await expect(sheet).toBeVisible();
    expect(await sheet.evaluate((node) => node.contains(document.activeElement))).toBe(true);
    for (let i = 0; i < 4; i += 1) await page.keyboard.press("Tab");
    expect(await sheet.evaluate((node) => node.contains(document.activeElement))).toBe(true);
    const sheetViolations = await scanSeriousWithConfirm(page);
    await page.keyboard.press("Escape");
    await expect(sheet).toBeHidden();

    await page.locator('[data-instance-id="sess-2"]').first().click();
    await page.keyboard.press("Meta+Shift+I");
    const unfold = page.getByRole("button", { name: "Unfold the inspector" });
    await expect(unfold).toHaveAttribute("aria-expanded", "false");
    const foldedViolations = await scanSeriousWithConfirm(page);
    const all = [...sheetViolations, ...foldedViolations];
    const summary = all.map((v) => `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`).join("\n");
    expect(all, summary).toHaveLength(0);
  });
}

// AJ-E1505: Settings › Sessions — each field labelled and described, the
// Terminal disclosure reachable — axe 0 critical/serious.
for (const theme of ["dark", "light"] as const) {
  test(`settings sessions — axe 0 critical/serious — ${theme}`, async ({ page }) => {
    await page.addInitScript(
      ({ fixture, t0, theme: t }) => {
        (window as never as { __AIJ_FIXTURE__: unknown }).__AIJ_FIXTURE__ = fixture;
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        sessionStorage.setItem("aij.ready.skipped", "1");
        Date.now = () => t0;
      },
      { fixture: allStatuses, t0: T0, theme },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await goTo(page, "Settings");
    await await settingsPane(page, "Sessions");
    const terminal = page.getByTestId("settings-terminal-toggle");
    await terminal.focus();
    await page.keyboard.press("Enter");
    for (const label of ["Stuck after", "Font size", "Scrollback"]) {
      await expect(page.getByLabel(label)).toHaveAttribute("aria-describedby", /pref-/);
    }
    const all = await scanSeriousWithConfirm(page);
    const summary = all.map((v) => `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).slice(0, 3).join(", ")}`).join("\n");
    expect(all, summary).toHaveLength(0);
  });
}

// 0.4.5 (the maintainer's 0.4.4 finding): an Account's "Out · resets
// 6:00 AM tomorrow" ran past the right edge of Home's narrowest app card.
// Every room mark on that screen (tests/visual/fixtures/home-out.ts)
// stays inside its card, its words whole: wrapped inside the mark, never
// cut or hidden.
test.describe("room marks on Home's Your apps rows", () => {
  test.use(HOME_OUT_USE);
  test("stay inside their cards, their words whole — both themes", async ({ page }) => {
    for (const theme of ["dark", "light"] as const) {
      await showHomeOut(page, theme);
      // 0.5.8: each App row carries its Account's runway; the marks are
      // its Out chips (two Accounts out, each on one App or more).
      const marks = page.getByTestId("home-app-out");
      expect(await marks.count()).toBeGreaterThanOrEqual(2);
      const escaped = await marks.evaluateAll((all) =>
        all.flatMap((mark) => {
          const card = mark.closest("[data-testid='home-apps']");
          if (!card) return [`${mark.textContent}: in no card`];
          const right = mark.getBoundingClientRect().right;
          const edge = card.getBoundingClientRect().right;
          const bad: string[] = [];
          if (right > edge) bad.push(`"${mark.getAttribute("title")}" ends ${(right - edge).toFixed(1)} px past its card`);
          if (mark.scrollWidth > mark.clientWidth + 1) bad.push(`"${mark.getAttribute("title")}" is cut: ${mark.scrollWidth} px of words in ${mark.clientWidth} px`);
          return bad;
        }),
      );
      expect(escaped, theme).toEqual([]);
      expect(await scanSeriousWithConfirm(page), theme).toHaveLength(0);
    }
  });
});

// 0.4.6 (AJ-E3011, AJ-E3012): the pool setup and the canvas's selection.
// Every control in every step has a name a screen reader says; the chosen
// template, the current step and the selected card say so (aria-checked,
// aria-current); the inspector's heading names the selection. Axe 0
// critical/serious on each step, both themes.
test.describe("the pool setup and the canvas's selection", () => {
  async function openPools(page: import("@playwright/test").Page, theme: "dark" | "light", seed: Record<string, unknown> | null) {
    await page.addInitScript(
      ({ t, seed }) => {
        if (seed) Object.assign(window, seed);
        localStorage.setItem("aij.theme", t);
        localStorage.setItem("aij.onboarding.dismissed", "1");
        localStorage.setItem("aij.smoother.dismissed", JSON.stringify(["all"]));
        sessionStorage.setItem("aij.ready.skipped", "1");
      },
      { t: theme, seed },
    );
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: theme });
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await expect(page.getByTestId("rail")).toBeVisible();
    await goTo(page, "Pools");
    await expect(page.getByTestId("pools-screen")).toBeVisible();
  }

  /** Controls in `scope` a screen reader would announce with no name. */
  async function unnamed(scope: import("@playwright/test").Locator): Promise<string[]> {
    return scope.locator("button, input, select, textarea, [role=radio], [role=checkbox], [role=radiogroup]").evaluateAll((all) =>
      all.flatMap((el) => {
        const labelledBy = el.getAttribute("aria-labelledby");
        const named =
          (el.getAttribute("aria-label") ?? "").trim() ||
          (labelledBy ? labelledBy.split(" ").map((id) => document.getElementById(id)?.textContent ?? "").join("").trim() : "") ||
          (el instanceof HTMLInputElement && el.labels && [...el.labels].map((l) => l.textContent ?? "").join("").trim()) ||
          (el.textContent ?? "").trim() ||
          (el.getAttribute("title") ?? "").trim();
        return named ? [] : [el.outerHTML.slice(0, 120)];
      }),
    );
  }

  for (const theme of ["dark", "light"] as const) {
    test(`every setup step: each control named, the current step said — ${theme}`, async ({ page }) => {
      await openPools(page, theme, null);
      await page.getByTestId("pools-new").click();
      const wizard = page.getByTestId("new-pool");
      // D-126: How to start's choices are cards, a radio in each.
      await expect(wizard.locator('[data-template="blank"]').getByRole("radio")).toBeChecked();
      for (const step of ["template", "where", "who", "lead", "everyone", "talk", "own", "tools", "review"]) {
        if (step === "tools" && (await page.getByTestId("new-pool-step-tools").count()) === 0) continue;
        await expect(page.getByTestId(`new-pool-step-${step}`)).toBeVisible();
        // D-126: the steps beside are the kit's FlowSteps.
        await expect(wizard.locator(`[data-testid=new-pool-steps] [data-testid=flow-step][data-step="${step}"]`)).toHaveAttribute("aria-current", "step");
        await expect(page.getByTestId("new-pool-step-title")).not.toBeEmpty();
        expect(await unnamed(wizard), step).toEqual([]);
        expect(await scanSeriousWithConfirm(page), `${step} ${theme}`).toHaveLength(0);
        // An App is a logo card (its checkbox in its label); the rc3 critique:
        // Your apps first, the sessions open now their own section.
        if (step === "who") await page.getByTestId("new-pool-apps").getByTestId("new-pool-candidate").first().locator("label").first().click();
        if (step !== "review") await page.getByTestId("new-pool-next").click();
      }
    });

    test(`the canvas: the selected card says so, the inspector's heading names it — ${theme}`, async ({ page }) => {
      await openPools(page, theme, canvasSeed(T0));
      await page.getByTestId("pool-card-tile").filter({ hasText: "Checkout team" }).click();
      await expect(page.getByTestId("pool-canvas")).toBeVisible();
      const heading = page.locator("#pool-inspector-title");
      await expect(heading).toHaveText("Checkout team");
      await expect(page.getByRole("complementary").filter({ has: heading })).toHaveAccessibleName("Checkout team");
      const name = page.locator('[data-node-name="s-plan"]');
      await name.click();
      await expect(heading).toHaveText("Planner");
      await expect(page.locator('[data-node="s-plan"]')).toHaveAttribute("aria-current", "true");
      await expect(name).toHaveAttribute("aria-pressed", "true");
      await expect(page.locator('[data-node="s-cart"]')).not.toHaveAttribute("aria-current", "true");
      expect(await unnamed(page.getByTestId("pool-inspector"))).toEqual([]);
      expect(await scanSeriousWithConfirm(page), theme).toHaveLength(0);
    });
  }
});
