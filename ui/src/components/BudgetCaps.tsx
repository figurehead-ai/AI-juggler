/**
 * AJ-E1514 — monthly caps on Usage: each cap's month so far against its
 * amount, and the form to set one. A cap only warns (in Needs you, at
 * 80 % and 100 %); nothing is ever stopped. The amounts are the cost
 * ledger's estimates at list prices, as the table below them.
 *
 * D-117 (AJ-E3608, Usage, calm): a cap near or over its amount is a
 * decision of yours (L2, the mapping's `cap`: nothing stops), loud once on
 * its row: the amber dot and its percent, the bar in the strong amber step
 * (PAT-COLOR: amber's strong step is a bar). Under its amount it is a
 * value: a neutral bar, calm words. The caps are rows on their card (an
 * inset each), never a card in a card.
 */
import { useState, type JSX } from "react";
import { Button } from "./primitives";
import { attentionLevel, type AttentionLevel } from "../lib/attention";
import { Field, Input, Modal } from "./form";
import { errorText } from "../lib/bridge";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import { budgetRemove, budgetSave, dollars, percentOf, type BudgetInfo } from "../lib/ipc/budgets";
import { budgets, useBudgets } from "../lib/kept-reads";
import { CheckRow, ChoiceOption, Picker } from "./controls";
import { IconProjects } from "./icons";
import { IconAppWindow } from "../screens/settings/pane-icons";
import { cliAppName } from "../lib/app-name";
import { IconCoin } from "./icons-settings";

/** What a cap counts, in words: an account's name, or its projects'. */
export function scopeWords(cap: BudgetInfo, accounts: AccountInfo[], projects: ProjectInfo[]): string {
  if (cap.account_id !== null) {
    const app = accounts.find((account) => account.id === cap.account_id);
    return app ? cliAppName(app.provider, app.label) : "An app that's been removed";
  }
  const names = cap.project_ids.map((id) => projects.find((project) => project.id === id)?.name).filter(Boolean);
  return names.length === 0 ? "Projects that have been removed" : names.join(", ");
}

/** "≈$243 of $300 this month" (or "Not priced yet" when nothing could be). */
export function spentWords(cap: BudgetInfo): string {
  if (cap.spent_usd === null) return `Not priced yet · cap ${dollars(cap.monthly_usd)} a month`;
  return `≈${dollars(cap.spent_usd)} of ${dollars(cap.monthly_usd)} this month`;
}

/** A cap's level: L2 once it reaches 80 % (Needs you warns then), else calm. */
export function capLevel(cap: BudgetInfo): AttentionLevel {
  return cap.level === "near" || cap.level === "over" ? attentionLevel({ need: "cap" }) : attentionLevel({});
}

export function BudgetCaps({ accounts, projects }: { accounts: AccountInfo[]; projects: ProjectInfo[] }): JSX.Element {
  // The last answer (Home's too) shows at once: read again on opening,
  // every minute, and after a cap is saved or removed here.
  const caps = useBudgets();
  const [editing, setEditing] = useState<BudgetInfo | "new" | null>(null);
  const load = () => void budgets.refresh();

  return (
    <section aria-labelledby="usage-caps" className="flex flex-col gap-3 rounded-card border border-frame bg-surface p-card" data-testid="usage-caps">
      <div className="flex items-center justify-between gap-3">
        <h3 id="usage-caps" className="text-section text-ink">
          Monthly caps
        </h3>
        <Button size="sm" variant="ghost" onClick={() => setEditing("new")} data-testid="cap-add">
          Set a monthly cap
        </Button>
      </div>
      {caps.length === 0 ? (
        <p className="max-w-[70ch] text-meta text-ink-2">
          A cap tells you in Needs you when an app or a group of projects reaches 80 % and 100 % of an amount a month.
          Nothing is ever stopped.
        </p>
      ) : (
        <ul className="grid gap-3 md:grid-cols-2">
          {caps.map((cap) => (
            <li key={cap.id} className="flex h-full flex-col gap-2 rounded-lg bg-surface-2 p-4" data-testid="cap-row" data-level={capLevel(cap)}>
                <span className="flex items-baseline justify-between gap-3">
                  <span className="truncate text-sm font-medium text-ink">{cap.name}</span>
                  {capLevel(cap) >= 2 ? (
                    <span className="flex shrink-0 items-center gap-1.5 text-xs font-semibold tabular-nums text-warning" data-testid="cap-percent">
                      <span aria-hidden="true" className="level-mark" data-level={2} />
                      {percentOf(cap)}%{cap.level === "over" ? " · over" : ""}
                    </span>
                  ) : (
                    <span className="shrink-0 text-xs tabular-nums text-muted" data-testid="cap-percent">
                      {percentOf(cap)}%
                    </span>
                  )}
                </span>
                <span className="truncate text-xs text-muted">{scopeWords(cap, accounts, projects)}</span>
                <span className="relative h-1.5 overflow-hidden rounded-full bg-surface-3" aria-hidden="true">
                  <span
                    className={`absolute inset-y-0 left-0 rounded-full ${capLevel(cap) >= 2 ? "bg-warning-strong" : "bg-muted"}`}
                    style={{ width: `${Math.min(100, Math.max(2, percentOf(cap)))}%` }}
                    data-testid="cap-bar"
                  />
                </span>
                <span className="text-xs tabular-nums text-ink" data-testid="cap-spent">
                  {spentWords(cap)}
                </span>
                {cap.unpriced && <span className="text-label text-muted">Some usage has no price yet, so it isn't counted.</span>}
                <span className="mt-auto flex justify-end gap-1">
                  <Button size="sm" variant="ghost" onClick={() => setEditing(cap)}>
                    Edit <span className="sr-only">— {cap.name}</span>
                  </Button>
                  <Button size="sm" variant="ghost" onClick={() => void budgetRemove(cap.id).then(load, () => null)}>
                    Remove <span className="sr-only">— {cap.name}</span>
                  </Button>
                </span>
            </li>
          ))}
        </ul>
      )}
      {caps.length > 0 && (
        <p className="text-label text-muted">
          Estimated at list prices from what this computer measured, as in the table below. On a subscription that's what your use
          would cost by the token, not your bill.
        </p>
      )}
      {editing !== null && (
        <BudgetSheet
          cap={editing === "new" ? null : editing}
          accounts={accounts}
          projects={projects}
          onClose={() => setEditing(null)}
          onSaved={() => {
            setEditing(null);
            load();
          }}
        />
      )}
    </section>
  );
}

/** The form: a name, an amount a month, and what it counts. */
export function BudgetSheet({
  cap,
  accounts,
  projects,
  onClose,
  onSaved,
}: {
  cap: BudgetInfo | null;
  accounts: AccountInfo[];
  projects: ProjectInfo[];
  onClose: () => void;
  onSaved: () => void;
}): JSX.Element {
  const [name, setName] = useState(cap?.name ?? "");
  const [amount, setAmount] = useState(cap ? String(cap.monthly_usd) : "");
  const [kind, setKind] = useState<"account" | "projects">(cap && cap.account_id === null ? "projects" : "account");
  const [account, setAccount] = useState(cap?.account_id ?? accounts[0]?.id ?? "");
  const [picked, setPicked] = useState<string[]>(cap?.project_ids ?? []);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  return (
    <Modal icon={IconCoin} title={cap ? `Edit ${cap.name}` : "Set a monthly cap"} subtitle="You'll hear at 80 % and 100 %. Nothing is stopped." onClose={onClose}
      footer={
        <>
            <Button size="sm" variant="ghost" onClick={onClose}>
              Cancel
            </Button>
            <Button size="sm" variant="primary" type="submit" form="budgetcaps-form" disabled={busy} data-testid="cap-save">
              {busy ? "Saving…" : "Save"}
            </Button>
        </>
      }
    >
      <form id="budgetcaps-form"
        className="flex flex-col gap-4"
        data-testid="cap-sheet"
        onSubmit={async (event) => {
          event.preventDefault();
          setBusy(true);
          setError(null);
          try {
            await budgetSave({
              id: cap?.id ?? null,
              name,
              monthly_usd: Number(amount.replace(/[$,\s]/g, "")),
              account_id: kind === "account" ? account : null,
              project_ids: kind === "projects" ? picked : [],
            });
            onSaved();
          } catch (cause) {
            setError(errorText(cause));
            setBusy(false);
          }
        }}
      >
        <Field label="Name" hint="For example the client's name.">
          <Input autoFocus value={name} maxLength={40} onChange={(event) => setName(event.target.value)} data-testid="cap-name" />
        </Field>
        <Field label="Amount a month (USD)">
          <Input inputMode="decimal" value={amount} placeholder="300" onChange={(event) => setAmount(event.target.value)} data-testid="cap-amount" />
        </Field>
        <fieldset className="flex flex-col gap-2">
          <legend className="mb-1.5 text-meta font-semibold text-ink">Counts</legend>
          {/* AJ-E1558 (D-126): each choice a line with its icon, the chosen
              one a fill; the projects the kit's rows, on tone, no box. */}
          <ChoiceOption type="radio" name="cap-kind" icon={IconAppWindow} label="One app" checked={kind === "account"} onChange={() => setKind("account")} />
          {kind === "account" && (
            <Picker choice
              ariaLabel="App"
              value={account}
              onChange={setAccount}
              testId="cap-account"
              className="self-start"
              options={accounts.map((option) => ({ value: option.id, label: cliAppName(option.provider, option.label), icon: IconAppWindow }))}
            />
          )}
          <ChoiceOption type="radio" name="cap-kind" icon={IconProjects} label="A group of projects, in any app" checked={kind === "projects"} onChange={() => setKind("projects")} />
          {kind === "projects" && (
            <ul className="flex max-h-48 flex-col gap-0.5 overflow-y-auto rounded-xl bg-surface-2 p-1.5" data-testid="cap-projects">
              {projects.map((project) => (
                <li key={project.id}>
                  <CheckRow
                    icon={IconProjects}
                    title={project.name}
                    checked={picked.includes(project.id)}
                    onChange={(on) => setPicked((now) => (on ? [...now, project.id] : now.filter((id) => id !== project.id)))}
                  />
                </li>
              ))}
            </ul>
          )}
        </fieldset>
        {error && (
          <p className="text-label text-danger" role="alert">
            {error}
          </p>
        )}
      </form>
    </Modal>
  );
}
