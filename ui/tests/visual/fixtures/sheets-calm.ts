/**
 * AJ-E3614 (D-117, sheets, dialogs and toasts, calm): what the calm pass
 * opens, shared by its before-and-after captures (`calm-captures.spec.ts`)
 * and its attention budget ((xix) in `attention-budget.spec.ts`). Every
 * dialog and sheet VALIDATION N1 opens (`dialog-cases.ts`), and what
 * floats that isn't a dialog: the Go to palette (with its preview, and
 * while AI Juggler's service isn't answering), the window's banners (an
 * update, the service not answering) and the toasts (a result with Undo,
 * a failure). Gallery fixtures only (allStatuses, generic names).
 */
import { expect, type Page } from "@playwright/test";
import { allStatuses } from "../fixtures";
import { open, type Size, type Theme } from "../gallery-04";
import { DIALOG_CASES, openDialogCase } from "./dialog-cases";

const SHEET_WIDE: Size = { width: 1280, height: 800 };
const SHEET_NARROW: Size = { width: 1024, height: 680 };

/** A scene: what it shows, where (`area`: the dialog, the palette, the
 * banner, the toast), and how it is opened. */
export interface SheetScene {
  name: string;
  /** The sizes it is captured and measured at. */
  sizes: Size[];
  /** The selector of what the scene shows. */
  area: string;
  open: (page: Page, theme: Theme, size: Size) => Promise<void>;
}

/** The dialogs the persona meets most, measured at 1024 too. */
const NARROW_TOO = new Set(["New session", "Continue on another account", "the switch wizard, Confirm", "Quit AI Juggler", "the limit", "Move or Copy to account"]);

const slug = (name: string) =>
  name
    .toLowerCase()
    .replace(/['’,]/g, "")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");

/** The last modal dialog open. */
const DIALOG = "[role='dialog'][aria-modal='true'], [role='alertdialog'], dialog[open]";

const T0 = 1_728_800_000_000;
const UPDATE_STATUS = {
  current_version: "0.1.0",
  channel: "beta",
  edition: "main",
  app_name: "AI Juggler",
  channels: ["stable", "beta"],
  configured: true,
  check_on_launch: true,
  state: "available",
  available: { version: "0.2.0", date_ms: null, notes: "Plenty changed." },
  progress: null,
  error: null,
  error_kind: null,
  error_detail: null,
  restart_wait: null,
  backup_path: null,
  checked_at_ms: null,
};
/** One need of AI Juggler's own in Notifications, for a snooze that fails. */
const NOTICE = {
  id: 41,
  kind: "quota",
  needs: true,
  title: "Claude Max 20x is almost out of room",
  detail: "7% of its 5-hour window left",
  project_id: null,
  project: null,
  target: { session_id: null, conversation_id: null, account_id: "claude-work", project_id: null, page: null, task_id: null, pool_id: null },
  facts: { window: "5-hour", resets_at_ms: T0 + 95 * 60_000, sessions: 2, version: null, channel: null, attempt: null, tries: null, account: "Claude Max 20x" },
  action: "hand-over",
  meter: 7,
  created_ms: T0 - 3 * 60_000,
  unread: true,
  snoozed_until_ms: null,
  muted: false,
  dismissed: false,
};

/** The palette, opened as a user does (⌘K). */
async function openPalette(page: Page): Promise<void> {
  await page.keyboard.press("Meta+K");
  await expect(page.getByTestId("goto-palette")).toBeVisible();
}

const FLOATING: SheetScene[] = [
  {
    name: "palette",
    sizes: [SHEET_WIDE, SHEET_NARROW],
    area: "[data-testid='goto-palette']",
    open: async (page, theme, size) => {
      await open(page, theme, size, { __AIJ_FIXTURE__: allStatuses });
      await openPalette(page);
    },
  },
  {
    name: "palette-preview",
    sizes: [SHEET_WIDE],
    area: "[data-testid='goto-palette']",
    open: async (page, theme, size) => {
      await open(page, theme, size, { __AIJ_FIXTURE__: allStatuses });
      await openPalette(page);
      // A session found by its words, its preview to the right (→).
      await page.keyboard.type("flaky");
      await expect(page.getByTestId("goto-group-sessions")).toBeVisible();
      const first = await page.locator("[role='option']").evaluateAll((rows) => rows.findIndex((row) => row.closest("[data-testid='goto-group-sessions']")));
      for (let n = 0; n < first; n++) await page.keyboard.press("ArrowDown");
      await page.keyboard.press("ArrowRight");
      await expect(page.getByTestId("goto-preview")).toBeVisible();
    },
  },
  {
    name: "palette-offline",
    sizes: [SHEET_WIDE],
    area: "[data-testid='goto-palette']",
    open: async (page, theme, size) => {
      await open(page, theme, size, { __AIJ_FIXTURE__: allStatuses, __AIJ_OFFLINE__: { since_ms: T0 - 20_000 } });
      await openPalette(page);
      await expect(page.getByTestId("goto-offline")).toBeVisible();
    },
  },
  {
    // 0.5.4: the update is a mark beside the version, not a banner.
    name: "update-popover",
    sizes: [SHEET_WIDE],
    area: "[data-testid='update-popover']",
    open: async (page, theme, size) => {
      await open(page, theme, size, { __AIJ_FIXTURE__: allStatuses, __AIJ_UPDATE_STATUS__: UPDATE_STATUS });
      await page.getByTestId("update-mark").hover();
      await expect(page.getByTestId("update-popover")).toBeVisible();
    },
  },
  {
    name: "banner-offline",
    sizes: [SHEET_WIDE],
    area: "[data-testid='offline-banner']",
    open: async (page, theme, size) => {
      await open(page, theme, size, { __AIJ_FIXTURE__: allStatuses, __AIJ_OFFLINE__: { since_ms: T0 - 20_000 } });
      await expect(page.getByTestId("offline-banner")).toBeVisible();
    },
  },
  {
    // A result with Undo: a session archived from History.
    name: "toast-undo",
    sizes: [SHEET_WIDE],
    area: "[data-testid='toast-stack']",
    open: async (page, theme, size) => {
      await open(page, theme, size, { __AIJ_FIXTURE__: allStatuses, __AIJ_TOAST_PAUSED__: true });
      await page.locator("header").getByRole("button", { name: "History", exact: true }).click();
      await page.getByTestId("page-session-item").first().click({ button: "right" });
      await page.getByRole("menuitem", { name: /^Archive/ }).click();
      await expect(page.getByTestId("toast")).toContainText("archived");
    },
  },
  {
    // A failure: a snooze that couldn't be saved, with Retry.
    name: "toast-error",
    sizes: [SHEET_WIDE],
    area: "[data-testid='toast-stack']",
    open: async (page, theme, size) => {
      await open(page, theme, size, { __AIJ_FIXTURE__: allStatuses, __AIJ_TOAST_PAUSED__: true, __AIJ_NOTICES__: { app: [NOTICE], earlier: [] }, __AIJ_NOTICES_FAIL__: "AI Juggler couldn't save that just now." });
      await page.getByTestId("notification-bell").click();
      await page.getByTestId("notice-more").first().click();
      await page.getByTestId("notice-snooze-hour").click();
      await expect(page.getByTestId("toast")).toHaveAttribute("data-tone", "error");
    },
  },
];

/** Every scene: N1's dialogs (each at 1280, the busiest at 1024 too), then what floats. */
export const SHEET_SCENES: SheetScene[] = [
  ...DIALOG_CASES.map(
    (sheet): SheetScene => ({
      name: `dialog-${slug(sheet.name)}`,
      sizes: NARROW_TOO.has(sheet.name) ? [SHEET_WIDE, SHEET_NARROW] : [SHEET_WIDE],
      area: DIALOG,
      open: async (page, theme, size) => {
        await openDialogCase(page, theme, size, sheet);
        // The dialog as it is, not a part's loading placeholder.
        await page.locator("html:not([data-loading-parts])").waitFor({ state: "attached" });
      },
    }),
  ),
  ...FLOATING,
];
