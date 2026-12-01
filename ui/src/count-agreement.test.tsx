/**
 * AJ-E3602 R1–R6 (D-117 point 5): one count of what needs you — L2 and L3
 * only, each once — and the surfaces agree on it: the bell, Home's title
 * and its pinned zone, the rail's Needs you head and the window's title
 * (the tray and the app badge read the backend's same count, from the
 * table `lib/fixtures/attention-levels.json` both sides are tested
 * against). Reviews (L1) are listed under "To review" and never counted.
 * On the gate's `allStatuses` (one session per status, reviews among
 * them, plus an Account low with nothing live on it and one at 8 % under
 * a live session) and on the flood fixture (six that ask and one that
 * broke), reviews included and excluded.
 *
 * AJ-E2502 (§1.1, the approved design of 2026-10-27), D-49: one count.
 * The backend works Needs you out (here the preview's stand-in for it);
 * the bell, Home and the rail all read that one list and its one count,
 * the model's own needs (an account almost out of room) included. The app
 * badge and the menu-bar item read the same model
 * (`crates/juggler-app/tests/notification_model.rs`).
 */
import { cleanup, render, waitFor, type RenderResult } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { resetNoticeStandIn, type NoticeSeed } from "./lib/ipc/notices";
import { resetNotices } from "./lib/notices-store";
import { account as accountRow, instance, project } from "./test/fixtures";
import type { InstanceInfo } from "./types/generated/InstanceInfo";

vi.mock("./components/TerminalView", () => ({
  TerminalView: ({ id }: { id: string }) => <div data-testid={`terminal-${id}`} />,
}));

const w = () => window as unknown as { __AIJ_NOTICES__?: NoticeSeed };
const T0 = Date.now();

beforeEach(() => {
  window.matchMedia ??= ((query: string) =>
    ({ matches: false, media: query, onchange: null, addListener() {}, removeListener() {}, addEventListener() {}, removeEventListener() {}, dispatchEvent: () => false }) as MediaQueryList);
  localStorage.setItem("aij.onboarding.dismissed", "1");
  sessionStorage.setItem("aij.ready.skipped", "1");
  resetNoticeStandIn();
  resetNotices();
});
afterEach(() => {
  cleanup();
  delete w().__AIJ_NOTICES__;
  Reflect.deleteProperty(window, "__AIJ_FIXTURE__");
  localStorage.clear();
  sessionStorage.clear();
});

/** Home's heading's count: "3 need you" (D-118's mock: one number). */
const count = (heading: string) => Number(/^(\d+) needs? you/.exec(heading)?.[1] ?? 0);

it("the bell, Home and the rail show one Needs you count, the model's own needs included", async () => {
  w().__AIJ_NOTICES__ = {
    app: [
      {
        id: 9,
        kind: "quota",
        needs: true,
        title: "Work Max is almost out of room",
        detail: "7% of its 5-hour window left",
        project_id: null,
        project: null,
        target: { session_id: null, conversation_id: null, account_id: "claude-max", project_id: null, page: null, task_id: null, pool_id: null },
        facts: { window: "5-hour", resets_at_ms: T0 + 3_600_000, sessions: 1, version: null, channel: null, attempt: null, tries: null, account: "Work Max" },
        action: "hand-over",
        meter: 7,
        created_ms: T0,
        unread: true,
        subject: "quota:claude-max",
        snoozed: false,
        snoozed_until_ms: null,
        muted: false,
        dismissed: false,
      },
    ],
  };
  const { default: App } = await import("./App");
  const view = render(<App />);
  const heading = await view.findByTestId("home-heading");
  await waitFor(() => expect(view.getByTestId("home-needs").textContent).toContain("Work Max is almost out of room"));
  // Home's heading counts the rows it shows (the 0.2 walk, F4), read
  // again when the backend's count moves: the two meet, once both have
  // the notice and the preview's session that asks. They agree at 1 for
  // a moment before that, and a busy run once asserted there.
  await waitFor(() => {
    const shown = count(heading.textContent ?? "");
    expect(shown).toBeGreaterThanOrEqual(2);
    expect(view.getByTestId("bell-count").textContent).toBe(String(shown));
  });
  const home = count(heading.textContent ?? "");
  expect(view.getByTestId("notification-bell").getAttribute("aria-label")).toContain(`${home} things need you`);
  await waitFor(() => expect(view.getByTestId("rail-needs-you").textContent).toContain(String(home)));
  expect(view.getAllByTestId("rail-notice").some((row) => row.textContent?.includes("Work Max is almost out of room"))).toBe(true);
  // The Floor list says the same number (the persona walk's pilot: the
  // Floor said 1 while Home said 4); its sessions waiting are its chip's.
  const { FloorList } = await import("./pages/floor/FloorList");
  const floor = render(<FloorList />);
  await waitFor(() => expect(floor.getByTestId("floor-list-summary").textContent).toMatch(new RegExp(`· ${home} needs? you`)));
});

/** D-117 (AJ-E3602): the one count holds L2 and L3 only. A note — here an
 * Account low (18 %) with a session live on it, L1 — is listed (the rail's
 * "To review", Home's counts line) and counted nowhere: the bell, Home's
 * heading and the rail's head still agree. */
it("a note is listed but never counted, and the three counts still agree (D-117)", async () => {
  const quota = (id: number, meter: number, account: string) => ({
    id,
    kind: "quota",
    needs: true,
    title: `${account} is running low`,
    detail: `${meter}% of its 5-hour window left`,
    project_id: null,
    project: null,
    target: { session_id: null, conversation_id: null, account_id: `acct-${id}`, project_id: null, page: null, task_id: null, pool_id: null },
    facts: { window: "5-hour", resets_at_ms: T0 + 3_600_000, sessions: 1, version: null, channel: null, attempt: null, tries: null, account },
    action: "hand-over",
    meter,
    created_ms: T0,
    unread: true,
    subject: `quota:acct-${id}`,
    snoozed: false,
    snoozed_until_ms: null,
    muted: false,
    dismissed: false,
  });
  w().__AIJ_NOTICES__ = { app: [quota(11, 18, "Side Pro")] };
  const { default: App } = await import("./App");
  const view = render(<App />);
  const heading = await view.findByTestId("home-heading");
  // D-118: Home pins L2 and L3 only; the note is named in its counts line.
  await waitFor(() => expect(view.getByTestId("home-counts").textContent).toMatch(/\d+ to review/));
  expect(view.queryByTestId("home-needs")?.textContent ?? "").not.toContain("Side Pro is running low");
  await waitFor(() => {
    const shown = count(heading.textContent ?? "");
    expect(shown).toBeGreaterThanOrEqual(1);
    expect(view.getByTestId("bell-count").textContent).toBe(String(shown));
  });
  const home = count(heading.textContent ?? "");
  await waitFor(() => expect(/Needs you\D*(\d+)/.exec(view.getByTestId("rail-needs-you").textContent ?? "")?.[1]).toBe(String(home)));
  // Listed: under the rail's To review, and named in Home's counts line.
  const toReview = view.getByTestId("rail-to-review");
  const low = view.getAllByTestId("rail-notice").find((row) => row.textContent?.includes("Side Pro is running low"))!;
  expect(toReview.compareDocumentPosition(low) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(low.getAttribute("data-level")).toBe("1");
  expect(view.getByTestId("home-counts").textContent).toMatch(/\d+ to review/);
});

// ---------------------------------------------------------------------
// AJ-E3602: the surfaces agree on the gate's fixtures.

/** What each surface says: its count and, where it shows one, its level. */
interface Surfaces {
  bell: number;
  bellLevel: string | null;
  home: number;
  zone: number;
  zoneLevel: string | null;
  rail: number;
  railLevel: string | null;
  title: number;
  /** The rail's Needs you rows that count (L2, L3), listed. */
  railLoudRows: number;
  /** The rail's rows under To review (L1), listed. */
  railNotes: number;
}

const num = (text: string | null | undefined) => Number(/\d+/.exec(text ?? "")?.[0] ?? 0);

function surfaces(view: RenderResult): Surfaces {
  const bell = view.queryByTestId("bell-count");
  const zone = view.queryByTestId("home-needs-now-section")?.querySelector<HTMLElement>("[data-testid='section-count']") ?? null;
  const railHead = view.getByTestId("rail-needs-you").querySelector<HTMLElement>("[data-testid='section-count']");
  const rail = view.getByTestId("rail");
  const rows = [...rail.querySelectorAll<HTMLElement>("[data-testid='need-word'], [data-testid='rail-notice']")];
  return {
    bell: num(bell?.textContent),
    bellLevel: bell?.getAttribute("data-level") ?? null,
    home: count(view.getByTestId("home-heading").textContent ?? ""),
    zone: num(zone?.textContent),
    zoneLevel: zone?.getAttribute("data-level") ?? null,
    rail: num(railHead?.textContent),
    railLevel: railHead?.getAttribute("data-level") ?? null,
    title: num(/— (\d+) needs? you$/.exec(document.title)?.[1]),
    railLoudRows: rows.filter((row) => Number(row.getAttribute("data-level")) >= 2).length,
    railNotes: rows.filter((row) => row.getAttribute("data-level") === "1").length,
  };
}

/** The app on `fixture` (a fresh module graph: the preview reads its
 * seed once, when it loads), with `notices` from AI Juggler itself. */
async function appOn(fixture: object, notices?: NoticeSeed): Promise<RenderResult> {
  vi.resetModules();
  Object.assign(window, { __AIJ_FIXTURE__: fixture });
  if (notices) w().__AIJ_NOTICES__ = notices;
  // The fresh graph's preview data, read from this seed (as main.tsx does).
  await (await import("./lib/preview-hooks")).loadPreview();
  const { default: App } = await import("./App");
  const view = render(<App />);
  await waitFor(() => expect(view.getByTestId("home-heading").textContent).not.toMatch(/Checking/));
  return view;
}

/** Every surface says `n`, and the rail lists exactly that many loud rows. */
async function agreeOn(view: RenderResult, n: number | null): Promise<Surfaces> {
  let seen: Surfaces | null = null;
  await waitFor(() => {
    const now = surfaces(view);
    const want = n ?? now.railLoudRows;
    expect(want).toBeGreaterThan(0);
    expect({ bell: now.bell, home: now.home, zone: now.zone, rail: now.rail, title: now.title, listed: now.railLoudRows }).toEqual({ bell: want, home: want, zone: want, rail: want, title: want, listed: want });
    seen = now;
  });
  return seen!;
}

const notice = (id: number, kind: string, title: string, over: { meter?: number; sessions?: number; account?: string } = {}) => ({
  id, kind, needs: true, title, detail: over.meter !== undefined ? `${over.meter}% of its 5-hour window left` : "", project_id: null, project: null,
  target: { session_id: null, conversation_id: null, account_id: `acct-${id}`, project_id: null, page: null, task_id: null, pool_id: null },
  facts: { window: over.meter !== undefined ? "5-hour" : null, resets_at_ms: over.meter !== undefined ? T0 + 3_600_000 : null, sessions: over.sessions ?? null, version: null, channel: null, attempt: null, tries: null, account: over.account ?? null },
  action: kind === "quota" ? "hand-over" : "open", meter: over.meter ?? null, created_ms: T0, unread: true, subject: `${kind}:${id}`, snoozed: false, snoozed_until_ms: null, muted: false, dismissed: false,
});
/** Two notes (L1): an Account low with nothing live on it, and a session
 * done, to review. */
const NOTES = [notice(21, "quota", "Side Pro is running low", { meter: 18, sessions: 0, account: "Side Pro" }), notice(23, "review", "“Fix the flaky login test” is done — review it")];
/** An Account at 8 % under a live session: it waits on you (L2). */
const LOW_LIVE = notice(22, "quota", "Team is almost out of room", { meter: 8, sessions: 1, account: "Team" });

/** The gate's `allStatuses` (tests/visual/fixtures.ts), in brief, as
 * `rail-folded-parked.test.tsx` has it (that module is the Playwright
 * harness's): one session per status, and three of a desktop app
 * (running, ended, and crashed, its failure in its status alone). */
const ST = 1_728_800_000_000;
const NEEDS_OF: Partial<Record<InstanceInfo["status"], InstanceInfo["needs_attention"]>> = { waiting_user: "waiting_user", stuck: "stuck", quota_blocked: "quota_blocked", failed: "failed" };
function allStatusesSet() {
  const own = (n: number, status: InstanceInfo["status"], work: boolean): InstanceInfo =>
    instance({ id: `sess-${n}`, status, needs_attention: NEEDS_OF[status] ?? null, account_id: work ? "claude-work" : "claude-personal", account_label: work ? "Work Max" : "Personal", project_id: work ? "proj-1" : "proj-2", started_at_ms: ST - n * 3_600_000, last_activity_ms: ST - n * 3_500_000, quota: status === "quota_blocked" ? { used_percentage: 100, resets_at_ms: ST + 7_200_000, confidence: "measured" } : null });
  const desk = (n: number, status: InstanceInfo["status"]): InstanceInfo => ({ ...own(n, status, false), id: `sess-desktop-${n - 9}`, provider: "fake-desktop", kind: "desktop", account_id: "fake-desk", account_label: "Fake Desk", needs_attention: null, project_id: "proj-3" });
  return {
    now_ms: ST,
    accounts: [accountRow({ id: "claude-work", label: "Work Max" }), accountRow({ id: "claude-personal", label: "Personal" }), accountRow({ id: "fake-desk", provider: "fake-desktop", label: "Fake Desk", preview_opt_in: true })],
    projects: [project({ id: "proj-1", name: "ai-juggler" }), project({ id: "proj-2", name: "storefront" }), project({ id: "proj-3", name: "sacrificial" })],
    sessions: [
      own(1, "starting", true), own(2, "running", true), own(3, "waiting_user", false), own(4, "stuck", true), own(5, "quota_blocked", false),
      own(6, "finished", true), own(7, "stopped", false), own(8, "failed", true), own(9, "handed_over", false),
      desk(10, "running"), desk(11, "finished"), desk(12, "failed"),
    ],
    conversations: [],
  };
}

/** What the backend's rules count on allStatuses (the preview's stand-in
 * runs them: needs.rs's), worked out apart from any view. */
async function allStatusesCount(): Promise<number> {
  const allStatuses = allStatusesSet();
  const { previewNeedsOf } = await import("./preview/needs");
  const { attentionLevel, counted } = await import("./lib/attention");
  return previewNeedsOf({ sessions: allStatuses.sessions, projects: allStatuses.projects, accounts: allStatuses.accounts }).filter((need) => counted(attentionLevel({ need: need.kind }))).length;
}

it("allStatuses: the bell, Home's title and zone, the rail and the window's title say one count; reviews listed, never counted (AJ-E3602 R1, R2, R3, R6)", async () => {
  // Asks, probably stuck, a limit, two stopped with an error: 5.
  const want = await allStatusesCount();
  expect(want).toBe(5);
  const view = await appOn(allStatusesSet(), { app: NOTES });
  const seen = await agreeOn(view, want);
  // R2: the notes are listed, after To review, at L1, and Home's counts
  // line names them; none is in the count (the listed loud rows are it).
  expect(seen.railNotes).toBe(2);
  const toReview = view.getByTestId("rail-to-review");
  const notes = [...view.getByTestId("rail").querySelectorAll<HTMLElement>("[data-testid='need-word'][data-level='1'], [data-testid='rail-notice'][data-level='1']")];
  expect(notes.every((note) => toReview.compareDocumentPosition(note) & Node.DOCUMENT_POSITION_FOLLOWING)).toBe(true);
  expect(view.getByTestId("home-counts").textContent).toMatch(/\d+ to review/);
  expect(view.queryByTestId("home-needs-now-section")?.textContent ?? "").not.toContain("Side Pro is running low");
  // R3: two stopped with an error (L3): every count takes the red; the
  // bell's badge is the alarm one.
  expect([seen.bellLevel, seen.zoneLevel, seen.railLevel]).toEqual(["3", "3", "3"]);
  expect(view.getByTestId("bell-count").className).toContain("bg-count-alarm");
  // R5: five is not a flood: no heads, Home's title one number.
  expect(view.queryAllByTestId("rail-flood-head")).toHaveLength(0);
  expect(view.getByTestId("home-heading").textContent).toMatch(/^5 need you(: |$)/);
  expect(view.getByTestId("home-heading").textContent).not.toContain("5 need you: 2 stopped");
});

it("allStatuses and one Account almost out under a live session: 6, past five, so grouped by kind (AJ-E3602 R5, R6)", async () => {
  const view = await appOn(allStatusesSet(), { app: [...NOTES, LOW_LIVE] });
  const seen = await agreeOn(view, (await allStatusesCount()) + 1);
  expect(seen.railNotes).toBe(2);
  // Each L2 kind under its own head; the two that broke above them all.
  const heads = view.getAllByTestId("rail-flood-head").map((head) => head.textContent);
  expect([...heads].sort()).toEqual(["1 almost out of room", "1 asks you", "1 limit reached", "1 probably stuck"]);
  const first = view.getAllByTestId("rail-flood-head")[0]!;
  const broken = [...view.getByTestId("rail").querySelectorAll<HTMLElement>("[data-testid='need-word'][data-level='3'], [data-testid='rail-notice'][data-level='3']")];
  expect(broken).toHaveLength(2);
  expect(broken.every((row) => row.compareDocumentPosition(first) & Node.DOCUMENT_POSITION_FOLLOWING)).toBe(true);
  expect(view.getByTestId("home-heading").textContent).toMatch(/^6 need you: 2 stopped with an error, /);
  expect(view.getByTestId("home-heading").textContent).toContain("1 low on room");
});

/** The flood (the attention-budget gate's): six that ask, one that broke,
 * one working; with `reviews`, the two notes as well. */
async function flood(reviews: boolean, crash = true) {
  const own = (id: string, over: Parameters<typeof instance>[0]) => instance({ id, account_id: "claude-work", account_label: "Work Max", project_id: "proj-1", started_at_ms: T0 - 3_600_000, last_activity_ms: T0 - 600_000, ...over });
  const sessions = [
    ...Array.from({ length: 6 }, (_, i) => own(`wait-${i}`, { status: "waiting_user", needs_attention: "waiting_user", last_activity_ms: T0 - (i + 1) * 120_000 })),
    ...(crash ? [own("crash", { status: "failed", needs_attention: "failed" })] : []),
    own("busy", { status: "running" }),
  ];
  const accounts = [{ id: "claude-work", provider: "claude-code", label: "Work Max", plan: "max-20x", login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false }];
  return appOn({ accounts, projects: [project({ id: "proj-1", name: "ai-juggler" })], sessions, conversations: [] }, reviews ? { app: NOTES } : undefined);
}

for (const reviews of [false, true]) {
  it(`the flood${reviews ? ", reviews included" : ", no reviews"}: 7 everywhere; what waits grouped by kind, what broke on top; Home's title says the same (AJ-E3602 R5, R6)`, async () => {
    const view = await flood(reviews);
    const seen = await agreeOn(view, 7);
    expect(seen.railNotes).toBe(reviews ? 2 : 0);
    expect([seen.bellLevel, seen.zoneLevel, seen.railLevel]).toEqual(["3", "3", "3"]);
    // The rail: one head for the six that ask, amber on its mark only.
    const heads = view.getAllByTestId("rail-flood-head");
    expect(heads.map((head) => head.textContent)).toEqual(["6 ask you"]);
    expect(heads[0]!.querySelector(".level-mark")?.getAttribute("data-level")).toBe("2");
    expect(heads[0]!.className).not.toMatch(/text-warning|text-danger/);
    // What broke is never grouped away: its row sits above the head.
    const broken = [...view.getByTestId("rail").querySelectorAll<HTMLElement>("[data-testid='need-word'][data-level='3']")];
    expect(broken).toHaveLength(1);
    expect(broken[0]!.compareDocumentPosition(heads[0]!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    // Home's title names them by kind, what broke first.
    expect(view.getByTestId("home-heading").textContent).toBe("7 need you: 1 stopped with an error, 6 ask");
    expect(document.title).toMatch(/ — 7 need you$/);
  });
}

it("nothing broken: every count is neutral, the bell's badge too, and the rail's and the zone's carry the amber mark (AJ-E3602 R3)", async () => {
  const view = await flood(true, false);
  const seen = await agreeOn(view, 6);
  expect([seen.bellLevel, seen.zoneLevel, seen.railLevel]).toEqual(["2", "2", "2"]);
  // The bell: neutral by luminance (--color-count), never the alarm, no hue
  // (the approved mock's badge, audit H4).
  const bell = view.getByTestId("bell-count");
  expect(bell.className).toContain("bg-count");
  expect(bell.className).not.toContain("bg-count-alarm");
  // The rail's head and the zone's: the L2 glyph by a calm-ink number's level.
  for (const head of [view.getByTestId("rail-needs-you"), view.getByTestId("home-needs-now-section")]) {
    expect(head.querySelector("[data-testid='section-count'] .level-glyph")?.getAttribute("data-level")).toBe("2");
  }
  // Six that ask, none broke: one head, no red anywhere in the rail.
  expect(view.getAllByTestId("rail-flood-head").map((head) => head.textContent)).toEqual(["6 ask you"]);
  expect(view.getByTestId("home-heading").textContent).toBe("6 need you: 6 ask");
});

// ---------------------------------------------------------------------
// H33 (0.5.4): the Mac's room need takes its level from one place. Under
// pressure the rail's Needs you row for the Mac drew the L2 mark while the
// top bar and This Mac drew L3: `noticeLevel()` never got the notice's
// critical fact. Now the notice carries it (`NoticeFacts.critical`), and
// the rail's row and head, the bell, Home's need and pinned count and This
// Mac all read L3 under pressure, L2 when tight.

/** An overload alert: macOS's memory pressure (the Mac under pressure,
 * as the backend aligns it), or the processor flat out (tight). */
const overloadAlert = (pressure: boolean) => ({
  key: pressure ? "memory_pressure" : "cpu", kind: pressure ? "memory_pressure" : "cpu",
  title: pressure ? "Your Mac is under memory pressure" : "Your Mac is busy: the processor has been flat out for minutes",
  detail: pressure ? "macOS reports memory pressure" : "97% busy for over two minutes",
  session_id: null, place: null, subject_name: null, subject_bytes: null, subject_estimate: false, subject_cpu: null, subject_windows: null, other_apps: [], since_ms: T0 - 60_000,
});

for (const [machine, want] of [["pressure", 3], ["tight", 2]] as const) {
  it(`the Mac ${machine === "pressure" ? "under pressure" : "getting tight"}: the rail, the bell, Home and This Mac all read L${want} (H33)`, async () => {
    const [{ mockThisMac }, { mockMachineHealth }, { machineStatus }] = await Promise.all([import("./preview/this-mac"), import("./preview/machine"), import("./lib/machine")]);
    const info = mockThisMac([], mockMachineHealth(machine, T0), [], [0, 0], [overloadAlert(machine === "pressure")]);
    Object.assign(window, { __AIJ_THIS_MAC__: info, __AIJ_MACHINE__: machine });
    try {
      const view = await appOn({ accounts: [accountRow({ id: "claude-work", label: "Work Max" })], projects: [], sessions: [], conversations: [] });
      const level = String(want);
      await waitFor(() => {
        const room = view.getAllByTestId("rail-notice").find((row) => row.textContent?.includes("Your Mac is"));
        expect(room?.getAttribute("data-level")).toBe(level);
        // H39: its mark says the same level as its line (red ✕ at L3, amber at L2).
        expect(room?.querySelector("[data-testid='notice-mark']")?.getAttribute("data-tone")).toBe(want === 3 ? "err" : "warn");
      });
      const seen = await agreeOn(view, 1);
      // The rail's head, the bell and Home's pinned count: the Mac's level.
      expect([seen.railLevel, seen.bellLevel, seen.zoneLevel]).toEqual([level, level, level]);
      // Home's own row for the Mac.
      expect(view.getByTestId("home-needs").querySelector<HTMLElement>("[data-kind='mac']")?.getAttribute("data-level")).toBe(level);
      // This Mac (and the top bar's line) read the same summary at the same level.
      expect(machineStatus(info)!.attention).toBe(want);
      expect(view.getAllByTestId("machine-status")[0]!.getAttribute("data-level")).toBe(machine);
      // L3 is said aloud as what broke; L2 as what waits.
      expect(view.getByTestId("bell-count").className).toContain(want === 3 ? "bg-count-alarm" : "bg-count");
    } finally {
      Reflect.deleteProperty(window, "__AIJ_THIS_MAC__");
      Reflect.deleteProperty(window, "__AIJ_MACHINE__");
    }
  });
}
