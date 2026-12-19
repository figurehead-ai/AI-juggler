/**
 * AJ-E1702, D-28 — Settings › Agent access: what agents may do in each
 * pool (its level, picked by you here or on the pool's page, with its
 * details behind the row) and every rule you made, each taken back with
 * a click.
 *
 * Always in the sidebar on 0.2: every project has its default pool
 * (D-33), whose level applies to that project's sessions too, so what
 * agents may do is within reach whether or not you've made a pool.
 *
 * AJ-E1704, D-30: last, whether the sessions AI Juggler starts get its
 * agent tools at all (the one-time question until it's answered), with
 * the switches per project and profile behind a fold.
 */
import { Fragment, useState, type JSX } from "react";
import { errorText } from "../../lib/bridge";
import { agentRuleRevoke, type PoolInfo, type PoolsInfo } from "../../lib/ipc/pools";
import { ACTION_WORDS, levelLabel, setPools, shortPoolName, usePools } from "../../lib/pools";
import { agoWords } from "../../lib/time-words";
import { CardTitle } from "../../components/CardTitle";
import { PoolAccessPanel } from "../../components/PoolAccess";
import { AgentToolsSettings } from "../../components/AgentTools";
import { Button, Card } from "../../components/primitives";
import { useActionHost } from "../../components/ItemMenu";
import { Pane, PaneSection } from "./parts";
import { FoldChevron, RowChip } from "../../components/controls";
import { IconPool } from "../../components/icons-actions";
import { ListSkeleton } from "../../components/ListSkeleton";

export function AgentAccessPane({ anchor }: { anchor?: string }): JSX.Element {
  return (
    <Pane id="agent-access" title="Agent access" anchor={anchor}>
      <PaneSection
        id="agent-pools"
        title="Pools"
        footer="Only you can change this, here or on a pool's page; a change applies from the agents' next request. When an agent wants to do more than its pool allows, you're asked in Needs you."
        card
      >
        <AgentAccessCard />
      </PaneSection>
      <PaneSection
        id="agent-rules"
        title="Rules you made"
        footer="A rule lets the agents in one pool do one thing without asking. Taking it back counts from the very next request."
        card
      >
        <AgentRules />
      </PaneSection>
      <PaneSection
        id="agent-tools"
        title="Agent tools"
        footer="A session gets the tools through AI Juggler's connector in its app, added with your OK from the app's card in a pool: one route for a desktop app and a CLI app alike. A tool that can't take the connector yet gets them when its session starts with Open, New session or Continue."
        card
      >
        <AgentToolsSettings />
      </PaneSection>
    </Pane>
  );
}

/** Pools shown before "Show more" (a project's own pool each: the list
 * grows with the projects). */
export const POOLS_SHOWN = 12;

/** Every pool's level, on one card (the 0.2 walk, F10): a row's name opens
 * the pool's page (its members, tasks, messages and access); its level
 * unfolds in place to change it. Your own pools first, then each
 * project's, a page at a time. */
export function AgentAccessCard(): JSX.Element {
  const pools = usePools();
  const host = useActionHost();
  const [shown, setShown] = useState(POOLS_SHOWN);
  const list = pools?.pools ?? [];
  const more = Math.max(0, list.length - shown);
  return (
    <Card className="flex flex-col gap-3 p-5" data-testid="settings-agent-access">
      <CardTitle>Agent access</CardTitle>
      {pools === null ? (
        // Its pool rows as they land: name over level, the level's chip.
        <ListSkeleton label="Loading the pools" rows={3} height="h-12" flat testId="agent-access-loading" />
      ) : (
        <>
          {/* Plain rows, your pools then the projects' own under their
              heading (design review #27, #60). */}
          <ul className="flex flex-col gap-0.5" data-testid="agent-access-pools">
            {list.slice(0, shown).map((pool, at, rows) => (
              <Fragment key={pool.id}>
                {pool.kind === "default" && rows[at - 1]?.kind !== "default" && (
                  <li className="section-label px-1 pb-1 pt-3" data-testid="agent-access-project-pools">
                    Project pools
                  </li>
                )}
                <PoolRow pool={pool} onOpen={host.openPool ? () => host.openPool!(pool.id) : undefined} />
              </Fragment>
            ))}
          </ul>
          {more > 0 && (
            <Button size="sm" variant="secondary" className="w-fit" onClick={() => setShown((count) => count + POOLS_SHOWN * 2)} data-testid="agent-access-more">
              Show {Math.min(more, POOLS_SHOWN * 2)} more of {more}
            </Button>
          )}
        </>
      )}
    </Card>
  );
}

/** One pool: its name (to its page), its level and rules, and the level
 * unfolded in place. */
function PoolRow({ pool, onOpen }: { pool: PoolInfo; onOpen?: () => void }): JSX.Element {
  const [open, setOpen] = useState(false);
  const panel = `agent-access-panel-${pool.id}`;
  const rules = pool.rules.length > 0 ? ` · ${pool.rules.length} ${pool.rules.length === 1 ? "rule" : "rules"}` : "";
  return (
    // AJ-E1558 (D-126, PAT-SURF): each pool a row with its chip, spaced, no rules.
    <li className="rounded-[10px] px-1 py-1.5" data-testid="agent-access-pool">
      <div className="flex items-center gap-3 text-body">
        <RowChip icon={IconPool} />
        {onOpen ? (
          <button
            type="button"
            onClick={onOpen}
            className="min-w-0 flex-1 truncate rounded-md text-left font-medium text-ink outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60"
            title="Open its page: members, tasks, messages and access"
            data-testid="agent-access-open"
          >
            {shortPoolName(pool)}
            <span className="sr-only">: open its page</span>
          </button>
        ) : (
          <span className="min-w-0 flex-1 truncate font-medium text-ink" data-testid="agent-access-pool-name">{shortPoolName(pool)}</span>
        )}
        <button
          type="button"
          aria-expanded={open}
          aria-controls={panel}
          onClick={() => setOpen((now) => !now)}
          className="flex shrink-0 items-center gap-1.5 rounded-md px-1.5 py-0.5 text-meta text-muted outline-none hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60"
          data-testid="agent-access-level"
        >
          <span>
            {levelLabel(pool.access.level)}
            {rules}
          </span>
          <span className="sr-only">: {open ? "hide" : "change"} what agents may do in {pool.name}</span>
          {/* AJ-E3612 (D-117 point 3, PR-11): the app's fold chevron. */}
          <FoldChevron open={open} />
        </button>
      </div>
      {open && (
        <div id={panel} className="mt-2.5">
          <PoolAccessPanel pool={pool} />
        </div>
      )}
    </li>
  );
}

/** Every rule you made, in every pool, newest first. */
function AgentRules({ now = Date.now() }: { now?: number }): JSX.Element {
  const pools = usePools();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const run = async (work: () => Promise<PoolsInfo>) => {
    setBusy(true);
    setError(null);
    try {
      setPools(await work());
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  };
  const rules = (pools?.pools ?? []).flatMap((pool) => pool.rules.map((rule) => ({ rule, pool: pool.name }))).sort((a, b) => b.rule.created_at - a.rule.created_at);
  return (
    <Card className="flex flex-col gap-2 p-5" data-testid="settings-agent-rules">
      <CardTitle>Rules you made</CardTitle>
      {pools === null ? (
        // A rule's row as it lands: what it allows, its pool, when.
        <ListSkeleton label="Loading the rules" rows={2} height="h-8" flat icon={false} lines={1} testId="agent-rules-loading" />
      ) : rules.length === 0 ? (
        <p className="text-xs text-ink-2">None yet. From the second time you allow the same request, Needs you offers Always allow in this pool; those rules show here.</p>
      ) : (
        <ul className="flex flex-col gap-1">
          {rules.map(({ rule, pool }) => (
            <li key={rule.id} className="flex items-center gap-2 rounded-lg border border-hairline/60 px-2.5 py-1.5 text-xs" data-testid="agent-access-rule">
              <span className="min-w-0 flex-1 truncate text-ink">{ACTION_WORDS[rule.action] ?? rule.action}</span>
              <span className="shrink-0 truncate text-muted">{pool}</span>
              <span className="shrink-0 text-label text-faint">you, {agoWords(rule.created_at, now)}</span>
              <button
                type="button"
                disabled={busy}
                onClick={() => void run(() => agentRuleRevoke(rule.id))}
                aria-label={`Take back: ${ACTION_WORDS[rule.action] ?? rule.action} in ${pool}`}
                className="shrink-0 rounded-md px-1.5 py-0.5 text-label text-muted outline-none hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60"
                data-testid="agent-access-rule-revoke"
              >
                Take back
              </button>
            </li>
          ))}
        </ul>
      )}
      {error && (
        <p className="text-xs text-danger" role="alert">
          {error}
        </p>
      )}
    </Card>
  );
}
