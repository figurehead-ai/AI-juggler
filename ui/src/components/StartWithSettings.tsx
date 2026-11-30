/**
 * AJ-E1508: Add a fresh app's "Start with the same settings as …": one
 * row, ticked, that names the App to copy from; what comes with it (MCP
 * servers, permissions, the status line, plugins), each ticked when it
 * can be set up. Sign-in, history and caches are never among them.
 * Nothing is copied until the App is made.
 *
 * AJ-E3619 (D-126, the d126 `addapp` mock): a card with the kit's row
 * (its chip, the words, the App picked and the tick at the end), and
 * under it the kit's `CarryList`, "Copied · Never copied"; the list of
 * each item behind "Choose which" (depth on demand).
 */
import { useEffect, useId, useLayoutEffect, useState, type JSX } from "react";
import { errorText } from "../lib/bridge";
import type { AccountInfo } from "../types/generated/AccountInfo";
import { accountSettingsCheck } from "../lib/ipc/accountSettings";
import type { SetupCheckInfo } from "../lib/ipc/switchSetup";
import { SwitchSetupList } from "./SwitchSetupList";
import { Checkbox, Picker, RowChip } from "./controls";
import { CarryList } from "./FactPanel";
import { IconCopy } from "./icons-actions";
import { useSuggested } from "../lib/suggested";

/** What to copy, once the account is made; `null` for nothing. While
 * what the account offers is still being read, `pending`: the step waits
 * (review of AJ-E1508, M3: a quick Create copied nothing). `name` and
 * `kinds` are for the preview: the App copied from and how many kinds
 * of setting come. */
export type SettingsChoice = { source: string; picked: string[]; pending: boolean; name: string; kinds: number } | null;

const KINDS: Record<string, string> = {
  "mcp-server": "MCP servers",
  permissions: "Permissions",
  "status-line": "Status line",
  plugin: "Plugins",
};

/** What a copy never takes (the switch's own words, AJ-E1508). */
const NEVER = ["Sign-in", "History", "Caches"];

/** The kinds of setting ticked, in the order offered ("MCP servers", "Permissions"). */
function kindsOf(check: SetupCheckInfo, picked: ReadonlySet<string>): string[] {
  return [...new Set(check.offers.filter((offer) => picked.has(offer.id)).map((offer) => KINDS[offer.kind] ?? offer.kind))];
}

export function StartWithSettings({
  sources,
  onChange,
}: {
  /** The accounts of the same tool to copy from. */
  sources: AccountInfo[];
  onChange: (choice: SettingsChoice) => void;
}): JSX.Element | null {
  const [on, setOn] = useState(true);
  // The account picked, else the first: the list may arrive after this
  // first draws (review of AJ-E1508, M4).
  const [chosen, setChosen] = useState<string | null>(null);
  const source = chosen ?? sources[0]?.id ?? null;
  const suggested = useSuggested("folder", sources.map((account) => account.id));
  const [check, setCheck] = useState<SetupCheckInfo | null>(null);
  const [picked, setPicked] = useState<Set<string>>(new Set());
  const [open, setOpen] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const listId = useId();

  useEffect(() => {
    if (!source) return;
    let alive = true;
    // Another account's ticks never carry over to this one's.
    setCheck(null);
    setPicked(new Set());
    setError(null);
    accountSettingsCheck(null, source).then(
      (next) => {
        if (!alive) return;
        setCheck(next);
        setPicked(new Set(next.offers.filter((offer) => offer.suggested).map((offer) => offer.id)));
      },
      (cause) => alive && setError(errorText(cause)),
    );
    return () => {
      alive = false;
    };
  }, [source]);

  const name = sources.find((account) => account.id === source)?.label ?? "";
  // Before anything can react to the list just shown (a quick Create
  // must copy what's ticked), the step knows the choice.
  useLayoutEffect(() => {
    if (!on || !source) onChange(null);
    else if (!check && !error) onChange({ source, picked: [], pending: true, name, kinds: 0 });
    else onChange(picked.size > 0 && check ? { source, picked: [...picked], pending: false, name, kinds: kindsOf(check, picked).length } : null);
  }, [on, source, check, error, picked, onChange, name]);

  if (sources.length === 0 || !source) return null;
  // One account to copy from, with nothing to copy: no line at all.
  if (sources.length === 1 && check?.offers.length === 0) return null;
  const toggle = (id: string) =>
    setPicked((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  return (
    <div className="flex min-w-0 flex-col rounded-card bg-surface p-1.5 inset-ring-1 inset-ring-frame" data-testid="start-with-settings">
      {/* The kit's row: the chip (the accent's soft step while ticked), the
          words, the App picked, the tick at the end. */}
      <div className="flex min-w-0 flex-wrap items-center gap-3 rounded-[10px] px-3 py-[9px]">
        <RowChip icon={IconCopy} on={on} />
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="text-body font-medium text-ink">
            Start with the same settings as{sources.length > 1 ? "" : ` ${name}`}
          </span>
          <span className="text-meta text-muted">You can undo each in Settings</span>
        </span>
        {sources.length > 1 && (
          <Picker
            size="sm"
            value={source}
            onChange={setChosen}
            ariaLabel="App to copy the settings from"
            groups={suggested}
            options={sources.map((account) => ({ value: account.id, label: account.label }))}
          />
        )}
        <Checkbox checked={on} onChange={(event) => setOn(event.target.checked)} aria-label={`Start with the same settings as ${name}`} />
      </div>
      {on && check && check.offers.length === 0 && <p className="px-3 pb-2.5 pl-[54px] text-meta text-ink-2">{name} has no settings to copy: no MCP servers, permissions or status line.</p>}
      {on && check && check.offers.length > 0 && (
        <div className="flex flex-col gap-3 px-3 pb-3 pl-[54px]">
          <CarryList yes={{ label: "Copied", items: kindsOf(check, picked) }} no={{ label: "Never copied", items: NEVER }} label={`What comes from ${name}`} testId="fresh-carry" />
          <button type="button" aria-expanded={open} aria-controls={listId} onClick={() => setOpen(!open)} className="self-start rounded text-meta font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" data-testid="fresh-choose-which">
            Choose which · {picked.size} of {check.offers.length} ticked
          </button>
          {open && (
            <div id={listId}>
              <SwitchSetupList check={check} picked={picked} onToggle={toggle} bare />
            </div>
          )}
        </div>
      )}
      {error && (
        <p className="px-3 pb-2.5 pl-[54px] text-meta text-danger" role="alert">
          {error}
        </p>
      )}
    </div>
  );
}
