/**
 * AJ-E2404 — the Processes view's controls: its views (To look at
 * first), a search that also takes `port:5173` and `pid:123`, and filters
 * that are all off until chosen, each one shown as a chip to take off.
 */
import { useEffect, useRef, useState, type JSX } from "react";
import { useInertOutside } from "../../lib/inert";
import { Button } from "../../components/primitives";
import { Checkbox, Picker } from "../../components/controls";
import { IconSliders } from "../../components/icons-actions";
import { processState, STATE_FILTERS } from "../../lib/process-states";
import type { ProcessCountsInfo } from "../../lib/ipc/processes";
import { SEGMENTED_TRACK, SELECTED_STRONG } from "../../components/controls/selected";

export type ViewId = "attention" | "running" | "ended" | "ports" | "history";

export interface Filters {
  states: string[];
  hasPort: boolean;
  heavy: boolean;
  showInternal: boolean;
  /** The rest of this Mac (names and memory only), in Everything running. */
  others: boolean;
  app: string | null;
  account: string | null;
  project: string | null;
}

export const NO_FILTERS: Filters = { states: [], hasPort: false, heavy: false, showInternal: false, others: false, app: null, account: null, project: null };

export interface Choice {
  id: string;
  label: string;
}

const VIEWS: { id: ViewId; label: string }[] = [
  // H34 (0.5.4): what it lists, never "Needs you": it holds notes (left
  // behind, L1) and counts processes, so its number is never the shared
  // Needs you count (L2 and L3 needs, D-117, AJ-E3602).
  { id: "attention", label: "To look at" },
  { id: "running", label: "Everything running" },
  { id: "ended", label: "Ended" },
  { id: "ports", label: "Ports" },
  { id: "history", label: "Cleanup history" },
];

/** The views: the page's own tabs; inside a page that has tabs of its
 * own (a session's), a choice of one (radio buttons), never tabs in tabs. */
export function ViewTabs({ view, counts, onView, embedded = false, history = true }: { view: ViewId; counts: ProcessCountsInfo | null; onView: (view: ViewId) => void; embedded?: boolean; history?: boolean }): JSX.Element {
  const refs = useRef<(HTMLButtonElement | null)[]>([]);
  // An App's tab has no History of its own (D-62): it's its sessions'.
  const views = (embedded ? VIEWS.filter((item) => item.id !== "ports" && item.id !== "attention") : VIEWS).filter((item) => history || item.id !== "history");
  const move = (at: number) => {
    const next = (at + views.length) % views.length;
    onView(views[next]!.id);
    refs.current[next]?.focus();
  };
  return (
    <div role={embedded ? "radiogroup" : "tablist"} aria-label="Which processes" className={`inline-flex ${SEGMENTED_TRACK}`} data-testid="process-views">
      {views.map((item, at) => {
        const selected = item.id === view;
        const count = item.id === "attention" ? counts?.attention : item.id === "running" ? counts?.processes : undefined;
        return (
          <button
            key={item.id}
            ref={(element) => {
              refs.current[at] = element;
            }}
            type="button"
            role={embedded ? "radio" : "tab"}
            aria-selected={embedded ? undefined : selected}
            aria-checked={embedded ? selected : undefined}
            tabIndex={selected ? 0 : -1}
            onClick={() => onView(item.id)}
            onKeyDown={(event) => {
              if (event.key === "ArrowRight") move(at + 1);
              if (event.key === "ArrowLeft") move(at - 1);
            }}
            data-testid={`process-view-${item.id}`}
            className={`inline-flex items-center gap-1.5 rounded-[7px] px-3 py-1.5 text-body ${selected ? SELECTED_STRONG : "font-medium text-ink-2 hover:bg-hover hover:text-ink"}`}
          >
            {item.label}
            {/* A count of processes, never a level (D-117): the tallies say what needs you. */}
            {count !== undefined && count > 0 && <span className={`ml-0.5 text-label font-normal tabular-nums ${selected ? "" : "text-muted"}`}>{count}</span>}
          </button>
        );
      })}
    </div>
  );
}

function Check({ on, label, onChange, testId }: { on: boolean; label: string; onChange: (on: boolean) => void; testId: string }): JSX.Element {
  return (
    <label className="flex cursor-pointer items-center gap-2 rounded-lg px-2 py-1 text-meta text-ink hover:bg-surface-2">
      <Checkbox checked={on} onChange={(event) => onChange(event.target.checked)} className="-m-0.5" data-testid={testId} />
      {label}
    </label>
  );
}

function Pick({ label, value, choices, onChange, testId }: { label: string; value: string | null; choices: Choice[]; onChange: (id: string | null) => void; testId: string }): JSX.Element | null {
  if (choices.length < 2) return null;
  return (
    <div className="flex flex-col gap-1 px-2 py-1 text-meta text-muted">
      <span aria-hidden="true">{label}</span>
      <Picker
        ariaLabel={label}
        // AJ-E3105: every value here has processes now: the list is
        // already what's open, so no group goes first.
        groups={[]}
        size="sm"
        value={value ?? ""}
        onChange={(next) => onChange(next || null)}
        options={[{ value: "", label: "Any" }, ...choices.map((choice) => ({ value: choice.id, label: choice.label }))]}
        testId={testId}
        className="w-full"
      />
    </div>
  );
}

/** How many filters are on. */
export function filterCount(filters: Filters): number {
  return filters.states.length + Number(filters.hasPort) + Number(filters.heavy) + Number(filters.showInternal) + Number(filters.others) + Number(!!filters.app) + Number(!!filters.account) + Number(!!filters.project);
}

export function FiltersButton({ filters, onChange, apps, accounts, projects }: { filters: Filters; onChange: (next: Filters) => void; apps: Choice[]; accounts: Choice[]; projects: Choice[] }): JSX.Element {
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement | null>(null);
  const panel = useRef<HTMLDivElement | null>(null);
  // AJ-E3011 round 4: the page under the filters is inert while they're open.
  useInertOutside(panel, open);
  useEffect(() => {
    if (!open) return;
    const down = (event: MouseEvent) => {
      if (box.current && !box.current.contains(event.target as Node)) setOpen(false);
    };
    const key = (event: KeyboardEvent) => event.key === "Escape" && setOpen(false);
    document.addEventListener("mousedown", down);
    document.addEventListener("keydown", key);
    return () => {
      document.removeEventListener("mousedown", down);
      document.removeEventListener("keydown", key);
    };
  }, [open]);
  const count = filterCount(filters);
  const toggleState = (word: string, on: boolean) => onChange({ ...filters, states: on ? [...filters.states, word] : filters.states.filter((state) => state !== word) });
  return (
    <div ref={box} className="relative">
      <Button variant="secondary" size="md" aria-expanded={open} aria-haspopup="dialog" onClick={() => setOpen(!open)} data-testid="process-filters">
        <IconSliders width={14} height={14} aria-hidden="true" />
        Filters{count > 0 ? ` (${count})` : ""}
      </Button>
      {open && (
        <div ref={panel} role="dialog" aria-label="Filters" className="absolute right-0 top-11 z-30 flex max-h-[min(36rem,70vh)] w-72 flex-col gap-1 overflow-y-auto rounded-card border border-hairline bg-surface p-2 shadow-card" data-testid="process-filters-panel">
          <p className="px-2 pt-1 text-label font-medium text-muted">State</p>
          {STATE_FILTERS.map((word) => (
            <Check key={word} on={filters.states.includes(word)} label={processState(word).label} onChange={(on) => toggleState(word, on)} testId={`filter-state-${word}`} />
          ))}
          <div className="my-1 border-t border-hairline" />
          <Check on={filters.hasPort} label="Listening on a port" onChange={(hasPort) => onChange({ ...filters, hasPort })} testId="filter-port" />
          <Check on={filters.heavy} label="Heavy" onChange={(heavy) => onChange({ ...filters, heavy })} testId="filter-heavy" />
          <Check on={filters.showInternal} label="Show AI Juggler's own" onChange={(showInternal) => onChange({ ...filters, showInternal })} testId="filter-internal" />
          <Check on={filters.others} label="Include other apps" onChange={(others) => onChange({ ...filters, others })} testId="filter-others" />
          <p className="px-2 pb-1 pl-9 text-label text-muted">The rest of this computer, in Everything running: names and memory only.</p>
          <Pick label="Runs in" value={filters.app} choices={apps} onChange={(app) => onChange({ ...filters, app })} testId="filter-app" />
          <Pick label="App" value={filters.account} choices={accounts} onChange={(account) => onChange({ ...filters, account })} testId="filter-account" />
          <Pick label="Project" value={filters.project} choices={projects} onChange={(project) => onChange({ ...filters, project })} testId="filter-project" />
          {count > 0 && (
            <Button variant="ghost" size="sm" className="mt-1 self-start" onClick={() => onChange(NO_FILTERS)}>
              Clear filters
            </Button>
          )}
        </div>
      )}
    </div>
  );
}

export function SearchBox({ value, onChange }: { value: string; onChange: (text: string) => void }): JSX.Element {
  return (
    <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
      type="search"
      value={value}
      onChange={(event) => onChange(event.target.value)}
      placeholder="Search, or port:5173"
      aria-label="Search processes"
      className="h-9 w-64 rounded-xl border border-hairline bg-surface-2 px-3 text-body text-ink placeholder:text-muted focus:border-accent/60 focus:outline-none"
      data-testid="process-search"
    />
  );
}
