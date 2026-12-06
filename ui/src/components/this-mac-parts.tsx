/**
 * E14 — This Mac's shared parts: the Mac's state in words and a process
 * tree's row (the memory meter is in this-mac-memory.tsx). Home's panel (a summary) and the This
 * Mac page (AJ-E1528, the detail) draw them the same way (D-25).
 */
import type { JSX } from "react";
import { ToolMark } from "./ToolMark";
import { useItemMenu } from "./ItemMenu";
import { Disclosure } from "./controls";
import { bytesWords, machineStatus, reasonSentence, type ThisMacInfo, type ToolTreeInfo } from "../lib/machine";

/** Why a tree measured from outside shows "about": its helpers share
 * memory, and the sum counts that once per helper. */
const ESTIMATE_WORDS =
  "An estimate: the sum of each helper's memory, so memory they share is counted more than once";

/** What "in use" counts, in words (the backend's `memory_basis`). */
export function memoryBasisWords(basis: string | null): string {
  return basis === "app_wired_compressed"
    ? "app memory, wired and compressed — close to Activity Monitor's Memory Used"
    : basis === "total_minus_available"
      ? "everything the system doesn't list as available"
      : "not measured";
}

/** An app's tree in words: the backend's, from its adapter ("Claude
 * app", "ChatGPT (Codex)", "codex in a terminal"). */
export function observedWords(tree: ToolTreeInfo): string {
  return tree.label ?? "An AI tool";
}

/** "CPU 12%" (of one core, as Activity Monitor counts it) or "CPU —". */
export function cpuWords(cpu: number | null): string {
  return cpu === null ? "CPU —" : `CPU ${Math.round(cpu)}%`;
}

export function TreeRow({
  tree,
  nameOf,
  onOpenSession,
  loud = false,
}: {
  tree: ToolTreeInfo;
  nameOf: (sessionId: string) => string;
  onOpenSession: (id: string) => void;
  /** AJ-E3610 (D-117, loud once): the heavy figure in amber, L2, only
   * where the page names what works the Mac hard; in its tool's group
   * the same figure stays in ink. */
  loud?: boolean;
}): JSX.Element {
  // A session (a CLI app's, in any terminal) has its page; a desktop
  // app's sessions share its process, so its tree is the app's windows.
  const session = tree.session_id !== null;
  // A session This Mac names (one in the user's terminal; another app's,
  // AJ-E2407) carries its own name.
  const title = tree.title ?? (session ? nameOf(tree.session_id!) : observedWords(tree));
  const detail = tree.account_label ?? "";
  const numbers = (
    <span className="ml-auto flex shrink-0 flex-col items-end gap-0.5 tabular-nums">
      <span
        className={`text-body ${tree.heavy_note && loud ? "font-semibold text-warning" : "text-ink"}`}
        title={tree.memory_estimate ? ESTIMATE_WORDS : undefined}
        data-level={tree.heavy_note && loud ? 2 : undefined}
      >
        {tree.memory_estimate ? `about ${bytesWords(tree.rss_bytes)}` : bytesWords(tree.rss_bytes)}
      </span>
      <span className="text-meta text-muted" title="As Activity Monitor counts it: 100% is one core busy">
        {cpuWords(tree.cpu_pct)}
      </span>
    </span>
  );
  const body = (
    <>
      <span className="flex min-w-0 flex-1 basis-28 flex-col gap-0.5">
        <span className="flex min-w-0 items-center gap-1.5 text-body text-ink">
          {tree.tool && <ToolMark tool={tree.tool} size={14} className="text-muted" />}
          <span className="truncate">{title}</span>
          {tree.heavy_note && <span className="sr-only"> — heavy: {tree.heavy_note}</span>}
        </span>
        {detail && <span className="truncate text-meta text-muted">{detail}</span>}
      </span>
      {numbers}
    </>
  );
  // AJ-E1537: right-click, ⋯ or Shift+F10 — go to the session; an app's
  // windows have no page of their own.
  const menu = useItemMenu("this-mac", tree, title, { openSessionById: onOpenSession });
  return (
    <li className="group relative" data-testid="this-mac-tree" data-ours={session ? "true" : "false"} {...menu.triggerProps}>
      {session ? (
        <button type="button" className="-mx-2 flex w-[calc(100%+1rem)] flex-wrap items-center gap-x-3 gap-y-1 rounded-lg px-2 py-2 text-left hover:bg-surface-2" onClick={() => onOpenSession(tree.session_id!)}>
          {body}
        </button>
      ) : (
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1 py-2">{body}</div>
      )}
      {/* An app's windows: no session to act on, so no controls. */}
      {session && menu.button({ label: `Actions for ${title}`, className: "absolute -left-6 top-1/2 -translate-y-1/2" })}
      {menu.element}
    </li>
  );
}


/** The Mac's state in words, with its glyph, and why (when not calm). */
export function MachineState({ info, reasonsShown = 2 }: { info: ThisMacInfo; reasonsShown?: number }): JSX.Element | null {
  const level = machineStatus(info);
  if (!level) return null;
  const calm = level.calm;
  // "Nothing running" only once the running tools are known.
  const nothing = info.scanned && info.tools.count === 0;
  const reasons = info.machine.summary.reasons.slice(0, reasonsShown).map((reason) => reason.words);
  return (
    <div className="flex flex-col gap-0.5" role="status" data-testid="this-mac-level" data-level={level.attention}>
          {/* D-117 (AJ-E3610): calm is a faint, still dot; L2 and L3 their
              glyph in amber or red, the words in ink (the page's header
              says the level in its colour, once). */}
          <span className="flex items-center gap-2 text-section font-semibold text-ink">
            <span aria-hidden="true" className={`text-label ${calm ? "text-faint" : level.tone}`}>{level.glyph}</span>
            {nothing && calm ? "Nothing running — your Mac has room" : level.words}
          </span>
          {!calm && reasons.length > 0 && (
            <span className="text-body text-muted" data-testid="this-mac-reasons">
              {reasonSentence(reasons)}
            </span>
          )}
          {/* D1: calm beside busy figures, one short line says what room
              counts; when it turns tight is one press away (calm stays
              short). Both the backend's words, from its thresholds. */}
          {calm && info.machine.summary.counts && (
            <span className="text-meta text-ink-2" data-testid="this-mac-room-means">
              {info.machine.summary.counts}
            </span>
          )}
          {calm && info.machine.summary.measures && (
            <Disclosure summary="When does it turn tight?" testId="this-mac-room-when">
              <p className="mt-1 max-w-prose text-meta text-ink-2">{info.machine.summary.measures}</p>
            </Disclosure>
          )}
        </div>

  );
}

/** AJ-E1509 Req.5: whether AI Juggler keeps the Mac awake for the
 * sessions working now, and why not when it doesn't — with the setting a
 * click away. Said only while sessions work. */
export function AwakeLine({ info }: { info: ThisMacInfo }): JSX.Element | null {
  const { working, kept_awake: kept, on_battery: battery } = info.awake;
  if (working === 0) return null;
  // Every working session counts, in a desktop app or a terminal.
  const sessions = working === 1 ? "1 session works" : `${working} sessions work`;
  const words = kept
    ? `Kept awake while ${sessions}`
    : battery
      ? `On battery, so not kept awake while ${sessions}`
      : `Not kept awake while ${sessions} (off in Settings)`;
  return (
    <p className="flex items-start gap-2 text-meta text-ink-2" data-testid="this-mac-awake" data-kept={kept ? "true" : "false"}>
      <span aria-hidden="true" className={`mt-1.5 size-2 shrink-0 rounded-full ${kept ? "bg-live" : "bg-faint"}`} />
      {/* The dot beside the words, never on a line of its own. */}
      <span>
        {words}{" "}
        <button
          type="button"
          className="text-ink underline underline-offset-2 hover:no-underline focus-visible:ring-1 focus-visible:ring-accent/60"
          onClick={() => window.dispatchEvent(new CustomEvent("aij:open-settings", { detail: { section: "sessions" } }))}
          data-testid="this-mac-awake-settings"
        >
          Change{" "}
          <span className="sr-only">when the Mac is kept awake</span>
        </button>
      </span>
    </p>
  );
}

/** AJ-E1509: AI Juggler itself — its own memory with its crash
 * watchdog's (a process of AI Juggler, never a stray one), and whether it
 * opens at login. */
export function OwnLine({ info }: { info: ThisMacInfo }): JSX.Element {
  const { rss_bytes: bytes, watchdog, opens_at_login: atLogin } = info.own;
  const parts = [
    `AI Juggler itself: ${bytesWords(bytes)}`,
    watchdog ? "with its crash watchdog" : null,
    atLogin ? "opens at login" : null,
  ].filter(Boolean);
  return (
    <p className="text-meta text-ink-2" data-testid="this-mac-own">
      {parts.join(" · ")}
    </p>
  );
}
