/**
 * A pool page's header: its name (yours rename in place; a project's own
 * pool keeps its project's), what it is in one line, and its controls —
 * the canvas or the list, Tasks and Messages over the canvas, what
 * agents may do, changed right here, and its ⋯ (Rename…, Delete…).
 */
import { useCallback, useEffect, useRef, useState, type JSX, type ReactNode } from "react";

import { IconPool } from "../../components/icons-actions";
import { IconMessage, IconTasks } from "../../components/icons-canvas";
import { errorText } from "../../lib/bridge";
import { poolRename, poolSetAccess, type PoolInfo } from "../../lib/ipc/pools";
import { needWords, setPools } from "../../lib/pools";
import { asOwnLevel } from "../../lib/pool-words";
import { OwnLevelChoice } from "./setup/OwnLevelChoice";
import { HeaderCustom } from "./HeaderCustom";
import { Segmented } from "../../components/controls";
import { Chip } from "../../components/primitives";
import { StatePill } from "../../components/Pill";
import { IconProjects } from "../../components/icons";
import { SETUP } from "./setup-words";
import { CrumbButton } from "../PageHeader";
import { SELECTED } from "../../components/controls/selected";
import { PoolHeaderMenu } from "../../screens/pools/PoolCard";
import { SidePanelToggle } from "../../components/SidePanelToggle";

export type Panel = "tasks" | "messages" | null;
export type Mode = "canvas" | "list";

function Name({ pool }: { pool: PoolInfo }): JSX.Element {
  const [editing, setEditing] = useState(false);
  const [words, setWords] = useState(pool.name);
  const [error, setError] = useState<string | null>(null);
  const input = useRef<HTMLInputElement | null>(null);
  useEffect(() => {
    if (editing) input.current?.select();
  }, [editing]);
  useEffect(() => setWords(pool.name), [pool.name]);
  const save = async () => {
    if (words.trim() === pool.name) return setEditing(false);
    try {
      setPools(await poolRename(pool.id, words));
      setEditing(false);
      setError(null);
    } catch (cause) {
      setError(errorText(cause));
    }
  };
  if (pool.kind === "default") {
    return (
      <h2 tabIndex={-1} className="truncate text-lg font-semibold text-ink outline-none" title={pool.name} data-testid="page-name">
        {pool.name}
      </h2>
    );
  }
  return editing ? (
    <span className="flex min-w-0 flex-col">
      <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
        ref={input}
        value={words}
        maxLength={48}
        aria-label="The pool's name"
        aria-invalid={error !== null}
        aria-describedby={error ? "pool-name-error" : undefined}
        onChange={(event) => setWords(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter") void save();
          if (event.key === "Escape") (setWords(pool.name), setEditing(false), setError(null));
        }}
        onBlur={() => void save()}
        className="h-8 w-72 max-w-full rounded-lg border border-hairline bg-control px-2 text-lg font-semibold text-ink outline-none"
        data-testid="pool-name-input"
      />
      {error && (
        <span id="pool-name-error" className="text-label text-danger" role="alert">
          {error}
        </span>
      )}
    </span>
  ) : (
    <button type="button" onClick={() => setEditing(true)} className="group flex min-w-0 items-center gap-1.5 rounded-lg px-1 text-left outline-none hover:bg-surface-2 focus-visible:ring-1 focus-visible:ring-accent/60" title="Rename" data-testid="pool-name">
      <h2 className="truncate text-lg font-semibold text-ink" data-testid="page-name">
        {pool.name}
      </h2>
      <span className="text-label text-faint opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100">Rename</span>
    </button>
  );
}

function Toggle({ on, onClick, icon, children, testId }: { on: boolean; onClick: () => void; icon: ReactNode; children: string; testId: string }): JSX.Element {
  return (
    <button
      type="button"
      aria-pressed={on}
      onClick={onClick}
      className={"flex h-8 items-center gap-1.5 rounded-lg px-2.5 text-meta outline-none transition-colors focus-visible:ring-1 focus-visible:ring-accent/60 " + (on ? SELECTED : "text-muted hover:bg-surface-2 hover:text-ink")}
      data-testid={testId}
    >
      {icon}
      {children}
    </button>
  );
}

/** AJ-E3104 R1: where a pool you made works, as a chip that opens its
 * scope; a project's own pool says its project in its title instead. */
function ScopeChip({ words, onOpen }: { words: string; onOpen: () => void }): JSX.Element {
  return (
    <button
      type="button"
      onClick={onOpen}
      title="Change where it works"
      className="flex h-[22px] shrink-0 items-center gap-1 rounded-md bg-surface-3 px-2 text-label font-medium text-ink-2 outline-none hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60"
      data-testid="pool-header-scope"
    >
      <IconProjects aria-hidden="true" width={12} height={12} />
      <span className="sr-only">Scope</span>
      <span className="max-w-48 truncate">{words}</span>
    </button>
  );
}

/** SK-14: "2 need you", a door to the Tasks or Messages that hold them. */
function Needs({ count, at, onPanel }: { count: number; at: Panel; onPanel: (panel: Panel) => void }): JSX.Element {
  if (!at) return <>{needWords(count)}</>;
  return (
    <button type="button" onClick={() => onPanel(at)} className="font-medium text-warning underline-offset-2 outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60" title={at === "tasks" ? "Show them in Tasks" : "Show them in Messages"} data-testid="pool-header-needs" data-level={2}>
      {needWords(count)}
    </button>
  );
}

export function PoolHeader({
  pool,
  facts,
  needs = { count: 0, at: null },
  scope,
  mode,
  panel,
  onMode,
  onPanel,
  setup = null,
  onDeleted,
}: {
  /** SK-1: after its ⋯'s Delete. */
  onDeleted: () => void;
  /** D-126 §3: while it's being set up, how far ("Setting up · 5 of 7"). */
  setup?: { done: number; total: number; joined: boolean; heldBy?: string | null } | null;
  pool: PoolInfo;
  facts: ReactNode;
  /** What needs you in it, and where those show. */
  needs?: { count: number; at: Panel };
  /** A pool you made: where it works, in words, and its scope sheet. */
  scope?: { words: string; onOpen: () => void };
  mode: Mode;
  panel: Panel;
  onMode: (mode: Mode) => void;
  onPanel: (panel: Panel) => void;
}): JSX.Element {
  const [error, setError] = useState<string | null>(null);
  const [custom, setCustom] = useState(false);
  const closeCustom = useCallback(() => setCustom(false), []);
  return (
    <header className="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-hairline px-4 py-2.5" data-testid="pool-header">
      {/* The accent while it's being set up; calm once it runs (D-126). */}
      <span className={"flex size-8 shrink-0 items-center justify-center rounded-lg " + (setup ? "bg-accent-soft text-accent-hi" : "bg-surface-3 text-ink-2")} aria-hidden="true">
        <IconPool width={18} height={18} />
      </span>
      {/* The name never gives way to the controls: they wrap to a row of
          their own first (at 1024 px the name read "payments-api · all
          se…" beside them). */}
      <div className="flex min-w-0 max-w-full flex-[1_0_auto] flex-col">
        {/* AJ-E2803 R3: a page below a screen says where it sits. */}
        {/* Clear of the name under it: "Pools" is 19 px tall, so it needs
            WCAG 2.5.8's 24 px circle free of the rename (CI #218). */}
        <nav aria-label="Breadcrumb" className="mb-1 flex min-w-0 items-center gap-1 text-meta text-muted" data-testid="page-crumbs">
          <CrumbButton onClick={() => window.dispatchEvent(new CustomEvent("aij:open-screen", { detail: { id: "pools" } }))} testId="crumb-pools">
            Pools
          </CrumbButton>
          <span aria-hidden="true">›</span>
          <span className="truncate font-medium" aria-current="page">
            {pool.name}
          </span>
        </nav>
        <div className="flex min-w-0 items-center gap-2">
          <Name pool={pool} />
          {pool.kind === "default" && <span className="shrink-0 rounded-md bg-surface-3 px-1.5 text-label text-ink-2">Project pool</span>}
          {scope && <ScopeChip words={scope.words} onOpen={scope.onOpen} />}
          {setup && (
            <StatePill variant="progress" testId="pool-header-setup">
              {SETUP.pill(setup.done, setup.total, setup.joined, setup.heldBy)}
            </StatePill>
          )}
          {pool.sealed && (
            <span title="Kept apart: its sessions are in no other pool" data-testid="pool-header-sealed" className="shrink-0">
              {/* AJ-E3605: kept apart is a setting, not a failure: a neutral tag. */}
              <Chip tone="neutral">sealed</Chip>
            </span>
          )}
        </div>
        <span className="truncate text-meta text-muted" data-testid="pool-page-count">
          {facts}
          {needs.count > 0 && (
            <>
              {facts ? " · " : ""}
              <Needs count={needs.count} at={needs.at} onPanel={onPanel} />
            </>
          )}
        </span>
      </div>
      <div className="flex flex-wrap items-center gap-1.5">
        <Segmented
          label="Show the pool as"
          value={mode}
          segments={[
            { value: "canvas", label: "Diagram", title: "Who is in the pool, and who messages whom, as a diagram" },
            { value: "list", label: "List", title: "The same as rows, for the keyboard and screen readers" },
          ]}
          onChange={onMode}
          className="w-40"
          testId="pool-mode"
        />
        <Toggle on={panel === "tasks"} onClick={() => onPanel(panel === "tasks" ? null : "tasks")} icon={<IconTasks width={15} height={15} aria-hidden="true" />} testId="pool-panel-tasks">
          Tasks
        </Toggle>
        <Toggle on={panel === "messages"} onClick={() => onPanel(panel === "messages" ? null : "messages")} icon={<IconMessage width={15} height={15} aria-hidden="true" />} testId="pool-panel-messages">
          Messages
        </Toggle>
        {/* Round 3 (#3): the pool's one control for this, saying whom it
            covers; Custom opens its list in place (Sam's round-4 walk).
            While setup is open its checklist owns the rules and the
            header shows only the state pill; it comes back once setup is
            done (the 0.5.1 usability audit, #27). */}
        {!setup && <span className="mx-1 h-5 w-px bg-hairline" aria-hidden="true" />}
        {!setup && <span className="relative">
          <OwnLevelChoice
            look="menu"
            label="What sessions in this pool may do on their own"
            value={pool.access.level === "custom" ? "custom" : asOwnLevel(pool.access.level)}
            onChange={(level) => void poolSetAccess(pool.id, level, []).then(setPools, (cause) => setError(errorText(cause)))}
            onCustom={() => {
              if (pool.access.level === "custom") setCustom(true);
              else
                void poolSetAccess(pool.id, "custom", pool.access.actions).then(
                  (next) => {
                    setPools(next);
                    setCustom(true);
                  },
                  (cause) => setError(errorText(cause)),
                );
            }}
            testId="pool-header-level"
          />
          {custom && <HeaderCustom pool={pool} onClose={closeCustom} />}
        </span>}
      </div>
      {/* SK-1: the page's ⋯ at its title row's right end, as a session
          page has it (the 0.4.7 nightly walk: it sat after the name's
          chips, mid-header); a rule keeps it apart from the agents'
          choice. Where the controls go down a line, it ends theirs. */}
      <span className="ml-auto flex shrink-0 items-center gap-4">
        {pool.kind === "user" && (
          <span className="flex shrink-0 items-center gap-4" title="Rename or delete" data-testid="pool-header-menu">
            <span className="h-5 w-px bg-hairline" aria-hidden="true" />
            <PoolHeaderMenu pool={pool} onDeleted={onDeleted} />
          </span>
        )}
        {/* AJ-E2114 R3: the inspector, hidden or shown (⌥⌘B). */}
        <SidePanelToggle page="pool" />
      </span>
      {error && (
        <p className="w-full text-label text-danger" role="alert">
          {error}
        </p>
      )}
    </header>
  );
}
