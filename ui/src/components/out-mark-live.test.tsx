/**
 * H35 (0.5.4, D-117): an Account that is Out is L3, red, only while work
 * runs on it (a live session on that Account), and an L1 note, its glyph
 * quiet, when nothing runs on it. The rail's icon-only Out mark (an App's
 * header, an idle App's row) and the top bar's out count take that level
 * from the one rule (`RoomChip`'s `roomLevel`), from the work running now
 * (`workingRows`, `liveOnRoom`). Home's runway chip (under each App on
 * Your apps) is in home-app-runway.test.
 *
 * The world is AJ-E3210's split sign-in: the aij-test profile's desktop
 * App is on the personal plan (out), its folder's CLI on the Team seat.
 */
import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as subs from "../lib/ipc/subscriptions";
import * as quota from "../lib/ipc/quota";
import type { QuotaDisplayData } from "../lib/ipc/quota";
import type { SubscriptionInfo } from "../lib/subscriptions";
import { liveOnAccount, liveOnRoom, workingRows, type WorkingRow } from "../lib/room-mark";
import { RoomCount, type RoomWork } from "./RoomChip";
import { PlaceHeader } from "./PlaceHeader";
import { RailIdleApp } from "./RailIdleApp";
import { instance } from "../test/fixtures";
import { placesConversations } from "../preview/places";
import type { ConversationInfo } from "../types/generated/ConversationInfo";

const NOW = Date.UTC(2026, 10, 18, 21, 0, 0);
const RESET = NOW + 10 * 3_600_000;
const TEAM = "acct:anthropic:team";
const PERSONAL = "acct:anthropic:personal";
const PROFILE_APP = "app:claude-app:/u/ClaudeProfiles/aij-test";

const account = (id: string, folders: string[], apps: string[]): SubscriptionInfo => ({
  key: id,
  account_id: id,
  name: null,
  display_name: id === TEAM ? "Team" : "Personal Max",
  colour_slot: null,
  tool: "claude-code",
  state: "signed_in",
  email: null,
  organisation: null,
  reason: null,
  profiles: folders.map((folder) => ({ id: folder, label: folder, folder: `~/p/${folder}`, plan: null, renewal_date: null, fee_usd: null })),
  plan: null,
  renewal_date: null,
  fee_usd: null,
  differs: [],
  choices: [],
  apps,
});

const reading = (folder: string, under: string | null, used: number): QuotaDisplayData => ({
  account: folder,
  signed_in_as: under,
  weekly: { state: used >= 100 ? "exhausted" : "tracking", percentage: used, badge: "measured", stale_note_ms: null, resets_at_ms: RESET, reset_basis: "measured", measured_at_ms: NOW - 60_000, burned_tokens: 0, burned_credits: null, headroom_tokens: null },
  weekly_omitted_reason: null,
  five_hour: null,
  five_hour_omitted_reason: null,
  forecast: { state: "learning", tte_min: null, range_min: null, range_max: null, badge: "learning" },
  renewal: { state: "none", label: "", entered_by_user: false },
  unavailable_reason: null,
  credits: null,
});

const ACCOUNTS = [account(TEAM, ["default", "shared"], ["cli:default", "cli:shared"]), account(PERSONAL, ["personal"], ["cli:personal", PROFILE_APP])];
const READINGS = [reading("default", TEAM, 7), reading("shared", TEAM, 7), reading("personal", PERSONAL, 100), reading("shared", PERSONAL, 100)];

beforeEach(() => {
  vi.useFakeTimers({ now: NOW, toFake: ["setTimeout", "clearTimeout", "setInterval", "clearInterval", "Date"] });
  vi.spyOn(subs, "subscriptionsList").mockImplementation(() => Promise.resolve(ACCOUNTS));
  vi.spyOn(quota, "quotaDisplayAll").mockImplementation(() => Promise.resolve(READINGS));
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.restoreAllMocks();
});

async function pass(ms: number): Promise<void> {
  await act(async () => {
    await vi.advanceTimersByTimeAsync(ms);
  });
}

const running = (id: string, folder: string) => instance({ id, account_id: folder, status: "running" });
const conversation = (id: string, folder: string, live: boolean): ConversationInfo => ({ ...placesConversations(NOW)[0]!, id, account_id: folder, live, session_id: null });
const glyphMuted = (el: HTMLElement) => el.className.includes("text-muted") && !el.className.includes("text-danger");

describe("H35: the live work on an Account (one rule for every Out mark)", () => {
  it("counts AI Juggler's live sessions and the live ones other apps run, never an ended one", () => {
    const working = workingRows(
      [running("a", "personal"), instance({ id: "b", account_id: "personal", status: "finished" }), instance({ id: "c", account_id: "personal", status: "waiting_user" })],
      [conversation("x", "personal", true), conversation("y", "personal", false)],
    );
    expect(working.map((row) => row.key)).toEqual(["s:a", "s:c", "c:personal/x"]);
    expect(liveOnAccount(ACCOUNTS[1]!, working)).toBe(3);
    expect(liveOnAccount(ACCOUNTS[0]!, working)).toBe(0);
  });

  it("reads the Account the mark reads: a desktop App's own (not its folder's CLI's), and its own rows once", () => {
    const onShared: WorkingRow[] = [{ key: "s:cli", folder: "shared" }];
    // The CLI on the shared folder works on the Team seat, not the profile's personal plan.
    expect(liveOnRoom(PROFILE_APP, "shared", ACCOUNTS, onShared)).toBe(0);
    expect(liveOnRoom("cli:shared", "shared", ACCOUNTS, onShared)).toBe(1);
    // Work on the personal folder (its Account's) counts; so do its own rows, each once.
    const working: WorkingRow[] = [{ key: "s:p", folder: "personal" }, { key: "c:shared/own", folder: "shared" }];
    expect(liveOnRoom(PROFILE_APP, "shared", ACCOUNTS, working)).toBe(1);
    expect(liveOnRoom(PROFILE_APP, "shared", ACCOUNTS, working, ["c:shared/own", "s:p", "c:shared/ended"])).toBe(2);
    // A folder no Account lists stands for itself.
    expect(liveOnRoom(null, "loose", ACCOUNTS, [{ key: "s:l", folder: "loose" }])).toBe(1);
  });
});

describe("H35: the top bar's out count", () => {
  it("with nothing running on the out Account: quiet (L1), still saying how many are out", async () => {
    render(<RoomCount sessions={[running("t", "shared")]} />);
    await pass(0);
    const count = screen.getByTestId("header-room-count");
    expect(count.textContent).toContain("1 account out");
    expect(count.dataset.kind).toBe("out");
    expect(count.dataset.level).toBe("1");
    expect(glyphMuted(count)).toBe(true);
  });

  it("with work running on the out Account: the danger word (L3)", async () => {
    render(<RoomCount sessions={[running("p", "personal")]} />);
    await pass(0);
    const count = screen.getByTestId("header-room-count");
    expect(count.textContent).toContain("1 account out");
    expect(count.dataset.level).toBe("3");
    expect(count.className).toContain("text-danger");
  });

  it("without the sessions (its level unknown): the danger word, as before", async () => {
    render(<RoomCount />);
    await pass(0);
    expect(screen.getByTestId("header-room-count").className).toContain("text-danger");
    expect(screen.getByTestId("header-room-count").dataset.level).toBeUndefined();
  });
});

const place = { key: "app|claude-app|aij-test", app: "Claude app", appId: "claude-app", kind: "desktop" as const, profile: "aij-test", appPid: 7, host: null };
const header = (roomWork?: RoomWork) => (
  <PlaceHeader place={place} label="Claude app" count={1} needs={0} folded={null} onToggle={() => {}} roomOf="shared" roomApp={PROFILE_APP} roomWork={roomWork} />
);

describe("H35: the rail's icon-only Out mark on an App's header", () => {
  it("nothing running on its Account (its folder's CLI on the Team seat aside): a quiet note (L1)", async () => {
    render(header({ sessions: [running("cli", "shared")], own: [] }));
    await pass(0);
    const mark = screen.getByTestId("place-room");
    expect(mark.dataset.kind).toBe("out");
    expect(mark.dataset.level).toBe("1");
    expect(glyphMuted(mark)).toBe(true);
  });

  it("its own session working: red (L3)", async () => {
    render(header({ sessions: [running("own", "shared")], own: ["s:own"] }));
    await pass(0);
    const mark = screen.getByTestId("place-room");
    expect(mark.dataset.level).toBe("3");
    expect(mark.className).toContain("text-danger");
  });

  it("without the work (unknown): red, as before", async () => {
    render(header());
    await pass(0);
    expect(screen.getByTestId("place-room").className).toContain("text-danger");
  });
});

describe("H35: the rail's icon-only Out mark on an idle App's row", () => {
  const app = { key: "app|claude-app|aij-test", kind: "desktop" as const, name: "Claude app · aij-test", app: "Claude app", profile: "aij-test", appId: "claude-app", lastMs: 0, appPid: null, cannotStart: null, tool: null, sessions: [], placeId: PROFILE_APP, accountId: null, folder: "shared" };
  const row = (sessions: RoomWork["sessions"]) => <RailIdleApp app={app} open={false} onToggle={() => {}} now={NOW} roomWork={{ sessions }} />;

  it("nothing running on its Account: a quiet note (L1)", async () => {
    render(row([]));
    await pass(0);
    const mark = screen.getByTestId("rail-idle-room");
    expect(mark.dataset.level).toBe("1");
    expect(glyphMuted(mark)).toBe(true);
  });

  it("another App working on its Account: red (L3)", async () => {
    render(row([running("p", "personal")]));
    await pass(0);
    const mark = screen.getByTestId("rail-idle-room");
    expect(mark.dataset.level).toBe("3");
    expect(mark.className).toContain("text-danger");
  });
});
