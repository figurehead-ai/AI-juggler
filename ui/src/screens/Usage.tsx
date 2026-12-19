/**
 * D-25, 0.1.5 — Usage: a dashboard of what your sessions used. The range
 * first (24 hours to all), then the figures with their change on the
 * period before, usage over time split by account, profile, tool, model
 * or project, who and what used it, each account's limits and their last
 * week, when you work, and the top projects and sessions, each opening its
 * page. The frame draws at once and the last summary shows from memory.
 * With nothing set up it says what will appear, and how to get there.
 * Every number here is from the backend's summaries, never a sum of rows;
 * Prices and details reads its rows a page at a time (`CostMatrix`).
 */
import { useState, type JSX } from "react";
import { WelcomePointer } from "../components/Welcome";
import { BudgetCaps } from "../components/BudgetCaps";
import { MachineUsageCard } from "../components/MachineUsage";
import { Button, Card } from "../components/primitives";
import { Modal } from "../components/form";
import { lazyNamed } from "../lib/lazy";
import { GRID, SPAN, UsageDashboard } from "../components/usage/Dashboard";
import { CostByAccount, CostCutTiles, priceListWords, useCostCuts } from "../components/usage/CostCuts";
import { RunwayCards } from "../components/usage/RunwayCards";
import { UnlinkedHits } from "../components/usage/UnlinkedHits";
import { IconMoney } from "../components/usage/controls";
import { Segmented } from "../components/controls";
import { useRange } from "../components/usage/useUsage";
import { RANGE_SEGMENTS } from "../lib/usage/range";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";

/** Loaded once it's opened: the table pages its rows. */
const CostMatrix = lazyNamed(() => import("../components/CostMatrix"), "CostMatrix");
/** AJ-E2902: loaded when it opens. */
const CostReview = lazyNamed(() => import("../components/usage/CostReview"), "CostReview", false, () => null); // a dialog, over the page

export function UsageScreen({
  accounts,
  projects = [],
  onAddAccounts,
  onOpenHome,
}: {
  accounts: AccountInfo[];
  sessions: InstanceInfo[];
  /** AJ-E1514: a cap can count a group of projects. */
  projects?: ProjectInfo[];
  onAddAccounts: () => void;
  /** AJ-E1524: back to the welcome while no account is in. */
  onOpenHome?: () => void;
}): JSX.Element {
  const [range, setRange] = useRange("usage");
  const [prices, setPrices] = useState(false);
  const [review, setReview] = useState(false);
  const cuts = useCostCuts(range);
  const profiles = accounts.length;
  const projectNames = new Map(projects.map((project) => [project.id, project.name]));
  const appNames = new Map(accounts.map((account) => [account.id, account.label]));
  return (
    <div className="mx-auto flex w-full max-w-content flex-col gap-5 pb-8" data-testid="usage-screen">
      <header className="flex flex-wrap items-end gap-x-6 gap-y-3">
        <div className="min-w-[16rem] flex-1">
          <h2 className="text-title text-ink">Usage</h2>
          <p className="mt-1 max-w-[70ch] text-meta text-ink-2">
            {profiles === 0
              ? "What your sessions use, measured on this computer."
              : `What your sessions used in ${profiles} ${profiles === 1 ? "app" : "apps"}, measured on this computer from each session's own files.`}
          </p>
        </div>
        {profiles > 0 && (
          <div className="flex flex-wrap items-center gap-2">
            <Button size="sm" variant="secondary" onClick={() => setReview(true)} data-testid="usage-review-open">
              Last week's review
            </Button>
            <Button size="sm" variant="secondary" onClick={() => setPrices(true)} data-testid="usage-prices-open">
              Prices and details
            </Button>
            <Segmented label="Range" segments={RANGE_SEGMENTS} value={range} onChange={setRange} testId="usage-range" />
          </div>
        )}
      </header>

      {profiles === 0 ? (
        <Card className="flex flex-col items-start gap-3 p-card" data-testid="usage-no-accounts">
          <p className="text-section text-ink">Nothing to measure yet</p>
          <p className="max-w-xl text-body text-ink-2">
            Once your accounts are in, this shows what every session used over time, by account, tool, model and project, each account's 5-hour and weekly
            windows with their history, and when you work.
          </p>
          <Button size="sm" variant="primary" onClick={onAddAccounts}>
            Find my apps
          </Button>
          {onOpenHome && <WelcomePointer onOpenHome={onOpenHome} />}
        </Card>
      ) : (
        <>
          <UsageDashboard kind="all" scope={{}} range={range} accounts={accounts} priceNote={cuts.data ? priceListWords(cuts.data.prices) : undefined} runway={<RunwayCards accounts={accounts} className={SPAN.full} />} />
        </>
      )}

      {/* AJ-E3608 (the critique's areas): what it cost, its own area under
          its heading, set further apart than the cards inside it, as the
          runway is above. With no Account in, only a paired Mac's card. */}
      {profiles > 0 ? (
        <section aria-labelledby="usage-cost-title" className="mt-4 flex flex-col gap-grid" data-testid="usage-cost-area">
          <h3 id="usage-cost-title" className="flex items-center gap-2 text-section text-ink">
            <IconMoney className="text-muted" />
            Cost and caps
          </h3>
          {/* AJ-E2902: what the cost bought, and what it didn't. */}
          <div className={`@container ${GRID}`} data-testid="usage-cuts">
            <div className={SPAN.full}>
              <CostCutTiles data={cuts.data} loading={cuts.data === null && cuts.loading} input={cuts.input} projects={projectNames} labels={appNames} />
            </div>
            <CostByAccount data={cuts.data} busy={cuts.loading && cuts.data !== null} loading={cuts.data === null && cuts.loading} className={SPAN.full} />
          </div>
          {/* Each a full line, as every card above (the 0.4 review, 37: a
              half-width Monthly caps left an empty half beside it). */}
          <div className="grid grid-cols-1 gap-grid" data-testid="usage-caps-row">
            <BudgetCaps accounts={accounts} projects={projects} />
            <MachineUsageCard />
          </div>
        </section>
      ) : (
        <div className="grid grid-cols-1 gap-grid" data-testid="usage-caps-row">
          <MachineUsageCard />
        </div>
      )}

      {/* 0.5.5 J26 (D-171): limits hit that no record ties to one
          account, counted toward none; shown only when there are any. */}
      {profiles > 0 && <UnlinkedHits className="mt-4" />}

      {review && <CostReview onClose={() => setReview(false)} />}

      {prices && (
        <Modal title="Prices and details" subtitle="What your usage would cost at API list prices, by session and day" table onClose={() => setPrices(false)} testId="usage-prices">
          <CostMatrix />
        </Modal>
      )}

    </div>
  );
}
