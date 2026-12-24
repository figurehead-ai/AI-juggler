/**
 * AJ-E2108 — a session page's header parts: its app's icon with the
 * profile's badge cut into its corner (the row anatomy's mark, larger),
 * the chips (its state, its Account menu), where it runs, and Go to it.
 * One set for every kind of session.
 */
import { useEffect, useRef, type JSX } from "react";
import { Button } from "../../components/primitives";
import type { AttentionLevel } from "../../lib/attention";
import type { HeadLevel } from "./head-level";
import { ProfileBadge, markPlace } from "../../components/PlaceMarks";
import { AppIconTile } from "../../components/AppIcon";
import { IconGoTo } from "../../components/icons-actions";
import { ToolMark } from "../../components/ToolMark";
import { ago, agoWords, pastDay, pastWhen } from "../../lib/time-words";
import { parkedWords } from "../../lib/parked";
import { useGiveWay } from "../../components/use-give-way";
import type { SubscriptionInfo } from "../../lib/subscriptions";
import { AccountMenu, sessionAppMark } from "./AccountMenu";
import { appWords, INACTIVE_WHERE, type SessionModel } from "./model";

/** The app's icon in the header: the one place to swap in the app's
 * real icon (read from the Mac at run time) when it comes. Until then
 * the app's mark from the place registry, or, not open in any app now,
 * its tool's own mark (never "An app"). */
export function SessionAppIcon({ model, size = 48 }: { model: SessionModel; size?: number }): JSX.Element {
  if (model.places.length === 0 && model.sessionId === null) {
    return (
      // D-117 (PAT-SURF-1): its tile is its fill, no outline; `.app-tone`
      // marks it as the App's (full colour, PAT-COLOR-4).
      <span className="app-tone inline-flex items-center justify-center rounded-[28%] bg-surface-3 text-ink" style={{ width: size, height: size }} data-testid="session-app-icon">
        <ToolMark tool={model.tool} size={Math.round(size / 2)} />
      </span>
    );
  }
  return (
    <span className="app-tone inline-flex" data-testid="session-app-icon">
      {(() => {
        const place = markPlace(model.places[0], model.sessionId !== null, model.tool, model.profileLabel);
        return <AppIconTile appId={place.appId} appPid={place.appPid} name={place.app} size={size} />;
      })()}
    </span>
  );
}

/** The header's mark: one app icon, the App's badge (its one colour, the
 * rail's) beside it, never over it. Decorative: the chips name both in
 * words. */
export function SessionMark({ model }: { model: SessionModel }): JSX.Element {
  const place = model.places[0];
  const name = place?.profile ?? place?.instance ?? model.profileLabel;
  return (
    // A flex box, not inline: on a line it took the line's descender too
    // (54 px for a 48 px icon), and a folded header sat 7 px low (0.3.4).
    <span aria-hidden="true" className="flex shrink-0 items-end gap-1.5" data-testid="session-mark">
      <SessionAppIcon model={model} />
      {name && (
        <span data-testid="session-mark-profile" title={name} className="-mb-0.5">
          <ProfileBadge app={sessionAppMark(model)} name={name} size={18} />
        </span>
      )}
    </span>
  );
}

/** Where it runs, in words: "Running in the Claude app · viewed 2 min
 * ago", never "in front" (D-37: the app's own record, said as such). */
export function whereWords(model: SessionModel, now: number): string {
  if (model.inactive) return INACTIVE_WHERE;
  if (model.opening) return `Starting in ${model.opening}…`;
  if (!model.live) {
    return model.state.since !== null ? `Last active ${agoWords(model.state.since, now)}` : "Not open now";
  }
  const place = model.places[0];
  const app = appWords(place, model.tool);
  const where = app ? `Running in ${app}` : model.sessionId ? "Running in AI Juggler" : "Running";
  const more = model.places.length > 1 ? ` (and ${model.places.length - 1} more)` : "";
  return model.viewedMs !== null ? `${where}${more} · viewed ${agoWords(model.viewedMs, now)}` : `${where}${more}`;
}

/** AJ-E3611 (D-117): its level as its rail row reads it (`head-level`);
 * where the caller has no row to read, from the chip's tone. */
function levelOf(model: SessionModel, head: HeadLevel | undefined): HeadLevel {
  if (head) return head;
  const tone = model.state.tone;
  const level: AttentionLevel = tone === "danger" ? 3 : tone === "warning" ? 2 : tone === "accent" ? 1 : 0;
  return { level, probably: /^Probably/.test(model.state.words) };
}

/** The state's words at its level: amber or red only at L2 and L3, the
 * level's one loud copy in the head; calm ink otherwise. */
const WORDS_AT: Record<AttentionLevel, string> = { 0: "font-medium text-ink-2", 1: "font-medium text-ink-2", 2: "font-semibold text-warning", 3: "font-semibold text-danger" };

/** Its mark, before the words (the rail's grammar, one size up): L3 the
 * red ✕, L2 the amber dot (a ring when worked out), L1 a quiet ✓; at L0
 * a still teal dot while it works, a faint one while it's open and idle,
 * none once it ended. Decoration: the words say it. */
function StateMark({ model, level, probably }: { model: SessionModel; level: AttentionLevel; probably: boolean }): JSX.Element | null {
  if (level >= 2) return <span aria-hidden="true" className="level-mark" data-level={level} data-probably={probably ? "true" : undefined} data-testid="session-state-mark" />;
  if (level === 1)
    return (
      <span aria-hidden="true" className="text-label leading-none text-success" data-testid="session-state-mark">
        ✓
      </span>
    );
  if (!model.live) return null;
  return <span aria-hidden="true" className={"size-1.5 shrink-0 rounded-full " + (model.state.working || model.state.tone === "live" ? "bg-live" : "bg-faint")} data-testid="session-state-mark" />;
}

/**
 * The header's chips (0.3 polish: two, where there were four or five
 * saying the profile twice and the place three times): its state, and
 * its Account menu (the profile's badge and name; the account, profile
 * and folder inside, and the door to the profile's page). Where it runs
 * is on the facts line under them (`SessionWhere`), Go to it beside.
 */
export function SessionChips({ model, account, now, head }: { model: SessionModel; account: SubscriptionInfo | undefined; now: number; head?: HeadLevel }): JSX.Element {
  // AJ-E3611: its level from its rail row's rule; the state is said once, here.
  const { level, probably } = levelOf(model, head);
  const since = model.live && model.state.since !== null ? ` · ${ago(model.state.since, now)}` : "";
  // One of AI Juggler's that ended: when, in the chip ("Ended 02:03"),
  // the one place the page says it (the 0.4 review, 46); with its day
  // once it isn't today's ("Finished Thu 4:22 PM", P3).
  const endedAt = !model.live && !model.opening && !model.inactive && model.sessionId !== null && !model.state.asks && model.state.tone !== "accent" ? model.state.since : null;
  // D-100 (0.4.4): where the row is short, the time gives way first, to
  // its day ("yesterday"), then the App's tool word, then the time, then
  // why it ended; the App's name last (it was cut to "· W" at 1280 px).
  // What's left out stays read, and on hover.
  const state = useRef<HTMLSpanElement | null>(null);
  useGiveWay(state);
  const ended = endedAt === null ? null : pastWhen(endedAt, now);
  const day = endedAt === null ? null : pastDay(endedAt, now);
  const shorter = day !== ended;
  // AJ-E2312 1: parked, its rail row's words ("Parked · ready" past its
  // reset), never "Limit reached".
  const words = (model.parked ? parkedWords(model.parked, now)?.chip : null) ?? model.state.words;
  return (
    <>
      <span
        ref={state}
        data-testid="session-state-chip"
        data-tone={model.state.tone}
        data-level={level}
        title={ended === null ? model.still?.hint : `${words} ${ended}`}
        // D-117: a neutral tag (no tint, no edge but under Increase
        // Contrast); the level is its mark and its words' colour.
        className={"inline-flex shrink-0 items-center gap-1.5 whitespace-nowrap rounded-full border border-frame bg-surface-2 px-2.5 py-0.5 text-meta leading-5 " + WORDS_AT[level]}
      >
        <StateMark model={model} level={level} probably={probably} />
        <span>
          {words}
          {model.state.asks || model.state.tone === "accent" ? since : null}
          {ended !== null && (
            // AJ-E3611: when, in calm ink: the level is the state's words.
            <span data-give-at={shorter ? 1 : 3} data-testid="session-ended-at" className="font-medium text-ink-2 data-gone:sr-only">
              {` ${ended}`}
            </span>
          )}
          {/* Its day alone, drawn, not read (the words above are). */}
          {ended !== null && shorter && (
            <span aria-hidden="true" data-give-from="1" data-give-at="3" data-day={` ${day}`} data-testid="session-ended-day" className="font-medium text-ink-2 before:content-[attr(data-day)] data-gone:hidden" />
          )}
        </span>
      </span>
      {/* 0.5.16: what it started that still runs, beside its state, never
          hidden behind "Done, review it" or "Idle". */}
      {model.still && (
        <span data-testid="session-still" data-give-at="4" className="min-w-0 truncate text-meta text-ink-2 data-gone:sr-only" title={model.still.hint}>
          {model.still.note}
        </span>
      )}
      {/* rc30: why it ended, beside how ("Ended with AI Juggler" read
          alone, its reason nowhere). */}
      {model.endedWhy && (
        <span data-testid="session-ended-why" data-give-at="4" className="min-w-0 truncate text-meta text-ink-2 data-gone:sr-only" title={model.endedWhy}>
          {model.endedWhy}
        </span>
      )}
      <AccountMenu model={model} account={account} />
    </>
  );
}

/** Where it runs, on the facts line: "Running in Terminal · viewed 2 min
 * ago", "Last active 3 h ago". */
export function SessionWhere({ model, now }: { model: SessionModel; now: number }): JSX.Element {
  const where = whereWords(model, now);
  return (
    <span className="min-w-0 truncate" title={where} data-testid="session-where">
      {where}
    </span>
  );
}

/** "Go to it ↵": the page's primary while it runs somewhere. Enter on the
 * page (not in a field or a terminal) does the same. `quiet` (AJ-E3611,
 * D-117 rule 3): while its question waits in the reply area, that card's
 * Go to it is the view's one filled button and this one steps down. */
export function GoToButton({ onGo, why, quiet = false }: { onGo: () => void; why: string | null; quiet?: boolean }): JSX.Element {
  useEffect(() => {
    if (why !== null) return;
    const onKey = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      const here = target === document.body || target?.closest?.("[data-testid='page-header']") !== null;
      if (event.key !== "Enter" || event.metaKey || event.altKey || event.ctrlKey || event.shiftKey || !here) return;
      if (target?.closest?.("button, a, input, textarea, select, [contenteditable='true']")) return;
      event.preventDefault();
      onGo();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onGo, why]);
  return (
    <Button size="md" variant={quiet ? "secondary" : "primary"} disabled={why !== null} title={why ?? "Go to it (↵)"} onClick={onGo} data-testid="session-go-to">
      Go to it
      <IconGoTo width={14} height={14} aria-hidden="true" />
      <kbd aria-hidden="true" className="font-sans text-label opacity-80">
        ↵
      </kbd>
    </Button>
  );
}
