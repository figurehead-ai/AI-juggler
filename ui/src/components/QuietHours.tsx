/**
 * AJ-E611, AJ-E3619 (D-126, the d126 `notif` mock): Settings ›
 * Notifications' quiet hours. A switch (on at once, TGL-1); while on, its
 * two hours, in the system's clock (0.5.2 G52), and a bar of the day with
 * the quiet stretch lit. The backend keeps whole hours, the same hour
 * twice meaning none: the switch writes that, and the pickers never offer
 * the other's hour, so a picker can't turn it off by surprise.
 */
import type { JSX } from "react";
import type { NotificationPrefsInfo } from "../types/generated/NotificationPrefsInfo";
import { Picker, RowList, ToggleRow, type ControlIcon } from "./controls";
import { Section } from "./Section";
import { clocksWhole, hourWords } from "../lib/time-words";

const HOURS = Array.from({ length: 24 }, (_, hour) => hour);
/** What the switch turns on when there were none. */
const NIGHT = { start: 22, end: 7 } as const;

const quietWords = (start: number, end: number) => clocksWhole(`Quiet from ${hourWords(start)} to ${hourWords(end)}: notifications and Bot reports wait.`);

/** The day as a bar, the quiet stretch lit (round midnight, two pieces). */
function DayBar({ start, end }: { start: number; end: number }): JSX.Element {
  const pieces = start < end ? [[start, end]] : [[start, 24], [0, end]];
  return (
    <span aria-hidden="true" className="relative h-2 min-w-[96px] flex-1 rounded-full bg-surface-3" data-testid="quiet-bar">
      {pieces.map(([from, to]) => (
        <span key={from} className="absolute inset-y-0 rounded-full bg-accent-fill" style={{ left: `${(from! / 24) * 100}%`, width: `${((to! - from!) / 24) * 100}%` }} />
      ))}
    </span>
  );
}

export function QuietHours({ prefs, save, icon }: { prefs: NotificationPrefsInfo; save: (next: NotificationPrefsInfo, done: string) => void; icon: ControlIcon }): JSX.Element {
  const on = prefs.quiet_start !== prefs.quiet_end;
  const hours = (except: number) => HOURS.filter((hour) => hour !== except).map((hour) => ({ value: String(hour), label: hourWords(hour) }));
  return (
    <Section title="Quiet hours" help="Notifications that still apply arrive together when they end">
      <div data-testid="quiet-hours" data-settings-row>
        <RowList>
          <ToggleRow
            icon={icon}
            title="Hold notifications at night"
            help={
              on
                ? "Notifications are held and arrive together when quiet hours end, if they still apply. No Bot report is written until then. A watch set to come even in quiet hours still does."
                : "No quiet hours: Bot reports and notifications come any time."
            }
            checked={on}
            onChange={(next) =>
              next
                ? save({ ...prefs, quiet_start: NIGHT.start, quiet_end: NIGHT.end }, quietWords(NIGHT.start, NIGHT.end))
                : save({ ...prefs, quiet_end: prefs.quiet_start }, "No quiet hours: notifications and Bot reports can come any time.")
            }
            testId="quiet-on"
          />
          {on && (
            <div className="flex min-w-0 flex-wrap items-center gap-2 pb-2.5 pl-[54px] pr-3 text-body text-ink-2" data-testid="quiet-span">
              <span className="text-muted">From</span>
              <Picker choice
                size="sm"
                ariaLabel="Quiet hours from"
                value={String(prefs.quiet_start)}
                onChange={(value) => {
                  const start = Number.parseInt(value, 10);
                  save({ ...prefs, quiet_start: start }, quietWords(start, prefs.quiet_end));
                }}
                testId="quiet-start"
                options={hours(prefs.quiet_end)}
              />
              <span className="text-muted">to</span>
              <Picker choice
                size="sm"
                ariaLabel="Quiet hours to"
                value={String(prefs.quiet_end)}
                onChange={(value) => {
                  const end = Number.parseInt(value, 10);
                  save({ ...prefs, quiet_end: end }, quietWords(prefs.quiet_start, end));
                }}
                testId="quiet-end"
                options={hours(prefs.quiet_start)}
              />
              <DayBar start={prefs.quiet_start} end={prefs.quiet_end} />
            </div>
          )}
        </RowList>
      </div>
    </Section>
  );
}
