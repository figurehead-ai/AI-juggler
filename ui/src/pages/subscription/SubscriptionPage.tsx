/**
 * D-62 (AJ-E3205) — an Account's page: one subscription, however many
 * Apps use it. Its limits come first (the account is where limits live),
 * then its Apps, what's open on it and where it works. Tabs: Overview,
 * Apps, Sessions (paged, on any of its folders), Projects, Usage (all of
 * its folders together) and Settings (its name, renewal and fee, set
 * once). No e-mail or id on the page, only its name, organisation and
 * plan (AJ-E3205 R1).
 */
import { RoomChip, useAccountRoomMark } from "../../components/RoomChip";
import { useEffect, useMemo, useState, type JSX, type ReactNode } from "react";
import { Section } from "../../components/charts/ChartCard";
import { IconFolder, IconPlay } from "../../components/usage/controls";
import { IconHistory } from "../../components/icons-places";
import { IconProfiles } from "../../components/icons";
import { Button } from "../../components/primitives";
import { openAccountsList } from "../../lib/accounts-page";
import { useActionHost } from "../../components/ItemMenu";
import { accountColor } from "../../lib/marks";
import { UsageDashboard } from "../../components/usage/Dashboard";
import { Segmented } from "../../components/controls";
import { useRange } from "../../components/usage/useUsage";
import { PageShell, showTab } from "../PageShell";
import { PageHeader } from "../PageHeader";
import { pageTabs } from "../registry";
import { RelatedList } from "../../components/RelatedList";
import { AccountLimits } from "../AccountPage";
import { AccountQuality } from "../account/Quality";
import { AppProjects, MoreLink, ProjectRows, RowList, rowOf, type Shown } from "../app/AppOverview";
import { AccountAppRows } from "./AccountApps";
import { AccountAffects } from "./AccountAffects";
import { AccountSettings } from "./AccountSettings";
import { ChooseChip } from "./TermChoice";
import { hasLiveBackend } from "../../lib/bridge";
import { quotaDisplayAll, type QuotaDisplayData } from "../../lib/ipc/quota";
import type { AccountInfo } from "../../types/generated/AccountInfo";
import type { InstanceInfo } from "../../types/generated/InstanceInfo";
import type { ProjectInfo } from "../../types/generated/ProjectInfo";
import { RelatedPools, usePagePools } from "../../components/RelatedPools";
import { useRelatedCounts, useRelationCounts } from "../../lib/relation-counts";
import { accountApps, accountAppsNow, accountItems, withCounts } from "../../lib/account-items";
import { openHere, useWorkedProjects, type appProjects } from "../../lib/app-items";
import { appByRailKey, useApps, type AppModel } from "../../lib/apps";
import { appByConversation, appByFolder, appKeyOf } from "../../lib/rail-apps";
import { itemsOf, type RailItem } from "../../lib/rail-items";
import { renewalLabel, renewalRowVisible } from "../../lib/renewal";
import { RenewalChip } from "../../components/RenewalChip";
import { RANGE_SEGMENTS } from "../../lib/usage/range";
import { useSeen } from "../../lib/seen";
import { useShownConversations } from "../../lib/shown-apps";
import { accountDisplay, accountLine, accountName, staleSubscriptions, useSubscriptions, type SubscriptionInfo } from "../../lib/subscriptions";
import { PageSkeleton } from "../PageSkeleton";

/** Apps the Overview lists before "All apps". */
const APPS_SHOWN = 5;

type PageProps = {
  id: string;
  sessions: InstanceInfo[];
  projects: ProjectInfo[];
  accounts: AccountInfo[];
  now: number;
  onOpenSession: (id: string) => void;
  onOpenProject: (id: string) => void;
};

export function SubscriptionPage(props: PageProps): JSX.Element {
  const [version, setVersion] = useState(0);
  const all = useSubscriptions(version);
  const sub = all?.find((row) => row.account_id === props.id) ?? null;
  if (all === null) {
    return (
      <PageSkeleton label="Loading this account" testId="account-page-loading" />
    );
  }
  if (!sub) {
    return (
      <div className="flex flex-col items-start gap-3 p-6" data-testid="account-page-gone">
        <p className="text-meta text-ink-2">AI Juggler doesn't know this account now: no app is signed in to it here. It comes back when one is.</p>
        {/* AJ-E3874: never a dead end; the list it was looked for in. */}
        <Button size="sm" variant="secondary" onClick={openAccountsList} data-testid="page-gone-back">
          Show all accounts
        </Button>
      </div>
    );
  }
  const changed = () => {
    staleSubscriptions();
    setVersion((was) => was + 1);
  };
  return <AccountBody {...props} sub={sub} onChanged={changed} />;
}

function AccountBody({ sub, onChanged, sessions, projects, accounts, now, onOpenSession, onOpenProject }: PageProps & { sub: SubscriptionInfo; onChanged: () => void }): JSX.Element {
  const host = useActionHost();
  const apps = useApps(accounts);
  const { conversations } = useShownConversations();
  const seen = useSeen();
  const folderIds = useMemo(() => new Set(sub.profiles.map((profile) => profile.id)), [sub.profiles]);
  const allItems = useMemo(() => itemsOf({ sessions, conversations, projects, seen }), [sessions, conversations, projects, seen]);
  const items = useMemo(() => accountItems(allItems, folderIds), [allItems, folderIds]);
  const knownPlaces = useMemo(() => (apps ?? []).flatMap((app) => (app.place ? [app.place] : [])), [apps]);
  const byConversation = useMemo(() => appByConversation(knownPlaces), [knownPlaces]);
  const byFolder = useMemo(() => appByFolder(knownPlaces), [knownPlaces]);
  // "Instant and paged": its count from the Accounts' list at once; its
  // rows once the Apps are read (a placeholder till then, never empty).
  const known = useMemo(() => accountAppsNow(apps, sub, folderIds), [apps, sub, folderIds]);
  // Walk K1 (0.4.6 RC): each App's sessions on this Account as its
  // Sessions tab counts them (the backend's cache), not the loaded window.
  const appCounts = useRelatedCounts("subscription", sub.account_id, "app");
  const onIt = useMemo(
    () => (apps && known ? withCounts(accountApps(apps, sub, folderIds, allItems, byConversation), appCounts) : null),
    [apps, known, sub, folderIds, allItems, byConversation, appCounts],
  );
  const appCount = known?.ids.length;
  const worked = useWorkedProjects("subscription", sub.account_id, items, projects);
  // Each session's App, by the rail's rule (a session that ended in the
  // Claude app says so, not its tool).
  const appOf = (item: RailItem): AppModel | null => (apps ? appByRailKey(apps, appKeyOf(item, byConversation, byFolder)) : null);
  const name = accountName(sub);
  const open = items.filter(openHere).length;
  // 0.4.1: out of room or low (lib/room-mark, read as every other mark
  // reads it): its header's chip, and the Overview says what that
  // affects (A5).
  // AJ-E3210: its own readings, wherever read (an Account only a Claude
  // app profile is on has no folder of its own).
  const room = useAccountRoomMark(sub);
  // AJ-E3102: Sessions counts what its list pages through (the backend's
  // relation counts); Apps and Projects, what their lists show.
  const related = useRelationCounts("subscription", sub.account_id);
  const sessionsCount = hasLiveBackend() ? related?.sessions.all : items.length;
  // AJ-E3104: the pools its sessions are in.
  const own = useMemo(() => items.flatMap((item) => (item.session ? [item.session] : [])), [items]);
  const pools = usePagePools("subscription", sub.account_id ?? "", own);
  const tabs = useMemo(
    () => pageTabs("subscription", { counts: { apps: appCount, sessions: sessionsCount, projects: worked.length, pools: pools?.length } }),
    [appCount, sessionsCount, worked.length, pools?.length],
  );
  const renewal = renewalLabel(sub.renewal_date, now);
  const facts = [
    // AJ-E3205 R1: named, never by its e-mail or id (the Accounts screen tells them apart).
    accountLine(sub, { email: false }),
    // AJ-E411: a renewal 7 days off or fewer is its chip, not words here.
    renewal && !renewalRowVisible(renewal) ? renewal.text : null,
    sub.fee_usd != null ? `$${sub.fee_usd}/month` : null,
    appCount === undefined ? null : appCount === 1 ? "1 app" : `${appCount} apps`,
    open > 0 ? `${open} ${open === 1 ? "session" : "sessions"}` : null,
  ].filter((part): part is string => !!part);
  const folder = sub.profiles[0]?.id ?? null;
  return (
    <div className="mx-auto flex h-full w-full max-w-[1440px] flex-col" data-testid="account-page" data-account-id={sub.account_id}>
      <PageShell
        kind="subscription"
        subject={sub.account_id ?? sub.key}
        tabs={tabs}
        header={
          <PageHeader
            kind="subscription"
            mark={
              <span className="flex size-8 items-center justify-center rounded-lg bg-surface-2">
                <span aria-hidden="true" className="size-3 rounded-full" style={{ background: accountColor(sub) }} />
              </span>
            }
            name={name}
            chips={
              <>
                {/* 0.4.1: out of room or low, unmistakably (lib/room-mark). */}
                <RoomChip mark={room} size="md" live={open} testId="account-room-chip" />
                <RenewalChip renewal={renewal} />
                <ChooseChip sub={sub} onOpen={() => showTab("settings")} />
              </>
            }
            facts={facts.map((part, index) => (
              <span key={part} className="flex items-center gap-2">
                {index > 0 && <span aria-hidden="true">·</span>}
                <span>{part}</span>
              </span>
            ))}
            actions={
              folder && (
                <Button size="md" variant="primary" onClick={() => window.dispatchEvent(new CustomEvent("aij:new-session", { detail: { accountId: folder } }))} data-testid="account-new-session">
                  New session
                </Button>
              )
            }
          />
        }
        render={(tab, visible) => {
          switch (tab) {
            case "overview":
              return (
                <AccountOverview
                  sub={sub}
                  accounts={accounts}
                  items={items}
                  apps={onIt}
                  projects={worked}
                  now={now}
                  rows={(list) => shown(list, now, onOpenSession, host, appOf)}
                  onOpenProject={onOpenProject}
                  affects={room && <AccountAffects mark={room} folders={folderIds} open={items.filter(openHere)} rows={(list) => shown(list, now, onOpenSession, host, appOf)} host={host} sessions={sessions} now={now} />}
                />
              );
            case "apps":
              return (
                <div className="w-full max-w-content rounded-xl bg-surface px-2 py-2" data-testid="account-apps-tab">
                  <AccountAppRows apps={onIt} now={now} />
                </div>
              );
            case "sessions":
              return (
                <RelatedList
                  listKey={`account-sessions:${sub.account_id}`}
                  anchor={{ subscription_id: sub.account_id }}
                  local={() => items.flatMap((item) => rowOf(item, Date.now(), onOpenSession, host, appOf(item)) ?? [])}
                  folders={accounts}
                  projects={projects}
                  showProjects
                  teach={{
                    title: `No sessions on ${name} yet`,
                    body: "Sessions in every App signed in to this Account show up here, what needs you first.",
                    action: folder ? { label: "New session", onClick: () => window.dispatchEvent(new CustomEvent("aij:new-session", { detail: { accountId: folder } })) } : undefined,
                  }}
                  onOpenSession={onOpenSession}
                  searchLabel={`Search ${name}'s sessions`}
                />
              );
            case "projects":
              return <AppProjects projects={worked} sessions={items.length} now={now} onOpenProject={onOpenProject} />;
            case "pools":
              return (
                <RelatedPools
                  pools={pools}
                  teach={{ title: `No pools hold ${name}'s sessions yet`, body: "A session you start from AI Juggler in one of its Apps joins its project's own pool and shows here." }}
                />
              );
            case "usage":
              return visible ? <AccountUsageTab name={name} folders={[...folderIds]} accounts={accounts} /> : null;
            case "settings":
              return <AccountSettings sub={sub} now={now} onChanged={onChanged} />;
            default:
              return null;
          }
        }}
      />
    </div>
  );
}

function shown(list: RailItem[], now: number, onOpenSession: (id: string) => void, host: ReturnType<typeof useActionHost>, appOf: (item: RailItem) => AppModel | null): Shown[] {
  return list.flatMap((item) => {
    const row = rowOf(item, now, onOpenSession, host, appOf(item));
    return row ? [{ row, project: item.projectId ? { id: item.projectId, name: item.project } : null }] : [];
  });
}

/** Its limits first, then its Apps, what's open on it, what was last
 * used, and where it works. Out of room or low, what that affects leads
 * (A5), and holds what's open: each session once on the page. */
function AccountOverview({
  sub,
  accounts,
  items,
  apps,
  projects,
  now,
  rows,
  onOpenProject,
  affects,
}: {
  sub: SubscriptionInfo;
  accounts: AccountInfo[];
  items: RailItem[];
  /** `null` while they're read. */
  apps: ReturnType<typeof accountApps> | null;
  projects: ReturnType<typeof appProjects>;
  now: number;
  rows: (list: RailItem[]) => Shown[];
  onOpenProject: (id: string) => void;
  /** What being out of room or low affects (A5); `null` with room. */
  affects: ReactNode;
}): JSX.Element {
  const limits = useLimitsFolder(sub, accounts);
  const open = items.filter(openHere);
  const recent = items.filter((item) => !openHere(item)).slice(0, 5);
  return (
    <div className="@container flex w-full max-w-content flex-col gap-grid" data-testid="account-overview">
      {affects}
      {/* AJ-E3205 R3: nothing read, a door to measuring (its App's Settings) where it can be switched on. */}
      {/* D-117: low or out, What this affects (above) is the page's loud
          copy; its limits keep the room's colour, in calm words. */}
      {limits && <AccountLimits account={limits} now={now} tone="colour" measure />}
      <AccountQuality folders={sub.profiles.map((profile) => profile.id)} />
      <Section
        title="Its apps"
        icon={<IconProfiles width={16} height={16} />}
        sub={apps && apps.length > 1 ? "they share these limits" : undefined}
        actions={apps && apps.length > APPS_SHOWN ? <MoreLink label="All apps" onOpen={() => showTab("apps")} testId="account-all-apps" /> : undefined}
        testId="account-apps-top"
      >
        <AccountAppRows apps={apps && apps.slice(0, APPS_SHOWN)} now={now} compact />
      </Section>
      <div className={"grid grid-cols-1 gap-grid" + (affects ? "" : " @min-[900px]:grid-cols-2")}>
        {!affects && (
          <Section title="Running" icon={<IconPlay />} sub={open.length > 0 ? `${open.length} ${open.length === 1 ? "session" : "sessions"}` : undefined} testId="account-open">
            <RowList rows={rows(open)} empty="No sessions on this account now." within="account" />
          </Section>
        )}
        <Section title="Last used" icon={<IconHistory />} actions={items.length > open.length + recent.length ? <MoreLink label="All sessions" onOpen={() => showTab("sessions")} testId="account-all-sessions" /> : undefined} testId="account-recent">
          <RowList rows={rows(recent)} empty={items.length === 0 ? "No sessions on it yet." : "Every session on it is running now."} within="account" />
        </Section>
      </div>
      {items.length > 0 && (
        <Section title="Projects" icon={<IconFolder />} sub="where it works, most recent first" actions={projects.length > 5 ? <MoreLink label="All projects" onOpen={() => showTab("projects")} testId="account-all-projects" /> : undefined} testId="account-projects-top">
          <ProjectRows projects={projects.slice(0, 5)} now={now} onOpenProject={onOpenProject} />
        </Section>
      )}
    </div>
  );
}

/** The folder whose reading speaks for the account: the freshest
 * measured one, else its first (accountDisplay's rule). */
function useLimitsFolder(sub: SubscriptionInfo, accounts: AccountInfo[]): AccountInfo | null {
  const [displays, setDisplays] = useState<QuotaDisplayData[]>([]);
  useEffect(() => {
    let alive = true;
    void quotaDisplayAll().then((rows) => alive && setDisplays(rows), () => null);
    return () => {
      alive = false;
    };
  }, [sub.key]);
  const id = accountDisplay(sub, displays)?.account ?? sub.profiles[0]?.id;
  return accounts.find((account) => account.id === id) ?? null;
}

/** All of its folders' usage, as one. */
function AccountUsageTab({ name, folders, accounts }: { name: string; folders: string[]; accounts: AccountInfo[] }): JSX.Element {
  const [range, setRange] = useRange("subscription");
  return (
    <section aria-label="Usage" className="flex flex-col gap-3" data-testid="account-usage">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h3 className="text-section text-ink">Usage on {name}</h3>
        <Segmented label="Range" segments={RANGE_SEGMENTS} value={range} onChange={setRange} />
      </div>
      <UsageDashboard kind="profile" scope={{ profiles: folders }} range={range} accounts={accounts.filter((account) => folders.includes(account.id))} testId="account-usage-dashboard" />
    </section>
  );
}
