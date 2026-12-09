/**
 * AJ-E1528 — the This Mac page: what Home's panel summarises, in full.
 * The Mac's state in words and meters; what's using it, grouped by tool
 * and then by session (a CLI app's, in any terminal: each its own row,
 * with its page) or by window (a desktop app's sessions share its
 * process: one entry per app); what's working it hard, with links; and
 * recent alerts and advice. From the read model Home already has
 * (`ThisMacContext`): nothing new is measured. The same rows, meters and
 * type as Home's panel, detail behind each tool's disclosure (D-25).
 *
 * Readability (the maintainer's bar): title 22 px, section titles 15 px
 * semibold in ink, body 14 px, meta 13 px, nothing under 12 px; secondary
 * words in ink at 80 % (7:1 or better); figures in tabular numbers; the
 * Mac's figures as cards sized to their content, in a grid.
 */
import { Page } from "../components/Page";
import { useContext, useState, type JSX, type ReactNode } from "react";
import { Button } from "../components/primitives";
import { ToolMark } from "../components/ToolMark";
import { AwakeLine, MachineState, OwnLine, TreeRow, cpuWords } from "../components/this-mac-parts";
import { MemoryMeter, OtherAppsGroup, ROW_FOLD } from "../components/this-mac-memory";
import { OutsizedList } from "../components/this-mac-outsized";
import { Disclosure } from "../components/controls";
import { RowPlaceholders } from "../components/Placeholder";
import { LoadingState } from "../components/LoadingState";
import { useReadState } from "../lib/loading";
import { thisMac } from "../lib/ipc/this-mac";
import { alertNextStep, alertSubject, bytesWords, reasonLevel, ThisMacContext, type ThisMacInfo, type ToolTreeInfo } from "../lib/machine";
import type { ToolGroupInfo } from "../types/generated/ToolGroupInfo";

/** A group's trees, as the backend grouped them: the sessions of that
 * tool (`ours`: each tree a session, in any terminal), or an app's
 * windows. */
export function treesOf(group: ToolGroupInfo, info: ThisMacInfo): ToolTreeInfo[] {
  return [...info.top, ...info.others].filter((tree) => (tree.session_id !== null) === group.ours && tree.group === group.tool);
}

/** A section: its title, and its content in one card — or, with `bare`,
 * as given (a grid of cards). */
function Section({ id, title, bare = false, children }: { id: string; title: string; bare?: boolean; children: ReactNode }): JSX.Element {
  return (
    <section aria-labelledby={`${id}-title`} className="flex flex-col gap-3" data-testid={id}>
      <h2 id={`${id}-title`} className="text-section font-semibold text-ink">
        {title}
      </h2>
      {bare ? children : <div className="flex flex-col gap-3 rounded-xl border border-frame bg-surface px-4 py-3.5">{children}</div>}
    </section>
  );
}

/** An alert's "See what's using it": the page's own list, its heading
 * focused so the keyboard lands there too. */
function seeWhatsUsingIt(): void {
  const heading = document.getElementById("this-mac-using-title");
  heading?.scrollIntoView?.({ block: "start", behavior: "smooth" });
  if (heading) {
    heading.tabIndex = -1;
    heading.focus({ preventScroll: true });
  }
}

/** One of the Mac's figures as a card: its name, then its content. */
function Card({ title, testId, className = "", children }: { title: string; testId?: string; className?: string; children: ReactNode }): JSX.Element {
  return (
    <div className={`flex flex-col gap-2.5 rounded-xl border border-frame bg-surface px-4 py-3.5 ${className}`} data-testid={testId}>
      <h3 className="text-body font-semibold text-ink">{title}</h3>
      {children}
    </div>
  );
}

/** A big figure and what it is of: "93%" "of all 30 cores". */
function Figure({ value, of }: { value: string; of: string }): JSX.Element {
  return (
    <p className="flex flex-wrap items-baseline gap-x-1.5 text-body tabular-nums text-ink-2">
      <span className="text-title font-semibold text-ink">{value}</span> <span>{of}</span>
    </p>
  );
}

/** A gauge's fill at each level: neutral until its own reason crosses a
 * threshold, then that level's strong step (a bar, never a fill behind
 * words: PAT-COLOR-2). */
const GAUGE_FILL: Record<0 | 2 | 3, string> = { 0: "bg-faint", 2: "bg-warning-strong", 3: "bg-danger-strong" };

/** A plain gauge: how full, out of 100; `level`, what its own reason
 * puts the Mac at (AJ-E3610, D-117: gauges are neutral until then). */
function Gauge({ pct, label, level = 0 }: { pct: number; label: string; level?: 0 | 2 | 3 }): JSX.Element {
  const value = Math.max(0, Math.min(100, pct));
  return (
    <div className="h-3 overflow-hidden rounded-full bg-surface-3" role="meter" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(value)} aria-label={label} data-gauge-level={level}>
      <div className={`h-full rounded-full ${GAUGE_FILL[level]}`} style={{ width: `${value}%` }} />
    </div>
  );
}

function ToolGroup({
  group,
  info,
  nameOf,
  onOpenSession,
}: {
  group: ToolGroupInfo;
  info: ThisMacInfo;
  nameOf: (sessionId: string) => string;
  onOpenSession: (id: string) => void;
}): JSX.Element {
  const trees = treesOf(group, info);
  // An app's windows: its trees say which tool they are.
  const mark = group.ours ? group.tool : trees.find((tree) => tree.tool)?.tool;
  const memory = `${group.totals.memory_estimate ? "about " : ""}${bytesWords(group.totals.rss_bytes)}`;
  // A tool's sessions and another app's (AJ-E2407) are sessions; a desktop app's are its windows.
  const sessions = group.ours || trees.some((tree) => !!tree.title);
  return (
    <div data-testid="this-mac-group" data-ours={group.ours ? "true" : "false"}>
      {/* The app's disclosure (a button an accessibility press opens), as
          wide as the row: the figures sit at its end. */}
      <Disclosure
        open={group.ours}
        summaryClassName={ROW_FOLD}
        summary={
          <>
            <span className="flex min-w-0 flex-1 basis-40 items-center gap-2 text-body font-medium text-ink">
              {mark && <ToolMark tool={mark} size={14} className="text-muted" />}
              <span className="shrink-0">{group.label}</span>
              <span className="min-w-0 truncate text-meta font-normal text-muted">
                {trees.length === 1 ? "1" : trees.length} {sessions ? (trees.length === 1 ? "session" : "sessions") : trees.length === 1 ? "window" : "windows"}
              </span>
            </span>
            <span className="ml-auto flex shrink-0 flex-col items-end gap-0.5 tabular-nums">
              <span className="text-body text-ink">{memory}</span>
              <span className="text-meta text-muted" title="As Activity Monitor counts it: 100% is one core busy">
                {cpuWords(group.cpu_one_core_pct)}
              </span>
            </span>
          </>
        }
      >
        {trees.length > 0 && (
          <ul className="mb-2 ml-[22px] flex flex-col" aria-label={group.label}>
            {trees.map((tree) => (
              <TreeRow key={tree.root_pid !== null ? `pid-${tree.root_pid}` : (tree.session_id ?? `${tree.place}-${tree.rss_bytes}`)} tree={tree} nameOf={nameOf} onOpenSession={onOpenSession} />
            ))}
          </ul>
        )}
      </Disclosure>
    </div>
  );
}

type OverviewProps = {
  /** A session's name on screen (its place: branch, else folder). */
  nameOf: (sessionId: string) => string;
  onOpenSession: (id: string) => void;
  onOpenCleanup?: () => void;
};

/** What this page says it is, under its name. */
export const THIS_MAC_SUBTITLE = "What your AI tools use on this Mac, measured where they run. Nothing here is sent anywhere.";

export function ThisMacScreen(props: OverviewProps): JSX.Element {
  return (
    <Page title="This Mac" subtitle={THIS_MAC_SUBTITLE} testId="this-mac-page" headingLevel={1}>
      <ThisMacOverview {...props} />
    </Page>
  );
}

/** AJ-E3104: the This Mac page's Overview: its state, its figures, what's
 * using it, what's working it hard, alerts and leftovers. */
/** AJ-E1552: the app's reading of this Mac, or this page's own after a
 * Retry: a measurement (or a look for running tools) that never comes is
 * an error with Retry, not a skeleton for ever (`round` restarts its
 * clock). */
function useThisMacRead() {
  const given = useContext(ThisMacContext);
  const [own, setOwn] = useState<ThisMacInfo | null>(null);
  const [failed, setFailed] = useState<unknown>(undefined);
  const [round, setRound] = useState(0);
  const info = given?.machine.sampled || !own?.machine.sampled ? given : own;
  const measured = useReadState(info?.machine.sampled ? info : null, "this computer's measurements", { error: failed, round, isEmpty: () => false });
  const tools = useReadState(info && (info.scanned || info.by_tool.length > 0) ? info.by_tool : null, "the AI tools running on this computer", { error: failed, round });
  const retry = () => {
    setFailed(undefined);
    setRound((n) => n + 1);
    void thisMac().then(setOwn, setFailed);
  };
  return { info, measured, tools, retry };
}

export function ThisMacOverview({ nameOf, onOpenSession, onOpenCleanup }: OverviewProps): JSX.Element {
  const { info, measured, tools, retry } = useThisMacRead();
  const machine = info?.machine;
  // A session This Mac names itself (a CLI app's in the user's terminal)
  // goes by that name; the rest by the window's.
  const named = (id: string) => [...(info?.top ?? []), ...(info?.others ?? []), ...(info?.heavy ?? [])].find((tree) => tree.session_id === id)?.title ?? nameOf(id);
  return (
    <>
      {/* 0.4.7 walk V2: a reading from before the first sample drew an
          empty Memory card and "Not measured yet": until the Mac is
          measured, the page says it's measuring. */}
      {!info || !machine || !machine.sampled ? (
        <LoadingState
          state={measured.state}
          slow={measured.slow}
          what="this computer's measurements"
          skeleton={
            <div data-testid="this-mac-loading">
              <RowPlaceholders shape="home" rows={4} label="Measuring this Mac" />
            </div>
          }
          empty={null}
          onRetry={retry}
        >
          {null}
        </LoadingState>
      ) : (
        // Two columns on a wide window: the Mac's figures, and what's
        // using it (the shared page frame, 0.1.5).
        <div className="grid items-start gap-x-8 gap-y-8 xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
          <div className="flex min-w-0 flex-col gap-8">
          <Section id="this-mac-state" title="Now" bare>
            <MachineState info={info} reasonsShown={machine.summary.reasons.length} />
            {/* The Mac's figures as cards sized to their content: memory,
                the tallest, beside the processor, swap and AI Juggler. */}
            <div className="grid items-start gap-3 md:grid-cols-2" data-testid="this-mac-figures">
              <Card title="Memory" testId="this-mac-memory-card" className="md:col-span-2">
                <MemoryMeter info={info} more />
              </Card>
              <Card title="Processor" testId="this-mac-cpu">
                {machine.cpu_pct === null ? (
                  <p className="text-body text-ink-2">Not measured yet</p>
                ) : (
                  <>
                    <Figure value={`${Math.round(machine.cpu_pct)}%`} of={`of all ${machine.cores} cores`} />
                    <Gauge pct={machine.cpu_pct} label={`Processor: ${Math.round(machine.cpu_pct)}% of all ${machine.cores} cores`} level={reasonLevel(info, ["cpu"])} />
                  </>
                )}
                {info.tools.count > 0 && (
                  <p className="text-meta tabular-nums text-ink-2">
                    AI tools: {info.tools.cpu_pct === null ? "not measured yet" : `${Math.round(info.tools.cpu_pct)}% of all cores`}
                  </p>
                )}
              </Card>
              {machine.swap_total > 0 && (
                <Card title="Swap" testId="this-mac-swap">
                  <Figure value={bytesWords(machine.swap_used)} of={`of ${bytesWords(machine.swap_total)} moved to disk`} />
                  <Gauge pct={(machine.swap_used / machine.swap_total) * 100} label={`Swap: ${bytesWords(machine.swap_used)} of ${bytesWords(machine.swap_total)} moved to disk`} level={reasonLevel(info, ["swap"])} />
                  {/* D1 (0.4.8): a nearly full swap beside "Plenty of room"
                      says why it doesn't count yet, in the backend's words
                      from the rule it uses. */}
                  <p className="text-meta text-ink-2" data-testid="this-mac-swap-note">
                    {machine.swap_note ?? "Memory macOS moved to disk to make room. Reading it back is slow."}
                  </p>
                </Card>
              )}
              <Card title="AI Juggler" testId="this-mac-own-card">
                <OwnLine info={info} />
                <AwakeLine info={info} />
              </Card>
            </div>
          </Section>
          </div>

          <div className="flex min-w-0 flex-col gap-8">
          <Section id="this-mac-using" title="What's using it">
            {/* "None running" needs a look first (0.4.7 walk V2: said
                beside two running sessions before the first scan). */}
            {info.by_tool.length === 0 && (
              <LoadingState
                state={tools.state}
                slow={tools.slow}
                what="the AI tools running on this computer"
                skeleton={
                  <div data-testid="this-mac-tools-loading">
                    <RowPlaceholders shape="rail" rows={2} label="Looking for running AI tools" />
                  </div>
                }
                empty={
                  <p className="text-body text-ink-2" data-testid="this-mac-tools-empty">
                    No AI tools are running. Each one shows up here when it starts.
                  </p>
                }
                onRetry={retry}
              >
                {null}
              </LoadingState>
            )}
            <div className="flex flex-col">
              {info.by_tool.map((group) => (
                <ToolGroup key={`${group.ours ? "sessions" : "app"}-${group.tool}`} group={group} info={info} nameOf={named} onOpenSession={onOpenSession} />
              ))}
              {/* The 0.1.4 review: what else is using the memory, folded. */}
              <OtherAppsGroup info={info} />
            </div>
          </Section>

          {info.heavy.length > 0 && (
            <Section id="this-mac-heavy" title="Working your Mac hard">
              <ul className="flex flex-col">
                {info.heavy.map((tree) => (
                  <TreeRow key={tree.root_pid !== null ? `pid-${tree.root_pid}` : (tree.session_id ?? `${tree.place}-${tree.rss_bytes}`)} tree={tree} nameOf={named} onOpenSession={onOpenSession} loud />
                ))}
              </ul>
            </Section>
          )}

          {/* 0.5.6 finding 6: any one process over the size limits, whoever started it. */}
          {info.outsized.length > 0 && (
            <Section id="this-mac-outsized" title="Too big">
              <OutsizedList rows={info.outsized} total={info.outsized_total} onOpenCleanup={onOpenCleanup} />
            </Section>
          )}

          {(info.alerts.length > 0 || info.recommendations.length > 0) && (
            <Section id="this-mac-alerts" title="Alerts and advice">
              {info.alerts.length > 0 && (
                <ul className="flex flex-col gap-2" aria-label="Recent alerts">
                  {info.alerts.map((alert) => (
                    <li key={alert.key} className="flex flex-col gap-1" data-testid="this-mac-alert">
                      <span className="text-body font-medium text-ink">{alert.title}</span>
                      <span className="text-meta text-muted">{[alert.detail, alertSubject(alert, named)].filter(Boolean).join(". ")}</span>
                      {/* The 0.2 walk (F13): every alert says what to do. */}
                      <span className="text-meta text-ink" data-testid="this-mac-alert-next">{alertNextStep(alert, named)}.</span>
                      {alert.kind !== "disk" && (
                        <Button size="sm" variant="secondary" className="w-fit" onClick={() => seeWhatsUsingIt()} data-testid="this-mac-alert-using">
                          See what's using it
                        </Button>
                      )}
                    </li>
                  ))}
                </ul>
              )}
              {info.recommendations.length > 0 && (
                <ul className="flex flex-col gap-1 text-meta text-muted" aria-label="From your history" data-testid="this-mac-recommendations">
                  {info.recommendations.map((line) => (
                    <li key={line}>{line}.</li>
                  ))}
                </ul>
              )}
            </Section>
          )}

          {info.leftover_processes > 0 && (
            <Section id="this-mac-leftovers-page" title="Left behind">
              {/* A note (L1, D-117): processes left running cost memory and
                  stop nothing; one working the Mac hard is a heavy session
                  (L2) under "Working your Mac hard". */}
              <div className="flex flex-wrap items-center gap-x-3 gap-y-1.5" data-level={1}>
                <span className="min-w-0 flex-1 basis-40 text-body text-muted">
                  {info.leftover_processes === 1 ? "1 process" : `${info.leftover_processes} processes`} left running after
                  {info.leftover_processes === 1 ? " its" : " their"} session closed
                  {info.leftover_ports > 0 ? ` · ${info.leftover_ports === 1 ? "holding a port" : `holding ${info.leftover_ports} ports`}` : ""}
                </span>
                {onOpenCleanup && (
                  <Button size="sm" variant="secondary" onClick={onOpenCleanup}>
                    Clean up
                  </Button>
                )}
              </div>
            </Section>
          )}
          </div>
        </div>
      )}
    </>
  );
}
