/**
 * ADR-0042 §6.2 and §7.4 — the report-preferences card, on Bot's confirm
 * card's parts (one look for every card): each change as its setting's
 * name, code's words; Save writes them (`reports_prefs_save`, every
 * field checked again by code), Change… edits them in place, Cancel
 * leaves everything as it was. Bot never changes a preference by itself
 * (D-123, D-136). It is a run's draft (row 3 of an answer about Bot's
 * reports) and What Bot noticed's Make it a rule and Edit. The mock:
 * `AIJuggler-design-refs/feed-x-reports-055/4-report-prefs`.
 */
import { useState, type JSX, type SVGProps } from "react";
import { ConfirmFoot, ConfirmShell } from "./BotConfirmParts";
import { IconCheckCircle, IconFolder, IconLines, IconSparkle } from "./bot-icons";
import { IconClock } from "../icons-menu";
import { Segmented, TimeField } from "../controls";
import { errorText } from "../../lib/bridge";
import { reportPrefsSave, type ReportPrefChange, type ReportPrefInfo } from "../../lib/ipc/bot-cards";

export const REPORT_CARD = {
  eyebrow: "Confirm · Report preferences",
  label: "Report preferences",
  save: "Save",
  saved: (n: number) => (n === 1 ? "Saved. Bot reports this way from now on." : "Saved. Bot reports these ways from now on."),
  changed: "Changed: saved as you set it.",
  more: "More",
  less: "Less",
  only: "Only this",
  skip: "Leave it out",
  emphasis: { needs: "what needs you", failures: "failures", finished: "finished work", tests: "tests", changes: "changes", tasks: "tasks", pools: "pools", usage: "usage" } as Record<string, string>,
  length: { short: "Short", normal: "Normal", detailed: "Detailed" } as Record<string, string>,
  from: "From",
  until: "Until",
  at: "At",
  perDay: "At most a day",
} as const;

const ICON: Record<string, (props: SVGProps<SVGSVGElement>) => JSX.Element> = {
  scope_only: IconFolder,
  scope_skip: IconFolder,
  active_hours: IconClock,
  times: IconClock,
  emphasis: IconSparkle,
  length: IconLines,
  triggers: IconSparkle,
  daily_cap: IconLines,
};

type Json = Record<string, unknown>;
const isJson = (value: unknown): value is Json => typeof value === "object" && value !== null && !Array.isArray(value);
const obj = (value: unknown): Json => (isJson(value) ? value : {});
const strings = (value: unknown): string[] => (Array.isArray(value) ? value.filter((v): v is string => typeof v === "string") : []);

/** One change's own controls (Change…): what the slot can be set to. */
function ChangeEditor({ change, onChange }: { change: ReportPrefChange; onChange: (next: ReportPrefChange) => void }): JSX.Element | null {
  const set = (value: unknown, slot = change.slot) => onChange({ ...change, slot, value });
  switch (change.slot) {
    case "scope_only":
    case "scope_skip":
      return <Segmented size="sm" label={change.subject?.name ?? REPORT_CARD.label} value={change.slot} segments={[{ value: "scope_only", label: REPORT_CARD.only }, { value: "scope_skip", label: REPORT_CARD.skip }]} onChange={(slot) => set(null, slot)} />;
    case "length":
      return <Segmented size="sm" label={REPORT_CARD.label} value={typeof change.value === "string" ? change.value : "normal"} segments={Object.entries(REPORT_CARD.length).map(([value, label]) => ({ value, label }))} onChange={(value) => set(value)} />;
    case "emphasis": {
      const v = obj(change.value);
      const way = strings(v.more).length > 0 ? "more" : "less";
      const what = [...strings(v.more), ...strings(v.less)][0] ?? "failures";
      return (
        <span className="flex flex-wrap items-center gap-2">
          <Segmented size="sm" label={REPORT_CARD.label} value={way} segments={[{ value: "more", label: REPORT_CARD.more }, { value: "less", label: REPORT_CARD.less }]} onChange={(next) => set({ [next]: [what] })} />
          <Segmented size="sm" wrap label={REPORT_CARD.label} value={what} segments={Object.entries(REPORT_CARD.emphasis).map(([value, label]) => ({ value, label }))} onChange={(next) => set({ [way]: [next] })} />
        </span>
      );
    }
    case "active_hours": {
      const v = obj(change.value);
      return (
        <span className="flex items-center gap-2 text-meta text-muted">
          {REPORT_CARD.from}
          <TimeField size="sm" ariaLabel={REPORT_CARD.from} value={typeof v.from === "string" ? v.from : null} onCommit={(from) => from && set({ ...v, from })} />
          {REPORT_CARD.until}
          <TimeField size="sm" ariaLabel={REPORT_CARD.until} value={typeof v.until === "string" ? v.until : null} onCommit={(until) => until && set({ ...v, until })} />
        </span>
      );
    }
    case "times": {
      const v = obj(change.value);
      const at = strings(v.at);
      return (
        <span className="flex flex-wrap items-center gap-2 text-meta text-muted">
          {REPORT_CARD.at}
          {at.map((time, i) => (
            <TimeField key={i} size="sm" ariaLabel={`${REPORT_CARD.at} ${i + 1}`} value={time} onCommit={(next) => next && set({ ...v, at: at.map((t, j) => (j === i ? next : t)) })} />
          ))}
        </span>
      );
    }
    default:
      return null;
  }
}

export function BotReportCard({ changes, labels, onClose, onSaved, testId = "bot-report-card", edit = false }: {
  changes: ReportPrefChange[];
  /** Each change's setting name, code's words. */
  labels: string[];
  onClose: () => void;
  onSaved?: (saved: ReportPrefInfo[]) => void;
  testId?: string;
  /** Opened by Edit: Change… already open. */
  edit?: boolean;
}): JSX.Element {
  const [edited, setEdited] = useState<ReportPrefChange[]>(changes);
  const [editing, setEditing] = useState(edit);
  const [error, setError] = useState<string | null>(null);
  const [done, setDone] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const touched = JSON.stringify(edited) !== JSON.stringify(changes);
  if (done) {
    return (
      <output className="flex items-center gap-2.5 rounded-[14px] bg-surface px-3.5 py-3 text-body text-ink-2 inset-ring-1 inset-ring-hairline/75 [[data-theme=dark]_&]:bg-surface-2" data-testid={`${testId}-done`}>
        <IconCheckCircle width={16} height={16} aria-hidden="true" className="shrink-0 text-success" />
        {done}
      </output>
    );
  }
  const save = () => {
    setSaving(true);
    setError(null);
    void reportPrefsSave(edited).then(
      (saved) => {
        setDone(touched ? REPORT_CARD.changed : REPORT_CARD.saved(edited.length));
        onSaved?.(saved);
      },
      (cause: unknown) => {
        setSaving(false);
        setError(errorText(cause));
      },
    );
  };
  return (
    <ConfirmShell label={REPORT_CARD.label} eyebrow={REPORT_CARD.eyebrow} testId={testId} onClose={onClose}>
      <ul className="flex flex-col gap-2.5">
        {edited.map((change, i) => {
          const Glyph = ICON[change.slot] ?? IconSparkle;
          return (
            <li key={i} className="grid grid-cols-[28px_minmax(0,1fr)] items-start gap-x-2.5" data-testid="bot-report-change">
              <span aria-hidden="true" className="grid size-7 place-items-center rounded-lg bg-accent-soft text-accent-hi">
                <Glyph width={15} height={15} />
              </span>
              <span className="flex min-w-0 flex-col gap-1.5">
                <span className="text-body font-medium text-ink">{labels[i] ?? change.slot}</span>
                {editing && <ChangeEditor change={change} onChange={(next) => setEdited(edited.map((c, j) => (j === i ? next : c)))} />}
              </span>
            </li>
          );
        })}
      </ul>
      {error && (
        <p className="text-meta text-danger" role="alert">
          {error}
        </p>
      )}
      <ConfirmFoot canWatch={!saving} onWatch={save} onChange={() => setEditing((e) => !e)} changeExpanded={editing} onCancel={onClose} testPrefix={testId} confirm={{ label: REPORT_CARD.save, icon: IconCheckCircle }} />
    </ConfirmShell>
  );
}
