/**
 * D-25, AJ-E2105; D-118 (AJ-E3701, AJ-E3702) — Home: what needs you, what
 * happened, and your apps and their room, in one glance.
 *
 * For someone with an Account, two columns under a fixed head that scroll
 * on their own (lib/home-layout): on the left, the open needs pinned on
 * top ("Needs you now", each loud once there), then the activity feed,
 * newest first, rolled up, with the away digest at the last look; on the
 * right, Your apps, each App with its Account's runway (0.5.8: one card,
 * where "Runway by account" said much of it again). Below 860 px of main
 * area the right column folds to its edge beside the feed. The head's
 * title is in ink: the pinned zone's count carries the colour (D-117). No Account yet: today's welcome and first run.
 *
 * The cards are a registry (screens/home-cards). Keys (AJ-E1005 Req.3):
 * J/K or the arrows move between rows, Enter opens, A runs the row's
 * action; r, h, s and e as the ? sheet says. The ledger-degraded banner
 * sits over both columns.
 */
import { ListBuilding } from "../components/ListBuilding";
import { useKeys } from "../lib/use-keys";
import { useHomeKeys } from "../lib/use-home-keys";
import { useResource } from "../lib/use-resource";
import { useReviewList } from "../lib/home-review";
import { useCallback, useEffect, useMemo, useRef, useState, type JSX } from "react";
import { runwayMark, runwayOf } from "../components/AccountRunway";
import { useMachineLevel, type ThisMacInfo } from "../lib/machine";
import { LegendPopover } from "../components/LegendPopover";
import { sessionLabel } from "../lib/stop";
import { HomeLoading } from "./HomeLoading";
import { Welcome } from "../components/Welcome";
import { useKnownPlaces } from "../lib/places";
import { HomeFeed } from "../components/HomeFeed";
import { useHomeLayout } from "../lib/home-layout";
import { SidePanelToggle } from "../components/SidePanelToggle";
import { HomeApps } from "../components/HomeApps";
import { HomeColumns } from "./HomeColumns";
import { openFeedItem, railRowOf } from "../lib/feed-open";
import { useActionHost } from "../components/ItemMenu";
import { usePools } from "../lib/pools";
import { useScrollMemory } from "../lib/scroll-memory";
import { shortName } from "../lib/session-titles";
import type { FeedItemInfo } from "../lib/ipc/feed";
import { floodHeading, headCount, needsHeading, needsParts } from "../lib/home-needs";
import { itemsOf, openNow } from "../lib/rail-items";
import { useNoticeSummary } from "../lib/notices-store";
import { homeCounts, runningNow } from "../lib/home-counts";
import { isSnoozed } from "../lib/railview";
import { useShownConversations } from "../lib/shown-apps";
import { useSeen } from "../lib/seen";
import { homeNeedsOf, listedOnly, notSnoozed, useBackendNeeds, useRailSnoozes, useSnoozedSubjects } from "../lib/needs-you";
import { capTitle, useCapNeeds } from "../components/BudgetNeeds";
import { useMessageNeeds } from "../lib/ipc/messages";
import { useTaskNeeds } from "../lib/ipc/tasks";
import { showToast } from "../components/Toast";
import { accountLoginState } from "../lib/ipc/accounts";
import { dashboardStats } from "../lib/ipc/instances";
import { errorText, signedIn } from "../lib/bridge";
import { instanceMarkReviewed, instanceUnmarkReviewed, parkedResume } from "../lib/ipc/park";
import { instanceArchive, instanceUnarchive } from "../lib/ipc/session-history";
import { terminalSpawnLogin } from "../lib/ipc/terminal-io";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import { useQuotaDisplays } from "../lib/kept-reads";
import { accountNameOf, useSubscriptions, type SubscriptionInfo } from "../lib/subscriptions";
import { HomeCards, type HomeCardContext } from "./home-cards";
import { placeOf } from "../lib/project-words";
import { TextBone } from "../components/skeleton";

const NEEDS = ["waiting_user", "stuck", "quota_blocked", "failed"] as const;
type Need = (typeof NEEDS)[number];
export { toReview } from "../lib/home-review";

/** A session's need, from the status or the attention flag; a limit that
 * has reset since is none (AJ-E2312 1). */
export function needOf(session: InstanceInfo): Need | null {
  const isNeed = (word: string | null): word is Need => NEEDS.some((need) => need === word);
  if (session.needs_attention === "limit_reset") return null;
  if (isNeed(session.status)) return session.status;
  return isNeed(session.needs_attention) ? session.needs_attention : null;
}

/** What's wrong, in a sentence, and the one action. A limit is the
 * Account's (D-62), so it's named by the Account (`accounts`, as read);
 * a folder in none keeps its own name. */
export function needWords(need: Need, session: InstanceInfo, accounts?: readonly SubscriptionInfo[] | null): { what: string; action: string } {
  switch (need) {
    case "waiting_user":
      return { what: "Waiting for your reply", action: "Open" };
    case "stuck":
      return { what: "Looks stuck — no progress for a while", action: "Take a look" };
    case "quota_blocked":
      return { what: `${accountNameOf(accounts, session.account_id, session.account_label)} hit its limit`, action: "Switch account…" };
    case "failed":
      return { what: "Stopped with an error", action: "See what happened" };
  }
}

export { placeOf };


export function HomeScreen({
  sessions,
  accounts,
  projects,
  now,
  onOpenSession,
  onNewSession,
  onAddAccounts,
  onFreshAccount,
  onLimit,
  openLoginTerminal,
  onAccountsChanged,
  onChanged,
  thisMac: given,
  onOpenCleanup,
  onOpenThisMac,
  onOpenUsage,
  loading = false,
}: {
  /** AJ-E1503: the first load hasn't answered yet (placeholders). */
  loading?: boolean;
  sessions: InstanceInfo[];
  accounts: AccountInfo[];
  projects: ProjectInfo[];
  now: number;
  onOpenSession: (id: string) => void;
  onNewSession: () => void;
  onAddAccounts: () => void;
  /** AJ-E1524: the welcome's "Add a fresh account" (first run otherwise). */
  onFreshAccount?: () => void;
  /** D-25: a session stopped by its limit opens the decision dialog. */
  onLimit?: (id: string) => void;
  /** D-25: an account that needs its sign-in is a "Needs you" item; its
   * Sign in opens the vendor's own login in an embedded terminal. */
  openLoginTerminal?: (id: string, title: string, options?: { account?: string }) => void;
  /** Called when a sign-in started here completes (the app refreshes). */
  onAccountsChanged?: () => void;
  /** A row's action changed a session (resumed, marked reviewed). */
  onChanged?: () => void;
  /** E14: This Mac (the app's one subscription; `null` before the first sample). */
  thisMac?: ThisMacInfo | null;
  /** E14: opens Cleanup (This Mac's leftovers line). */
  onOpenCleanup?: () => void;
  /** AJ-E1528: the This Mac page. */
  onOpenThisMac?: () => void;
  /** AJ-E3704 W10: the Usage page (a day's usage in the feed). */
  onOpenUsage?: () => void;
  /** ⌘K's search (the shell's). */
  onSearch?: () => void;
}): JSX.Element {
  const macLevel = useMachineLevel(given); // AJ-E813: the level alone
  const actionKeys = useKeys("home-action");
  // 0.0.11 walk (Q3): a tool without a limits feed says so in its row.
  // The runways kept from the last read (any screen's) show at once; read
  // again on opening, each half minute, and when an account comes or goes.
  const { displays: quota, known: quotaKnown } = useQuotaDisplays({ version: accounts.length });
  // D-62: limits are the Accounts' (one read, shared and cached).
  const subscriptions = useSubscriptions();
  // AJ-E2502, D-49: Needs you is the backend's (the bell shows the same
  // count); caps, messages and tasks keep their own rows and controls.
  const needsNow = useBackendNeeds();
  const [snooze] = useRailSnoozes();
  // AJ-E3104: the bell's count leaves snoozed ones out; so do these.
  const snoozedNow = useSnoozedSubjects(now);
  const capsRead = useCapNeeds(); // AJ-E1514
  const messagesRead = useMessageNeeds();
  const tasksRead = useTaskNeeds();
  const shownRows = useMemo(() => listedOnly(needsNow.subjects, notSnoozed(snoozedNow, { caps: capsRead.caps, messages: messagesRead, tasks: tasksRead })), [capsRead.caps, messagesRead, tasksRead, snoozedNow, needsNow.subjects]);
  const capNeeds = useMemo(() => ({ ...capsRead, caps: shownRows.caps }), [capsRead, shownRows.caps]);
  const { messages: messageNeeds, tasks: taskNeeds } = shownRows;
  const seen = useSeen();
  const finishedToday = useNoticeSummary()?.digest.finished ?? 0;
  // AJ-E501: process tracking degraded — said here, only when it is.
  const ledgerDegraded = useResource("dashboard-stats", dashboardStats).data?.ledger_degraded === true;
  const [busy, setBusy] = useState<string | null>(null);
  const host = useActionHost();
  const pools = usePools();
  const [layout, measure] = useHomeLayout();
  const feedScroll = useScrollMemory("home-feed", { active: true });
  const feedBox = useRef<HTMLElement | null>(null);
  const scroller = useCallback(() => feedBox.current, []);
  // Set when Mark reviewed or Resume starts; the parent's refresh can
  // remove the row a moment later, so it holds for a few seconds.
  const restoreUntil = useRef(0);
  // AJ-E2910: Mark all reviewed (every one on the list, not only those
  // shown), one call and one Undo; e archives an ended row, with Undo.
  const archive = async (session: InstanceInfo) => {
    const label = sessionLabel(session, projects);
    try {
      await instanceArchive(session.id);
      showToast({ id: `archive:${session.id}`, message: `${label}: archived — nothing deleted.`, actionBelow: true, undo: { onUndo: async () => { await instanceUnarchive(session.id); onChanged?.(); } } });
      onChanged?.();
    } catch (cause) {
      showToast({ tone: "error", message: `${label}: ${errorText(cause)}` });
    }
  };
  const act = useCallback(
    async (session: InstanceInfo, what: "resume" | "reviewed") => {
      restoreUntil.current = Date.now() + 3000;
      setBusy(session.id);
      try {
        const label = sessionLabel(session, projects);
        if (what === "resume") {
          await parkedResume(session.id);
          showToast({ message: `Resumed ${label}.` });
        } else {
          await instanceMarkReviewed(session.id);
          // AJ-E1503: Undo puts it back on the list.
          showToast({
            id: `reviewed:${session.id}`,
            message: `Marked ${label} reviewed.`,
            undo: {
              onUndo: async () => {
                await instanceUnmarkReviewed(session.id);
                onChanged?.();
              },
              done: `${label} is back on the list.`,
            },
          });
        }
        onChanged?.();
      } catch (cause) {
        showToast({ tone: "warning", message: `${session.account_label}: ${errorText(cause)}` });
      } finally {
        setBusy(null);
      }
    },
    [onChanged, projects],
  );

  // AJ-E1005 Req.3, AJ-E2910: Home's row keys (lib/use-home-keys).
  const keys = useHomeKeys({ busy, restoreUntil, onOpenSession, onArchive: (id) => {
    const session = sessions.find((one) => one.id === id);
    if (session) void archive(session);
  } });

  // AJ-E2105: the rail's own list (its Needs you, its places), with the
  // apps turned off in Settings left out.
  const { conversations, hidden: hiddenApps } = useShownConversations();
  const known = useKnownPlaces(); // ADR-0032: Needs you names each session by the App that owns it
  const items = useMemo(
    () => itemsOf({ sessions: sessions.filter((s) => !s.parked), conversations, projects, seen, snoozed: (row) => isSnoozed(row, snooze, now), needOf: needsNow.needOf }),
    [sessions, conversations, projects, seen, snooze, now, needsNow.needOf],
  );
  const byId = useMemo(() => new Map(sessions.map((session) => [session.id, session])), [sessions]);
  // D-118: a session in the feed is named as every list names it.
  const nameOf = useCallback((item: FeedItemInfo) => {
    const session = item.target.session_id ? byId.get(item.target.session_id) : undefined;
    return session ? shortName(session, now) : null;
  }, [byId, now]);
  const parked = sessions
    .filter((s) => s.parked)
    .sort((a, b) => (a.parked_resets_at_ms ?? Number.MAX_SAFE_INTEGER) - (b.parked_resets_at_ms ?? Number.MAX_SAFE_INTEGER));
  // F-K2-7a (0.4.6): every one to review (the backend's count), not only
  // those the app holds; Mark all marks every one, its Undo that batch.
  const toPick = useReviewList(sessions, now, false);
  const reviewAll = async () => {
    try {
      const done = await toPick.markAll();
      showToast({ id: "reviewed:all", message: `Marked ${done.count} reviewed.`, undo: { onUndo: async () => { await done.undo(); onChanged?.(); }, done: "They're back on the list." } });
      onChanged?.();
    } catch (cause) {
      showToast({ tone: "error", message: `Couldn't mark them reviewed: ${errorText(cause)}` });
    }
  };
  // D-25: Sign in opens the Provider's own sign-in straight away (first run's
  // rule); the row then says where to finish it.
  const [signingIn, setSigningIn] = useState<string | null>(null);
  const [signInError, setSignInError] = useState<string | null>(null);
  // Every 2 s while waiting (the login-queue rule): the row clears the
  // moment the sign-in completes, even if its terminal stays open.
  useEffect(() => {
    if (!signingIn) return;
    let alive = true;
    const timer = window.setInterval(() => {
      void accountLoginState(signingIn).then(
        (state) => {
          if (alive && signedIn(state)) {
            setSigningIn(null);
            onAccountsChanged?.();
          }
        },
        () => null,
      );
    }, 2000);
    return () => {
      alive = false;
      window.clearInterval(timer);
    };
  }, [signingIn, onAccountsChanged]);
  const startSignIn = (account: AccountInfo) => {
    setSignInError(null);
    setSigningIn(account.id);
    void terminalSpawnLogin(account.id).then(
      (terminal) => openLoginTerminal?.(terminal.id, `Sign in · ${account.label}`, { account: account.id }),
      (cause) => setSignInError(errorText(cause)),
    );
  };
  // The one runway decides, a tool that doesn't report its limits
  // included (the backend's unavailable reason, from the same capability).
  const firstLoad = loading && accounts.length === 0 && sessions.length === 0;
  const runway = accounts.map((account) => ({
    account,
    ...runwayOf(quota.find((q) => q.account === account.id), sessions.filter((s) => s.account_id === account.id)),
  }));

  // AJ-E1503 Req.4 / AJ-E1552: rows shaped like Home's, then Still loading.
  if (firstLoad) return <HomeLoading />;

  // AJ-E1524: a new install is welcomed — what it's for, what's on this
  // Mac, the way in.
  if (accounts.length === 0) {
    // J33: Home's scroller runs edge to edge; the welcome keeps its room.
    return (
      <div className="p-5">
        <Welcome onGetStarted={onAddAccounts} onFreshAccount={onFreshAccount ?? onAddAccounts} />
      </div>
    );
  }

  const allNeeds = homeNeedsOf(needsNow.rows, items, accounts, sessions, macLevel, now, known ?? []);
  // The heading counts the rows it sits over (the 0.2 walk, F4: "2
  // sessions need you" over four rows): the backend's needs Home lists,
  // and the caps, agents' messages and tasks with their own rows.
  const { count: needCount, notes } = headCount(allNeeds, capNeeds.caps.length + messageNeeds.length + taskNeeds.length);
  // AJ-E3602 R5: past five, the title names them by kind, as the rail's
  // heads do ("7 need you: 1 stopped with an error, 4 ask, 2 probably stuck").
  const flood = needCount > 0 ? floodHeading(allNeeds, { caps: capNeeds.caps.length, messages: messageNeeds.length, tasks: taskNeeds.length }) : null;
  const calmHeadline = needsHeading(needCount, {
    // 0.3.2: one carrying on with its credits hasn't run out. D-62: the
    // room is the Account's, so it's named once by it, however many of
    // its folders show it.
    runOut: [...new Set(runway.filter((r) => r.left === 0 && !r.credits).map((r) => accountNameOf(subscriptions, r.account.id, r.account.label)))],
    running: items.some((item) => item.live && item.state === "working") || items.some(openNow),
    anything: sessions.length + conversations.length > 0, known: needsNow.known,
  });
  const headline = flood ? `${calmHeadline}: ${flood}` : calmHeadline;
  const checking = needCount === 0 && !needsNow.known;
  // The heading's parts, said with it (its visible words are one count;
  // in a flood its kinds are visible, so nothing more is said).
  const parts = needCount > 0 && !flood ? needsParts(allNeeds, { caps: capNeeds.caps.map(capTitle), messages: messageNeeds.length, tasks: taskNeeds.length }) : [];
  const counts = homeCounts({ open: items.filter(openNow).length, finishedToday, toReview: notes, inactive: items.filter((item) => item.inactive).length, hidden: hiddenApps });
  // D-118: the feed (its handlers are Home's: the session's page, Mark
  // reviewed as Home marks it, the rail's row for ↗).
  const feed = (
    <HomeFeed
      stacked={false}
      now={now}
      // Filled only once the needs are read and none waits (D-118: else the
      // first pinned need holds the one fill; an unread list counts as one).
      quiet={needsNow.known && allNeeds.length + capNeeds.caps.length + messageNeeds.length + taskNeeds.length === 0}
      scroller={scroller} running={runningNow(sessions)} needsShown={needCount}
      nameOf={nameOf}
      facets={{ projects, accounts, subscriptions, pools }}
      toReview={toPick.total}
      onReviewAll={() => void reviewAll()}
      onNewSession={onNewSession}
      onOpenApp={() => document.querySelector<HTMLElement>("[data-testid='home-apps'] li button")?.focus()}
      actions={{
        open: (item) => openFeedItem(item, { host, onOpenSession, onOpenThisMac, onOpenUsage }),
        review: (id) => {
          const session = sessions.find((one) => one.id === id);
          if (session) void act(session, "reviewed");
          else void instanceMarkReviewed(id).then(() => onChanged?.(), (cause) => showToast({ tone: "warning", message: errorText(cause) }));
        },
        railOf: (item) => railRowOf(item, items),
        sessionOf: (id) => items.find((row) => row.session?.id === id) ?? null,
      }}
    />
  );
  // AJ-E2018: the cards themselves are a registry (screens/home-cards).
  const cards: HomeCardContext = {
    sessions, conversations, accounts, projects, subscriptions, now, items, allNeeds, capNeeds, messageNeeds, taskNeeds,
    parked, quota, quotaKnown, ledgerDegraded, needsKnown: needsNow.known, feed, busy, actionKeysAria: actionKeys.aria,
    signingIn, signInError, act, startSignIn, onOpenSession, onNewSession, onLimit, onChanged, onOpenThisMac, onOpenCleanup,
  };

  // J33 (D-169's mock): title, counts and a page banner sit inside the
  // reading column, at its top; edge to edge by its scroller (pages.tsx).
  const head = (
    <>
      <header className="flex shrink-0 flex-col gap-1">
        {/* The side panel's toggle keeps the first line's end; a long title
            (six needs and more, named by kind) wraps beside it, never
            pushing it onto a line of its own. */}
        <div className="flex items-start gap-3">
        <div className="flex min-w-0 flex-1 flex-wrap items-baseline gap-x-3 gap-y-1">
          {/* D-117: the title in ink; the pinned zone's count carries the colour. */}
          <h1 className="text-title text-ink" data-testid="home-heading" aria-busy={checking || undefined}>
            {/* The standing loading rule: before the needs are known the
                heading is its bone; its words are said to readers. */}
            {checking ? (
              <>
                <span className="sr-only">{headline}</span>
                <TextBone size="title" width="w-56" />
              </>
            ) : (
              headline
            )}
            {parts.length > 0 && <span className="sr-only" data-testid="home-heading-parts">: {parts.join(", ")}</span>}
          </h1>
          {counts.length > 0 && (
            <p className="flex flex-wrap items-center gap-x-1.5 text-body text-ink-2" data-testid="home-counts">
              {counts.map((part, index) => (
                <span key={part.key} className="flex items-center gap-1.5">
                  {index > 0 && <span aria-hidden="true">·</span>}
                  <button type="button" onClick={part.run} className="rounded outline-none hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60">
                    {part.words}
                  </button>
                </span>
              ))}
            </p>
          )}
          {/* AJ-E403 Req.6: the legend's Home surface. */}
          <LegendPopover className="shrink-0 self-center" placement="below" />
        </div>
          {/* AJ-E2114 R3: the right column, hidden or shown (⌥⌘B). */}
          {/* One title line tall, centred on it: the header keeps its height. */}
          <span className="flex h-[1lh] shrink-0 items-center text-title">
            <SidePanelToggle page="home" />
          </span>
        </div>
        <ListBuilding place="home" />
      </header>
      <HomeCards area="top" ctx={cards} />
    </>
  );

  return (
    <div
      ref={(node) => {
        keys.attach(node);
        return measure(node);
      }}
      onKeyDown={keys.onKeyDown}
      onFocus={keys.onFocus}
      className="flex h-full min-h-0 w-full flex-col" data-testid="home" data-layout={layout}>
      <HomeColumns
        layout={layout}
        head={head}
        feed={
          <>
            <HomeCards area="left" ctx={cards} />
            <HomeCards area="foot" ctx={cards} />
          </>
        }
        side={<HomeCards area="right" ctx={cards} />}
        edge={<HomeApps items={items} accounts={accounts} strip="column" />}
        mark={runwayMark(...quota)}
        feedRef={(node) => {
          feedBox.current = node;
          return feedScroll(node);
        }}
      />
    </div>
  );
}
