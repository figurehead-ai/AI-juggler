/**
 * AJ-E1520 (0.3) — who works for a session, as one tree table: the session
 * itself (the main agent) at its root, then what is working now, then what
 * has finished, a row a day. Lines say who started whom, at every level:
 * its subagents, theirs, the sessions it started and those sessions' own
 * subagents. Columns: name (its kind as a tag), State (a glyph and a
 * word), Time, Tokens (with its children's; its own on hover), Model.
 *
 * The Processes tree's patterns (ProcessTree.tsx): a WAI-ARIA treegrid
 * (one row takes Tab; ↑ ↓ move, → opens or goes in, ← closes or goes up,
 * Home, End; Enter opens a subagent's page, a session's page, or folds a
 * day), rows of one height windowed (at most 60 in the page however many
 * there are), the next page read as the end comes near. A day folds
 * through the query (the backend leaves its rows out), and so do a
 * started session's finished subagents; a row with children folds here.
 */
import { useCallback, useEffect, useMemo, useRef, useState, type ComponentPropsWithoutRef, type JSX, type KeyboardEvent } from "react";
import { IconChevronRight } from "../../components/icons-controls";
import type { SubagentRowInfo } from "../../lib/ipc/subagents";
import { treeKey, windowRows } from "../../lib/tree-grid";
import { agoWords, dayWords } from "../../lib/time-words";
import { Elbows, factsOf, KindMark, KindTag, StateWords } from "./TreeParts";
import { foldKey, hasNested, treeRows, type RootRow, type Row } from "./tree-rows";
import { dayCounts, modelWords, timeWords, tokenWords } from "./words";

const ROW_HEIGHT = 44;

const COLUMN_NAMES = [["Who", ""], ["State", ""], ["Time", "text-right"], ["Tokens", "text-right"], ["Model", ""]] as const;
const COLUMNS = "grid-cols-[minmax(0,1fr)_10rem_5.5rem_4.5rem_6.5rem]";

export function SubagentTree({
  rows,
  root,
  label,
  now,
  onOpen,
  onGroup,
  hasMore,
  onNearEnd,
  height,
  keep,
}: {
  rows: readonly SubagentRowInfo[];
  /** The session everything hangs from (`null`: a project's, whose own
   * sessions are rows). */
  root: RootRow | null;
  label: string;
  now: number;
  /** A subagent's or a session's page. */
  onOpen: (row: SubagentRowInfo) => void;
  /** A day, or a started session's finished subagents, opened or folded. */
  onGroup: (key: string, open: boolean) => void;
  hasMore: boolean;
  onNearEnd: () => void;
  height: string;
  /** Where the list was scrolled (kept across a subagent's page). */
  keep: { current: number };
}): JSX.Element {
  const [folded, setFolded] = useState<Set<string>>(() => new Set());
  const shown = useMemo(() => treeRows(rows, folded, root), [rows, folded, root]);
  const scroller = useRef<HTMLDivElement | null>(null);
  const [scroll, setScroll] = useState({ top: keep.current, height: 600 });
  const [focus, setFocus] = useState(0);
  const at = Math.min(focus, Math.max(0, shown.length - 1));
  const [start, end] = windowRows(shown.length, ROW_HEIGHT, scroll.top, scroll.height);

  useEffect(() => {
    const element = scroller.current;
    if (!element) return;
    element.scrollTop = keep.current;
    const measure = () => setScroll({ top: element.scrollTop, height: element.clientHeight || 600 });
    measure();
    const observer = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(measure);
    observer?.observe(element);
    return () => observer?.disconnect();
  }, [keep]);

  useEffect(() => {
    if (hasMore && end >= shown.length - 20) onNearEnd();
  }, [end, shown.length, hasMore, onNearEnd]);

  const isOpen = useCallback((row: Row) => (row.section ? row.section.open : row.open === false ? hasNested(rows, row.key) && !folded.has(row.key) : !folded.has(row.key)), [folded, rows]);
  const toggle = (row: Row, open: boolean) => {
    if (row.section) return onGroup(row.section.key, open);
    // A started session's finished subagents are read when asked for.
    if (row.open !== null && (open ? !row.open && !hasNested(rows, row.key) : row.open)) return onGroup(foldKey(row), open);
    setFolded((now) => {
      const next = new Set(now);
      if (open) next.delete(row.key);
      else next.add(row.key);
      return next;
    });
  };
  const focusRow = (index: number) => {
    setFocus(index);
    const element = scroller.current;
    if (!element) return;
    const top = index * ROW_HEIGHT;
    if (top < element.scrollTop) element.scrollTop = top;
    else if (top + ROW_HEIGHT > element.scrollTop + element.clientHeight) element.scrollTop = top + ROW_HEIGHT - element.clientHeight;
    requestAnimationFrame(() => element.querySelector<HTMLElement>(`[data-row-index="${index}"]`)?.focus());
  };
  const onKey = (event: KeyboardEvent<HTMLDivElement>) => {
    const row = shown[at];
    if (!row) return;
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      if (row.section && row.has_children) toggle(row, !isOpen(row));
      else if (row.agent || row.session) onOpen(row);
      return;
    }
    const move = treeKey(shown, at, event.key, isOpen);
    if (!move) return;
    event.preventDefault();
    if ("to" in move) focusRow(move.to);
    else toggle(shown[move.at]!, move.toggle === "open");
  };

  return (
    <div className="@container flex min-h-0 flex-col overflow-hidden rounded-card border border-frame bg-surface" data-testid="subagent-tree">
      <div role="treegrid" aria-label={label} aria-rowcount={shown.length + 1} className="flex min-h-0 flex-col" onKeyDown={onKey}>
        <div role="row" aria-rowindex={1} className={`grid ${COLUMNS} items-center gap-3 border-b border-transparent bg-surface-2 px-3 py-2 text-meta font-medium text-muted`}>
          {COLUMN_NAMES.map(([name, side]) => (
            <div key={name} role="columnheader" className={side}>
              {name}
            </div>
          ))}
        </div>
        <div
          ref={scroller}
          className="relative min-h-[12rem] overflow-y-auto"
          style={{ maxHeight: height }}
          onScroll={(event) => {
            keep.current = event.currentTarget.scrollTop;
            setScroll({ top: event.currentTarget.scrollTop, height: event.currentTarget.clientHeight });
          }}
          data-testid="subagent-tree-scroll"
        >
          <div style={{ height: shown.length * ROW_HEIGHT }} className="relative">
            {shown.slice(start, end).map((row, offset) => {
              const index = start + offset;
              const common = {
                role: "row",
                "aria-rowindex": index + 2,
                "aria-level": row.depth + 1,
                "aria-expanded": row.has_children ? isOpen(row) : undefined,
                "aria-selected": index === at,
                tabIndex: index === at ? 0 : -1,
                "data-row-index": index,
                onFocus: () => setFocus(index),
                style: { top: index * ROW_HEIGHT, height: ROW_HEIGHT },
              } as const;
              if (row.root) return <MainRow key={row.key} root={row.root} common={common} />;
              if (row.section?.what === "day") return <DayRow key={row.key} row={row} now={now} common={common} onToggle={() => toggle(row, !row.section!.open)} />;
              if (row.section) return <HeadingRow key={row.key} row={row} common={common} />;
              return <WorkRow key={row.key} row={row} now={now} open={isOpen(row)} common={common} onOpen={() => onOpen(row)} onFold={() => toggle(row, !isOpen(row))} onFinished={row.open === false && hasNested(rows, row.key) ? () => onGroup(foldKey(row), true) : null} />;
            })}
          </div>
        </div>
      </div>
    </div>
  );
}

type Common = Record<string, unknown> & { style: { top: number; height: number } };

// AJ-E3611 (PAT-SURF-1): no row rules; the rows keep their height (a
// transparent edge) and hover or focus is their fill.
const ROW = "absolute inset-x-0 grid items-center gap-3 border-b border-transparent px-3 outline-none focus-visible:bg-accent-soft/40 focus-visible:ring-1 focus-visible:ring-inset focus-visible:ring-accent/60";

function Cell(props: ComponentPropsWithoutRef<"div">): JSX.Element {
  return <div role="gridcell" {...props} />;
}

/** A row a click opens; the keys are the table's own (`onKey`). */
function OpenRow({ quiet = false, ...rest }: ComponentPropsWithoutRef<"div"> & { quiet?: boolean }): JSX.Element {
  return <div {...rest} className={`${ROW} ${COLUMNS} cursor-pointer hover:bg-surface-2/50 ${quiet ? "opacity-60" : ""}`} />;
}

/** The session itself. */
function MainRow({ root, common }: { root: RootRow; common: Common }): JSX.Element {
  return (
    <div {...common} data-testid="tree-root" className={`${ROW} ${COLUMNS}`}>
      <Cell className="flex min-w-0 items-center gap-2">
        <KindMark kind="main" works={root.works} />
        <span className="min-w-0 truncate text-body font-semibold text-ink">This session</span>
        <KindTag kind="main" />
      </Cell>
      <Cell>
        <StateWords look={root.look} />
      </Cell>
    </div>
  );
}

const HEADINGS: Record<string, string> = { working: "Working now", waiting: "Waiting for you", paused: "Paused", finished: "Finished" };

/** A quiet heading, its count at the end. */
function HeadingRow({ row, common }: { row: Row; common: Common }): JSX.Element {
  const section = row.section!;
  return (
    <div {...common} data-testid="tree-heading" data-what={section.what} className={`${ROW} grid-cols-[minmax(0,1fr)_auto] items-end pb-1.5`}>
      <Cell aria-colspan={4} className="text-meta font-medium text-muted">
        {HEADINGS[section.what] ?? section.what}
      </Cell>
      <Cell className="text-meta tabular-nums text-muted" data-testid="tree-heading-count">
        {section.count.toLocaleString()}
      </Cell>
    </div>
  );
}

/** A day of what finished: its count, its failures and its tokens. */
function DayRow({ row, now, common, onToggle }: { row: Row; now: number; common: Common; onToggle: () => void }): JSX.Element {
  const section = row.section!;
  const counts = dayCounts(section);
  return (
    <OpenRow {...common} data-testid="tree-day" data-open={section.open} onClick={onToggle}>
      <Cell className="flex min-w-0 items-center gap-2">
        <Chevron open={section.open} />
        <span className="min-w-0 truncate text-body font-medium text-ink">{section.at_ms === null ? "No time recorded" : dayWords(section.at_ms, now)}</span>
      </Cell>
      <Cell aria-colspan={2} className="col-span-2 truncate text-label text-muted" data-testid="tree-day-counts">
        {counts.failed && <span className="font-medium text-danger">{counts.failed}</span>} {counts.rest}
      </Cell>
      <Cell className="text-right text-body tabular-nums text-muted" title={section.tokens === null ? undefined : `${section.tokens.toLocaleString()} tokens used by its subagents`}>
        {section.tokens === null ? "" : tokenWords(section.tokens)}
      </Cell>
      <Cell />
    </OpenRow>
  );
}

function Chevron({ open }: { open: boolean }): JSX.Element {
  return <IconChevronRight aria-hidden="true" width={14} height={14} strokeWidth={2.2} className={`shrink-0 text-muted transition-transform motion-reduce:transition-none ${open ? "rotate-90" : ""}`} />;
}

/** What a row says beside its name of who started it, when the tree above
 * it doesn't show it. */
function startedBy(row: Row): string | null {
  if (row.agent?.parent_unrecorded) return "started by a subagent, which one isn't recorded";
  return row.by ? `started by ${row.by}` : null;
}

type WorkProps = { row: Row; now: number; open: boolean; common: Common; onOpen: () => void; onFold: () => void; onFinished: (() => void) | null };

/** A subagent or a session. */
function WorkRow({ row, now, open, common, onOpen, onFold, onFinished }: WorkProps): JSX.Element {
  const { agent, session } = row;
  const facts = factsOf(row)!;
  return (
    <OpenRow
      {...common}
      data-testid={agent ? "subagent-row" : "session-row"}
      data-status={agent ? agent.status : (session?.state ?? "")}
      data-depth={row.depth}
      onClick={onOpen}
      quiet={row.context}
    >
      <NameCell row={row} facts={facts} open={open} onFold={onFold} onFinished={onFinished} />
      <Cell className="min-w-0">
        <StateWords look={facts.look} testId={agent ? "subagent-status" : "session-state"} />
      </Cell>
      {agent && <AgentCells agent={agent} now={now} />}
      {session && <SessionCells session={session} name={facts.name} now={now} onOpen={onOpen} />}
    </OpenRow>
  );
}

function NameCell({ row, facts, open, onFold, onFinished }: { facts: NonNullable<ReturnType<typeof factsOf>> } & Pick<WorkProps, "row" | "open" | "onFold" | "onFinished">): JSX.Element {
  const from = startedBy(row);
  return (
    <Cell className="flex min-w-0 items-center gap-2 self-stretch">
      <Elbows guides={row.guides} last={row.last} at={ROW_HEIGHT / 2} long={!row.has_children} />
      {row.has_children && (
        <button
          type="button"
          tabIndex={-1}
          aria-label={open ? "Fold the ones it started" : "Show the ones it started"}
          onClick={(event) => {
            event.stopPropagation();
            onFold();
          }}
          className="-mx-1 flex size-5 shrink-0 items-center justify-center rounded text-muted hover:bg-surface-3 hover:text-ink"
        >
          <Chevron open={open} />
        </button>
      )}
      <KindMark kind={facts.kind} works={facts.works} />
      <span className="min-w-0 truncate text-body font-medium text-ink" title={row.agent?.task ?? facts.name} data-testid="subagent-task">
        {facts.name}
      </span>
      <KindTag kind={facts.kind} type={facts.type} />
      {from && (
        <span className="min-w-0 shrink-[2] truncate text-label text-muted" title={from} data-testid="row-started-by">
          {from}
        </span>
      )}
      {onFinished && (
        <button
          type="button"
          tabIndex={-1}
          onClick={(event) => {
            event.stopPropagation();
            onFinished();
          }}
          className="min-h-6 shrink-0 rounded px-1 text-label text-muted hover:bg-surface-3 hover:text-ink hover:underline"
          data-testid="row-show-finished"
        >
          show its finished
        </button>
      )}
      {row.context && <span className="sr-only">(shown for the one it started)</span>}
    </Cell>
  );
}

/** A subagent's time, tokens (its own and what it started) and model. */
function AgentCells({ agent, now }: { agent: NonNullable<Row["agent"]>; now: number }): JSX.Element {
  const both = agent.children > 0 && agent.own_tokens !== null;
  const own = both ? `Its own: ${agent.own_tokens?.toLocaleString()} · with the ${agent.children} it started: ${agent.tokens?.toLocaleString() ?? "—"}` : agent.tokens?.toLocaleString();
  return (
    <>
      <TimeCell row={agent} now={now} />
      <Cell className="text-right text-body tabular-nums text-ink" title={own}>
        {tokenWords(agent.tokens)}
        {/* AJ-E2810 R5: its own share heard too, not only on hover */}
        {both && <span className="sr-only">, its own {tokenWords(agent.own_tokens)}</span>}
      </Cell>
      <Cell className="truncate text-meta text-muted" title={agent.model ?? undefined}>
        {modelWords(agent.model) ?? "—"}
      </Cell>
    </>
  );
}

/** How long a row has run, one meaning for subagents and sessions; when it
 * was last active is its hint. */
function TimeCell({ row, now }: { row: Pick<NonNullable<Row["agent"]>, "duration_ms" | "last_activity_ms">; now: number }): JSX.Element {
  const last = row.last_activity_ms === null ? null : `Last active ${agoWords(row.last_activity_ms, now)}`;
  return (
    <Cell className="truncate text-right text-body tabular-nums text-ink" title={["How long it has run", last].filter(Boolean).join(". ")} data-testid="row-time">
      {timeWords(row)}
    </Cell>
  );
}

/** A session's time, its own tokens (quiet: they aren't counted
 * here) and the way to its page. */
function SessionCells({ session, name, now, onOpen }: { session: NonNullable<Row["session"]>; name: string; now: number; onOpen: () => void }): JSX.Element {
  const { tokens } = session;
  return (
    <>
      <TimeCell row={session} now={now} />
      <Cell className="text-right text-body tabular-nums text-muted" title={tokens === null ? undefined : `${tokens.toLocaleString()} tokens of its own, not counted in this session's`}>
        {tokenWords(tokens)}
      </Cell>
      <Cell className="text-right">
        <button
          type="button"
          tabIndex={-1}
          aria-label={`Open ${name}`}
          onClick={(event) => {
            event.stopPropagation();
            onOpen();
          }}
          className="min-h-6 rounded px-1 text-meta text-accent-hi underline-offset-2 hover:underline"
          data-testid="session-open"
        >
          Open ›
        </button>
      </Cell>
    </>
  );
}
