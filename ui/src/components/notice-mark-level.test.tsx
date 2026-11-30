/**
 * H39 (0.5.4): a notice's mark takes its tone from the notice's level, by
 * the one rule (`noticeLevel`, with `facts.critical`; `noticeTone`), in the
 * rail and in the centre alike. Under memory pressure (L3, H33's critical
 * fact) the rail row's line drew a red ✕ while its mark was an amber ⚠.
 * H38: the mark's tile is the `control` step, never the centre's own
 * surface-2 (it vanished there).
 */
import { cleanup, render, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { NoticeMark, NoticeRow } from "./NoticeRow";
import { RailNoticeRow } from "./RailNoticeRow";
import { noticeTone } from "../lib/notice-words";
import { noticeLevel } from "../lib/attention";
import type { NoticeActions } from "../lib/notice-actions";
import type { NoticeInfo } from "../lib/ipc/notices";

const T0 = Date.now();
const facts = { window: null, resets_at_ms: null, sessions: null, version: null, channel: null, attempt: null, tries: null, account: null };
const target = { session_id: null, conversation_id: null, account_id: null, project_id: null, page: null, task_id: null, pool_id: null };
function notice(over: Partial<NoticeInfo>): NoticeInfo {
  return { id: 1, kind: "room", needs: true, title: "Your Mac is under memory pressure", detail: "macOS reports memory pressure", project_id: null, project: null, target, facts, action: "this-computer", meter: null, created_ms: T0, unread: true, subject: `n:${over.id ?? 1}`, snoozed: false, snoozed_until_ms: null, muted: false, dismissed: false, ...over };
}
const actions: NoticeActions = { primary: vi.fn(), canHandOver: () => false, handOverSubject: () => null, second: vi.fn(), snooze: vi.fn(async () => true), wake: vi.fn(), mute: vi.fn(), quietSince: () => null };

afterEach(cleanup);

/** The rail's mark and line, and the centre's mark, for one need. */
function drawn(need: NoticeInfo) {
  const rail = render(<RailNoticeRow notice={need} now={T0} onOpen={() => undefined} canHandOver={false} />);
  const row = rail.getByTestId("rail-notice");
  const railMark = within(row).getByTestId("notice-mark");
  const line = row.querySelector<HTMLElement>(".level-mark");
  const centre = render(
    <ul>
      <NoticeRow notice={need} actions={actions} now={T0} />
    </ul>,
  );
  const centreMark = within(centre.container).getByTestId("notice-mark");
  return { level: row.getAttribute("data-level"), railMark, line, centreMark };
}

const HUE = { 2: "text-warning", 3: "text-danger" } as const;

describe("H39 a notice's mark says its level", () => {
  for (const [label, need, level, tone] of [
    ["the Mac getting tight (room, L2)", notice({ id: 1 }), 2, "warn"],
    ["the Mac under pressure (room, L3: facts.critical)", notice({ id: 2, facts: { ...facts, critical: true } }), 3, "err"],
    ["a session working the Mac hard (heavy, L2)", notice({ id: 3, kind: "heavy", title: "builder-1 is working your Mac hard", detail: "CPU 96% for a minute" }), 2, "warn"],
    // `heavy` is L2 whatever its facts (the one table): critical doesn't raise it.
    ["heavy with the critical fact stays L2 (the one table)", notice({ id: 4, kind: "heavy", title: "builder-1 is working your Mac hard", detail: "CPU 96%", facts: { ...facts, critical: true } }), 2, "warn"],
  ] as const) {
    it(`${label}: the rail's mark, its line and the centre's mark agree`, () => {
      expect(noticeLevel(need)).toBe(level);
      expect(noticeTone(need)).toBe(tone);
      const { level: drawnLevel, railMark, line, centreMark } = drawn(need);
      expect(drawnLevel).toBe(String(level));
      expect(line?.getAttribute("data-level")).toBe(String(level));
      for (const mark of [railMark, centreMark]) {
        expect(mark.getAttribute("data-tone")).toBe(tone);
        expect(mark.className).toContain(HUE[level]);
      }
    });
  }

  it("an Account's room: L3 out under a live session is red, L2 at 8 % amber, L1 with nothing live a note (never amber)", () => {
    const quota = (meter: number, sessions: number) => notice({ id: 10 + meter, kind: "quota", title: "Work Max is almost out of room", detail: "", meter, action: "hand-over", facts: { ...facts, sessions } });
    expect([noticeTone(quota(0, 1)), noticeTone(quota(8, 1)), noticeTone(quota(5, 0))]).toEqual(["err", "warn", "note"]);
    const { railMark } = drawn(quota(5, 0));
    expect(railMark.className).not.toMatch(/text-(warning|danger)/);
  });

  it("what already happened keeps its kind's look; an inferred ask keeps its level, its ring hollow", () => {
    expect(noticeTone(notice({ kind: "finished", needs: false }))).toBe("ok");
    expect(noticeTone(notice({ kind: "restarted", needs: false }))).toBe("err");
    expect(noticeTone(notice({ kind: "quota", needs: false, facts: { ...facts, credits: "14,150 credits left" } }))).toBe("info");
    const asks = notice({ id: 20, kind: "asks", title: "builder-1", detail: "In “Team”", action: "open", facts: { ...facts, probably: true } });
    expect(noticeTone(asks)).toBe("ask");
    const { line } = drawn(asks);
    expect(line?.getAttribute("data-level")).toBe("2");
    expect(line?.getAttribute("data-probably")).toBe("true");
  });

  it("H38: the tile is the control step over whatever it sits on, never surface-2 (the centre's own)", () => {
    const view = render(<NoticeMark notice={notice({})} />);
    const mark = view.getByTestId("notice-mark");
    expect(mark.className).toContain("bg-control");
    expect(mark.className).not.toContain("bg-surface-2");
  });
});
