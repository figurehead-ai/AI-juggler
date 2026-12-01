/**
 * AJ-E1514 — monthly caps on Usage: each cap's month so far against its
 * amount, and the form to set one. A cap only warns (in Needs you, at
 * 80% and 100%); nothing is ever stopped. The amounts are the cost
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
import { CheckRow, Picker, PickerMany, PickRow, RadioCard, RadioCards } from "./controls";
import { showToast } from "./Toast";
import { Alert } from "./Alert";
import { Fact, FactPanel } from "./FactPanel";
import { LogoTile } from "./ToolLogo";
import { IconShield } from "./icons";
import { IconBell, IconRename, IconTrash } from "./icons-actions";
import { IconMore } from "./icons-canvas";
import { MenuItem, MenuLine, MenuSeparator, RowMenu, menuPoint, type MenuAt } from "./RowMenu";
import { useSuggested } from "../lib/suggested";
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

/** A cap's level: L2 once it reaches 80% (Needs you warns then), else calm. */
function capLevel(cap: BudgetInfo): AttentionLevel {
  return cap.level === "near" || cap.level === "over" ? attentionLevel({ need: "cap" }) : attentionLevel({});
}

/** Past this many projects, the group's projects are a picker of several. */
const CHECKS_UP_TO = 5;

export function BudgetCaps({ accounts, projects }: { accounts: AccountInfo[]; projects: ProjectInfo[] }): JSX.Element {
  // The last answer (Home's too) shows at once: read again on opening,
  // every minute, and after a cap is saved or removed here.
  const caps = useBudgets();
  const [editing, setEditing] = useState<BudgetInfo | "new" | null>(null);
  const load = () => void budgets.refresh();
  // A removed cap leaves at once; it is removed for good once its Undo
  // window ends (PAT-DES-1: undo beats confirm), and Undo brings it back.
  const [held, setHeld] = useState<ReadonlySet<string>>(new Set());
  const hold = (id: string, on: boolean) =>
    setHeld((now) => {
      const next = new Set(now);
      if (on) next.add(id);
      else next.delete(id);
      return next;
    });
  const remove = (cap: BudgetInfo) => {
    hold(cap.id, true);
    showToast({
      id: `cap-remove-${cap.id}`,
      message: `Removed the cap ${cap.name}`,
      testId: "cap-remove-undo",
      undo: { onUndo: () => hold(cap.id, false), done: "Undone: the cap is back." },
      onExpire: () =>
        budgetRemove(cap.id).then(load, (cause: unknown) => {
          hold(cap.id, false);
          throw cause;
        }),
      expireFailed: (cause) => `Couldn't remove the cap: ${cause}`,
    });
  };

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
      {caps.every((cap) => held.has(cap.id)) ? (
        <p className="max-w-[70ch] text-meta text-ink-2">
          A cap tells you in Needs you when an app or a group of projects reaches 80% and 100% of an amount a month.
          Nothing is ever stopped.
        </p>
      ) : (
        <ul className="grid gap-3 md:grid-cols-2">
          {caps.filter((cap) => !held.has(cap.id)).map((cap) => (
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
                {/* AJ-E3619 rank 18 (D-126 batch 3): Edit the one visible
                    action; Remove in the card's ⋯ menu, last, in danger
                    words (BTN-1, MNU-2), with Undo (PAT-DES-1). */}
                <span className="mt-auto flex justify-end gap-1">
                  <Button size="sm" variant="ghost" onClick={() => setEditing(cap)}>
                    Edit <span className="sr-only">— {cap.name}</span>
                  </Button>
                  <CapMenu name={cap.name} onEdit={() => setEditing(cap)} onRemove={() => remove(cap)} />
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
  const suggested = useSuggested("folder", accounts.map((option) => option.id));
  const suggestedProjects = useSuggested("project", projects.map((project) => project.id));
  const limit = Number(amount.replace(/[$,\s]/g, "")) || 0;
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  return (
    <Modal icon={IconCoin} title={cap ? `Edit ${cap.name}` : "Set a monthly cap"} subtitle="You'll hear at 80% and 100%. Nothing is stopped." onClose={onClose}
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
        {/* AJ-E3619 rank 18 (D-126 batch 3): what it counts as two
            RadioCards with icons (RC-1, RC-2); the app a Picker with the
            suggested ones first (PCK-1); the projects the kit's rows in one
            card, a picker of several past 5 (Suggested, then All, with
            search); and what happens at 80% and 100% on the summary panel,
            live from the amount (PAT-SER-5). */}
        <div className="flex flex-col gap-2.5">
          <span id="cap-kind-label" className="text-meta font-medium text-ink">
            What it counts
          </span>
          <RadioCards label="What it counts" value={kind} onChange={(next) => setKind(next === "projects" ? "projects" : "account")} columns={2}>
            <RadioCard value="account" logo={<LogoTile icon={IconAppWindow} size={32} on={kind === "account"} />} title="One app" sub="Everything one app uses" />
            <RadioCard value="projects" logo={<LogoTile icon={IconProjects} size={32} on={kind === "projects"} />} title="A group of projects, in any app" sub="A client's work, wherever it runs" />
          </RadioCards>
          {kind === "account" && (
            <PickRow icon={IconAppWindow} on className="-mx-3">
              <span>App</span>
              <Picker
                ariaLabel="App"
                value={account}
                onChange={setAccount}
                testId="cap-account"
                groups={suggested}
                options={accounts.map((option) => ({ value: option.id, label: cliAppName(option.provider, option.label), icon: IconAppWindow }))}
              />
            </PickRow>
          )}
          {kind === "projects" && projects.length > CHECKS_UP_TO && (
            <PickRow icon={IconProjects} on className="-mx-3" testId="cap-projects">
              <span>Projects</span>
              <PickerMany
                ariaLabel="Projects"
                noun={["project", "projects"]}
                values={picked}
                onChange={setPicked}
                groups={[{ label: "Suggested", values: suggestedProjects.flatMap((group) => group.values) }]}
                searchLabel="Search projects"
                allHeading="All projects"
                testId="cap-project-picker"
                options={projects.map((project) => ({ value: project.id, label: project.name, icon: IconProjects }))}
              />
            </PickRow>
          )}
          {kind === "projects" && projects.length <= CHECKS_UP_TO && (
            <div className="flex max-h-48 flex-col gap-0.5 overflow-y-auto rounded-card bg-surface-2 p-1.5" data-testid="cap-projects">
              {projects.map((project) => (
                <CheckRow
                  key={project.id}
                  icon={IconProjects}
                  title={project.name}
                  checked={picked.includes(project.id)}
                  onChange={(on) => setPicked((now) => (on ? [...now, project.id] : now.filter((id) => id !== project.id)))}
                />
              ))}
            </div>
          )}
        </div>
        <FactPanel label="What happens">
          <Fact icon={IconBell} label="At 80%">
            {limit ? `Needs you says ${name || "it"} is near its cap, at ${dollars(limit * 0.8)}` : "Needs you says it's near its cap"}
          </Fact>
          <Fact icon={IconBell} label="At 100%">
            {limit ? `It says ${name || "it"} is over, at ${dollars(limit)}` : "It says it's over"}
          </Fact>
          <Fact icon={IconShield} label="Never" tone="done">
            Nothing is stopped or slowed; it only tells you
          </Fact>
        </FactPanel>
        {error && (
          <Alert level="broken" title="Not saved.">
            {error}
          </Alert>
        )}
      </form>
    </Modal>
  );
}

/** A cap's ⋯ menu: Edit, then Remove last in danger words. */
function CapMenu({ name, onEdit, onRemove }: { name: string; onEdit: () => void; onRemove: () => void }): JSX.Element {
  const [at, setAt] = useState<MenuAt | null>(null);
  return (
    <>
      <Button size="sm" variant="ghost" aria-label={`More for ${name}`} aria-haspopup="menu" aria-expanded={at !== null} onClick={(event) => setAt(menuPoint(event))}>
        <IconMore width={16} height={16} />
      </Button>
      {at && (
        <RowMenu heading={name} ariaLabel={`Actions for ${name}`} at={at} onClose={() => setAt(null)}>
          <MenuItem onClick={() => (setAt(null), onEdit())}>
            <MenuLine icon={IconRename} label="Edit…" />
          </MenuItem>
          <MenuSeparator />
          <MenuItem danger onClick={() => (setAt(null), onRemove())}>
            <MenuLine icon={IconTrash} label="Remove the cap" danger />
          </MenuItem>
        </RowMenu>
      )}
    </>
  );
}
