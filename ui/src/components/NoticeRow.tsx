/**
 * AJ-E2503 — one notice in the centre: an unread dot, its mark, what
 * happened in plain words, its one primary action (and the design's
 * second one beside it), and ⋯ with Snooze 1 h, Snooze until tomorrow,
 * Mute this project and Mute this kind (the shared row menu: icons on
 * every line, ↑↓, Esc). What happened earlier is one quieter line with
 * its time and its link. Every action is the user's click.
 */
import { useState, type JSX, type MouseEvent } from "react";
import { Button } from "./primitives";
import { MenuItem, MenuSeparator, RowMenu, menuPoint } from "./RowMenu";
import { IconInfo, IconMute, IconSnooze } from "./icons-actions";
import { IconAsk, IconClock, IconDone, IconStopped, IconWarn } from "./icons-menu";
import { ChannelChip } from "./ChannelChip";
import { earlierLine, happenedAt, needLine, needMeta, noticeTone, primaryWords, secondOf, type ToneSubject } from "../lib/notice-words";
import type { NoticeActions } from "../lib/notice-actions";
import { watchIdOfNotice } from "../lib/watches-open";
import { DOORS } from "./watches/watches-words";
import type { NoticeInfo } from "../lib/ipc/notices";

/** AJ-E3614 (D-117): one neutral tile for every notice, its level's hue
 * on the icon only, never a tint behind it (amber is never a fill, COL-5):
 * what asks you (L2) and what needs a look amber, what stopped red, done
 * green, a note (L1) and news quiet. H38: the tile is the `control` step
 * (the ink at 8 % dark, 6 % light, over whatever it sits on), so it stands
 * one step off the centre's surface-2 popover and the rail alike, where
 * surface-2 vanished into the one and was faint on the other; every hue
 * on it 5:1 or more in both themes. */
const TONES = {
  ask: { className: "text-warning", Icon: IconAsk },
  warn: { className: "text-warning", Icon: IconWarn },
  note: { className: "text-muted", Icon: IconInfo },
  ok: { className: "text-success", Icon: IconDone },
  err: { className: "text-danger", Icon: IconStopped },
  info: { className: "text-muted", Icon: IconClock },
};

/** A notice's mark, its tone by the one rule (`noticeTone`: a need's
 * level, H39); `small` in the rail. */
export function NoticeMark({ notice, small = false }: { notice: ToneSubject; small?: boolean }): JSX.Element {
  const toneName = noticeTone(notice);
  const tone = TONES[toneName];
  return (
    <span aria-hidden="true" className={"flex shrink-0 items-center justify-center rounded-lg bg-control " + (small ? "size-6 " : "size-8 ") + tone.className} data-testid="notice-mark" data-tone={toneName}>
      <tone.Icon width={small ? 14 : 16} height={small ? 14 : 16} />
    </span>
  );
}

function Line({ icon: Icon, label }: { icon: typeof IconSnooze; label: string }): JSX.Element {
  return (
    <span className="flex items-center gap-2">
      <Icon width={14} height={14} aria-hidden="true" className="shrink-0 text-muted" />
      <span data-label>{label}</span>
    </span>
  );
}

/** `lead`: the first need's main action is the centre's one filled
 * button (BTN-1, as Home's Needs you); the others' are secondary. */
export function NoticeRow({ notice, actions, now, onEditWatch, lead = false }: { notice: NoticeInfo; actions: NoticeActions; now: number; onEditWatch?: (id: string) => void; lead?: boolean }): JSX.Element {
  const [menuAt, setMenuAt] = useState<{ x: number; y: number } | null>(null);
  // F16: a hand-over with no open session opens the account, and says so.
  const primary = primaryWords(notice, actions.canHandOver(notice));
  const second = secondOf(notice);
  const meta = needMeta(notice);
  // AJ-E3816: a watch's alert leads back to its watch.
  const watchId = onEditWatch ? watchIdOfNotice(notice) : null;
  const pick = (run: () => void) => () => {
    setMenuAt(null);
    run();
  };
  if (!notice.needs) {
    return (
      <li className="flex gap-2.5 border-t border-hairline/50 px-3.5 py-2.5" data-testid="notice-earlier" data-kind={notice.kind}>
        <NoticeMark notice={notice} />
        <div className="min-w-0 flex-1">
          <p className="flex flex-wrap items-center gap-2 text-body text-ink">
            {notice.unread && <span className="sr-only">Unread: </span>}
            {notice.title}
            {notice.kind === "update" && notice.facts.channel && <ChannelChip channel={notice.facts.channel} />}
          </p>
          <p className="flex flex-wrap items-center gap-x-1.5 text-label text-muted">
            <span>{happenedAt(notice.created_ms, now)}</span>
            {earlierLine(notice, now) && <span>· {earlierLine(notice, now)}</span>}
            {primary && (
              <>
                <span aria-hidden="true">·</span>
                <button type="button" onClick={() => actions.primary(notice)} className="rounded font-medium text-accent-hi underline-offset-2 hover:underline focus-visible:ring-1 focus-visible:ring-accent/60">
                  {primary}
                  <span className="sr-only"> — {notice.title}</span>
                </button>
              </>
            )}
            {watchId && (
              <>
                <span aria-hidden="true">·</span>
                <button type="button" onClick={() => onEditWatch?.(watchId)} className="rounded font-medium text-accent-hi underline-offset-2 hover:underline focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="notice-edit-watch">
                  {DOORS.editWatch}
                  <span className="sr-only"> — {notice.title}</span>
                </button>
              </>
            )}
          </p>
        </div>
        {notice.unread && <span aria-hidden="true" className="mt-2 size-2 shrink-0 rounded-full bg-accent" />}
      </li>
    );
  }
  return (
    <li className={"flex gap-2.5 border-t border-hairline/50 px-3.5 py-2.5 " + (notice.snoozed ? "opacity-70" : "")} data-testid="notice-need" data-kind={notice.kind}>
      <span aria-hidden="true" className={"mt-3 size-2 shrink-0 rounded-full " + (notice.unread ? "bg-accent" : "bg-transparent")} />
      <NoticeMark notice={notice} />
      <div className="min-w-0 flex-1">
        <p className="text-body font-semibold text-ink">
          {notice.unread && <span className="sr-only">Unread: </span>}
          {notice.title}
        </p>
        <p className="text-meta text-ink-2">{needLine(notice, now, actions.quietSince(notice))}</p>
        {meta && <p className="truncate text-label text-muted">{meta}</p>}
        <div className="mt-2 flex flex-wrap items-center gap-1.5">
          {primary && (
            <Button size="sm" variant={lead ? "primary" : "secondary"} onClick={() => actions.primary(notice)} data-testid="notice-primary">
              {primary}
              <span className="sr-only"> — {notice.title}</span>
            </Button>
          )}
          {watchId && (
            <Button size="sm" variant="ghost" onClick={() => onEditWatch?.(watchId)} data-testid="notice-edit-watch">
              {DOORS.editWatch}
              <span className="sr-only"> — {notice.title}</span>
            </Button>
          )}
          {second && (
            <Button size="sm" variant={notice.kind === "quota" ? "secondary" : "ghost"} onClick={() => actions.second(notice, second.id)} data-testid="notice-second">
              {second.label}
              <span className="sr-only"> — {notice.title}</span>
            </Button>
          )}
          <Button size="sm" variant="ghost" aria-label={`More for ${notice.title}`} aria-haspopup="menu" aria-expanded={menuAt !== null} onClick={(event: MouseEvent<HTMLButtonElement>) => setMenuAt(menuPoint(event))} data-testid="notice-more">
            ⋯
          </Button>
        </div>
      </div>
      {menuAt && (
        <RowMenu heading={notice.title} ariaLabel={`More for ${notice.title}`} at={menuAt} onClose={() => setMenuAt(null)}>
          {notice.snoozed && (
            <MenuItem onClick={pick(() => actions.wake(notice))} testId="notice-wake">
              <Line icon={IconSnooze} label="Back into Needs you now" />
            </MenuItem>
          )}
          <MenuItem onClick={pick(() => actions.snooze(notice, "hour"))} testId="notice-snooze-hour">
            <Line icon={IconSnooze} label="Snooze 1 h" />
          </MenuItem>
          <MenuItem onClick={pick(() => actions.snooze(notice, "tomorrow"))} testId="notice-snooze-tomorrow">
            <Line icon={IconSnooze} label="Snooze until tomorrow" />
          </MenuItem>
          <MenuSeparator />
          <MenuItem onClick={pick(() => actions.mute(notice, "project"))} disabled={!notice.project_id} title={notice.project_id ? undefined : "It belongs to no project"} testId="notice-mute-project">
            <Line icon={IconMute} label="Mute this project" />
          </MenuItem>
          {notice.target.pool_id && (
            <MenuItem onClick={pick(() => actions.mute(notice, "pool"))} testId="notice-mute-pool">
              <Line icon={IconMute} label="Mute this pool" />
            </MenuItem>
          )}
          <MenuItem onClick={pick(() => actions.mute(notice, "kind"))} testId="notice-mute-kind">
            <Line icon={IconMute} label="Mute this kind" />
          </MenuItem>
        </RowMenu>
      )}
    </li>
  );
}
