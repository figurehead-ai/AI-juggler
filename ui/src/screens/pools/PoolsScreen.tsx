/**
 * The Pools screen (redesign §5): every pool as a card — its canvas in
 * small, its name (a project's own pool says so), how many are in it,
 * what waits on you and how many tasks are moving. A card opens the
 * pool's canvas; New pool opens the guided setup (AJ-E3011).
 *
 * Instant and paged: the pools are the app's one copy (shown at once when
 * known, a skeleton before); a page of cards at a time, and only the cards
 * shown read their positions and tasks.
 */
import { useEffect, useMemo, useState, type JSX } from "react";
import { HERE_MAX, hereRef, useBotHere } from "../../lib/bot-here";

import { Page, PageGrid } from "../../components/Page";
import { Button } from "../../components/primitives";
import { LoadingState } from "../../components/LoadingState";
import { usePoolsFailure } from "../../lib/pools-failure";
import { useReadState } from "../../lib/loading";
import { IconPlus } from "../../components/icons-actions";
import { useActionHost } from "../../components/ItemMenu";
import type { AccountInfo } from "../../types/generated/AccountInfo";
import type { InstanceInfo } from "../../types/generated/InstanceInfo";
import type { ProjectInfo } from "../../types/generated/ProjectInfo";
import { useMessageNeeds } from "../../lib/ipc/messages";
import { onTasksChanged, useTaskNeeds } from "../../lib/ipc/tasks";
import { poolCanvasPreviews, type PoolPreviewInfo } from "../../lib/ipc/pool-canvas";
import { poolRules, type PoolRulesInfo } from "../../lib/ipc/pool-model";
import { useApps } from "../../lib/apps";
import { sessionNames, shortName } from "../../lib/session-titles";
import { nodeTitles, type NodeTitle } from "../../pages/pool/node-title";
import type { PoolInfo } from "../../lib/ipc/pools";
import { doneNewPoolRequest, heldOut, needWords, onNewPoolRequest, poolIdsOf, poolNeedCount, refreshPools, roleOf, scopeLabel, takeNewPoolRequest, usePools, warmPool, type NewPoolRequest } from "../../lib/pools";
import { sessionState } from "../../lib/rail-items";
import { NewPool } from "./NewPool";
import { miniTeam, PoolMini, withoutBareWork, withoutHeld } from "./PoolMini";
import { poolMembers } from "../../lib/ipc/pools";
import { useMemberLabel } from "../../pages/pool/pool-page-reads";
import { DeletePool, PoolCard, RenamePool } from "./PoolCard";
import { useVisitOrder } from "./visit-order";

/** X2: how many of the first cards' pools are read ahead, and when. */
const WARM_FIRST = 4;
const WARM_AFTER_MS = 250;

/** Cards a page shows; Show more adds as many (AJ-E2807 R2: paged past 24). */
export const CARDS_PAGE = 24;

/** A name for a new pool no other pool has ("New pool", "New pool 2"…). */
export function newPoolName(taken: string[]): string {
  const names = new Set(taken.map((name) => name.toLowerCase()));
  for (let n = 1; ; n += 1) {
    const name = n === 1 ? "New pool" : `New pool ${n}`;
    if (!names.has(name.toLowerCase())) return name;
  }
}

/** The cards and their order (AJ-E2807 R2): the pools that ask you
 * first, then by their latest activity; then your pools, the projects'
 * pools with open sessions, the rest that hold any. A project's pool with
 * no one in it waits until it has someone: the list's `listed` flag. */
export function cardOrder(
  pools: PoolInfo[],
  open: ReadonlyMap<string, number>,
  asks: ReadonlyMap<string, number> = new Map(),
  recent: ReadonlyMap<string, number> = new Map(),
): PoolInfo[] {
  const rank = (pool: PoolInfo) => (pool.kind === "user" ? 0 : (open.get(pool.id) ?? 0) > 0 ? 1 : 2);
  const asking = (pool: PoolInfo) => ((asks.get(pool.id) ?? 0) > 0 ? 0 : 1);
  return pools
    .map((pool, index) => ({ pool, index }))
    // 0.5.6: the app's one rule (`pools::is_listed`), shared with Bot; a
    // session opened since the list was read shows its pool at once.
    .filter(({ pool }) => pool.listed || (open.get(pool.id) ?? 0) > 0)
    .sort((a, b) => asking(a.pool) - asking(b.pool) || (recent.get(b.pool.id) ?? 0) - (recent.get(a.pool.id) ?? 0) || rank(a.pool) - rank(b.pool) || a.index - b.index)
    .map(({ pool }) => pool);
}

/** A card's line: "3 sessions · 1 needs you · 2 tasks moving", or quiet.
 * It counts the pool's sessions (`PoolInfo.members`), as its header does
 * ("3 sessions open in AI Juggler"): a pool's members are its rows (an
 * Account, an App), and the rc33 P5 walk read "0 members" on a pool whose
 * Account member was there, with no session started yet. */
export function cardWords(sessions: number, asks: number, moving: number): string {
  const parts = [`${sessions} ${sessions === 1 ? "session" : "sessions"}`];
  if (asks > 0) parts.push(needWords(asks));
  if (moving > 0) parts.push(`${moving} ${moving === 1 ? "task" : "tasks"} moving`);
  if (asks === 0 && moving === 0 && sessions > 0) parts.push("quiet");
  return parts.join(" · ");
}

function SkeletonCards(): JSX.Element {
  return (
    <PageGrid min={280} testId="pools-loading">
      {Array.from({ length: 3 }, (_, n) => (
        <output key={n} className="flex flex-col gap-3 rounded-card border border-hairline bg-surface p-3" aria-label="Reading the pools">
          <span className="h-[92px] rounded-lg bg-skeleton motion-safe:animate-pulse" />
          <span className="h-4 w-2/3 rounded bg-skeleton motion-safe:animate-pulse" />
          <span className="h-3 w-1/2 rounded bg-skeleton motion-safe:animate-pulse" />
        </output>
      ))}
    </PageGrid>
  );
}

/** A pool member's name on its card's thumbnail: a session's title, or
 * a broad member's name as the canvas says it (`label`; SK-9: an Account
 * member read "An Account" where the canvas said "Personal"). A session
 * is looked up among every session the app knows, ended ones too, as the
 * pool's canvas names it (F-rc3f-6: once the Lead's session ended, the
 * card, which looked among the pool's open sessions only, drew it as
 * "sess-731993261005 · Lead"). Everyone is the thumbnail's own word. */
function memberNameOf(label: (member: string) => string): (ref: string, sessions: readonly InstanceInfo[], titles?: ReadonlyMap<string, NodeTitle>) => string {
  return (ref, sessions, titles) => {
    if (ref.startsWith("session:")) {
      const id = ref.slice("session:".length);
      const title = titles?.get(id);
      if (title) return title.title;
      const session = sessions.find((one) => one.id === id);
      return session ? shortName(session) : "";
    }
    return ref === "all" ? "" : label(ref);
  };
}

/** R6 (the 0.5.0 re-walk): a card's sessions as the pool's diagram titles
 * them (`nodeTitles`): the name, told apart by a number where two still
 * read alike, and when it started on its own line. P11's A card drew
 * "web · started 1…" twice, cut where the twins differ. */
export function cardTitles(members: readonly InstanceInfo[], names: ReadonlyMap<string, string>, now: number = Date.now()): Map<string, NodeTitle> {
  const once = [...new Map(members.map((session) => [session.id, session] as const)).values()];
  return nodeTitles(
    once.map((session) => ({ id: session.id, session, card: { task: { value: null } } })),
    now,
    names,
  );
}

/** The members a card reads of its pool (its mini team's sessions). */
const CARD_MEMBERS = 24;

export function PoolsScreen({ sessions, projects, accounts }: { sessions: InstanceInfo[]; projects: ProjectInfo[]; accounts: AccountInfo[] }): JSX.Element {
  const pools = usePools();
  // AJ-E1552: the cards' skeleton only while the pools are read, then an
  // error with Retry; no pool with anyone in it is the screen's own words.
  const [round, setRound] = useState(0);
  const poolsRead = useReadState(pools, "the pools", { error: usePoolsFailure(), round, isEmpty: () => false });
  const host = useActionHost();
  const messageNeeds = useMessageNeeds();
  const taskNeeds = useTaskNeeds();
  const [shown, setShown] = useState(CARDS_PAGE);
  const [wizard, setWizard] = useState<NewPoolRequest | false>(false);
  // A project's "Keep it apart…" (and any other door) opens it here.
  useEffect(() => {
    const take = () => {
      const request = takeNewPoolRequest();
      if (request) setWizard(request);
    };
    take();
    return onNewPoolRequest(take);
  }, []);
  const [previews, setPreviews] = useState<Map<string, PoolPreviewInfo>>(new Map());
  // D-126 §4d: each shown card's team (its members, their open sessions).
  const [teams, setTeams] = useState<Map<string, PoolRulesInfo>>(new Map());
  // SK48-12: each card's members as its page lists them (its first page),
  // so the card names them as the page does: a member that ended long ago
  // isn't among the sessions the app holds now, and read "A session".
  const [listed, setListed] = useState<Map<string, InstanceInfo[]>>(new Map());
  const apps = useApps(accounts);
  const memberName = memberNameOf(useMemberLabel(accounts, sessions));
  const names = useMemo(() => sessionNames(sessions), [sessions]);

  // Each open session (what the rail holds), by its pool.
  const byPool = useMemo(() => {
    const out = new Map<string, InstanceInfo[]>();
    for (const session of sessions) {
      if (sessionState(session).state === "ended") continue;
      for (const id of poolIdsOf(pools, session)) out.set(id, [...(out.get(id) ?? []), session]);
    }
    return out;
  }, [sessions, pools]);
  const open = useMemo(() => new Map([...byPool].map(([id, list]) => [id, list.length])), [byPool]);
  const asksOf = (poolId: string) => poolNeedCount(poolId, messageNeeds, taskNeeds, byPool.get(poolId) ?? []);
  const asks = new Map((pools?.pools ?? []).map((pool) => [pool.id, asksOf(pool.id)]));
  const recent = new Map([...byPool].map(([id, list]) => [id, Math.max(0, ...list.map((row) => row.last_activity_ms ?? row.started_at_ms))]));
  // F-rc3g-14: in that order when the screen opens, then held for the visit.
  const ordered = useVisitOrder(cardOrder(pools?.pools ?? [], open, asks, recent), pools !== null);
  const [renaming, setRenaming] = useState<PoolInfo | null>(null);
  const [deleting, setDeleting] = useState<PoolInfo | null>(null);
  const cardHost = { renamePool: setRenaming, deletePool: setDeleting };
  const visible = ordered.slice(0, shown);
  // 0.5.6: Bot is told this screen and the pools it lists, in its order.
  useBotHere({ screen: "Pools", filter: null, about: null, visible: ordered.slice(0, HERE_MAX).map((pool) => hereRef("pool", pool.id, pool.name)) });
  const visibleKey = visible.map((pool) => pool.id).join("|");
  // Positions and tasks moving, for the cards shown; again when tasks move.
  useEffect(() => {
    if (!visibleKey) return;
    let alive = true;
    const ids = visibleKey.split("|");
    const read = () => {
      void poolCanvasPreviews(ids).then(
        (rows) => alive && setPreviews(new Map(rows.map((row) => [row.pool_id, row]))),
        () => undefined,
      );
      void Promise.all(ids.map((id) => poolRules(id).catch(() => null))).then((rows) => alive && setTeams(new Map(rows.flatMap((row) => (row ? [[row.pool_id, row] as const] : [])))));
      void Promise.all(
        ids.map((id) =>
          poolMembers(id, { cursor: null, limit: CARD_MEMBERS }).then(
            (page) => [id, page.items.map((row) => row.session)] as const,
            () => [id, [] as InstanceInfo[]] as const,
          ),
        ),
      ).then((rows) => alive && setListed(new Map(rows)));
    };
    read();
    const off = onTasksChanged(read);
    return () => {
      alive = false;
      off();
    };
  }, [visibleKey]);

  // X2: the first cards' pools are read ahead once the screen has painted,
  // in idle time and one after another, so a click paints at once without
  // a hover first (a keyboard, a quick click).
  useEffect(() => {
    const first = visibleKey ? visibleKey.split("|").slice(0, WARM_FIRST) : [];
    const timer = window.setTimeout(() => {
      void first.reduce<Promise<void>>((before, id) => before.then(() => warmPool(id)), Promise.resolve());
    }, WARM_AFTER_MS);
    return () => window.clearTimeout(timer);
  }, [visibleKey]);

  return (
    <Page
      title="Pools"
      subtitle="Teams of your AI sessions. Open one to watch it, answer it and change it on its diagram."
      actions={
        <Button variant="primary" onClick={() => setWizard({ template: "blank", project: null })} data-testid="pools-new">
          <IconPlus width={15} height={15} aria-hidden="true" className="mr-1.5" />
          New pool
        </Button>
      }
      testId="pools-screen"
    >
      {wizard && (
        <NewPool
          sessions={sessions}
          projects={projects}
          accounts={accounts}
          project={wizard.project}
          startWith={wizard.template}
          fromProject={wizard.project !== null && wizard.template === "blank"}
          onClose={() => {
            doneNewPoolRequest();
            setWizard(false);
          }}
        />
      )}
      {pools === null ? (
        <LoadingState
          state={poolsRead.state}
          slow={poolsRead.slow}
          what="the pools"
          skeleton={<SkeletonCards />}
          empty={null}
          onRetry={() => {
            setRound((was) => was + 1);
            void refreshPools();
          }}
        >
          {null}
        </LoadingState>
      ) : (
        <>
          <PageGrid min={280} fill testId="pools-cards">
            {visible.map((pool) => {
              const members = byPool.get(pool.id) ?? [];
              const preview = previews.get(pool.id);
              const known = [...(listed.get(pool.id) ?? []), ...sessions];
              const titles = cardTitles([...(listed.get(pool.id) ?? []), ...members], names);
              const team = miniTeam(withoutBareWork(withoutHeld(teams.get(pool.id) ?? null, (id) => heldOut(pools, id, pool.id))), members.slice(0, CARD_MEMBERS), (id) => roleOf(pools, id, pool.id), { apps: apps ?? [], sessions: known }, (ref) => memberName(ref, known, titles), (ref) => (ref.startsWith("session:") ? (titles.get(ref.slice("session:".length))?.when ?? null) : null));
              return (
                <PoolCard key={pool.id} pool={pool} local={cardHost} onOpen={() => host.openPool?.(pool.id)}>
                  <PoolMini lead={team.lead} members={team.members} known={teams.has(pool.id)} />
                  <span className="flex min-w-0 items-baseline gap-2 pr-6">
                    {/* F-rc3g-7: a pool by its one name, as its page, a session's
                        Pools tab and the agents' tools say it ("web · all
                        sessions (in lab)"), never "web" alone. */}
                    <span className="truncate text-body font-semibold text-ink" data-testid="pool-card-name">{pool.name}</span>
                    <span className="min-w-0 truncate text-label text-muted" data-testid="pool-card-scope">
                      {pool.kind === "default" ? (pool.project_id ? "Project pool" : "") : scopeLabel(pool, projects)}
                    </span>
                  </span>
                  {/* AJ-E3605 (D-117): a pool that waits on you says so once, its amber mark beside ink words. */}
                  <span className={"flex items-center gap-1.5 text-meta " + ((asks.get(pool.id) ?? 0) > 0 ? "text-ink" : "text-muted")} data-testid="pool-card-words" data-level={(asks.get(pool.id) ?? 0) > 0 ? 2 : 0}>
                    {(asks.get(pool.id) ?? 0) > 0 && <span aria-hidden="true" className="level-mark" data-level={2} />}
                    {cardWords(pool.members, asks.get(pool.id) ?? 0, preview?.moving ?? 0)}
                  </span>
                </PoolCard>
              );
            })}
          </PageGrid>
          {ordered.length === 0 && (
            <p className="py-2 text-body text-ink-2" data-testid="pools-empty">
              {projects.length === 0 ? "Pools appear with your first project." : "No pool has anyone in it yet. A project's pool shows here once a session runs in it; New pool makes one of your own."}
            </p>
          )}
          {renaming && <RenamePool pool={renaming} onClose={() => setRenaming(null)} />}
          {deleting && <DeletePool pool={deleting} members={deleting.members} onClose={() => setDeleting(null)} />}
          {ordered.length > shown && (
            <Button variant="ghost" className="self-start" onClick={() => setShown((was) => was + CARDS_PAGE)} data-testid="pools-more">
              Show {Math.min(CARDS_PAGE, ordered.length - shown)} more of {ordered.length - shown}
            </Button>
          )}
        </>
      )}
    </Page>
  );
}
