/**
 * AJ-E1529, AJ-E2108 — the page of a session another app runs (or one
 * AI Juggler's index found in the tools' files): where it runs, its
 * conversation, and Go to it. D-08: AI Juggler never stops or tidies what
 * isn't its own; "Continue as CLI" resumes it as a session of its
 * own on the same profile, on the user's click, and Continue on another
 * account opens the switch screen from it (AJ-E2108: it stays as it is,
 * and continues as a new session here). AJ-E1533: the same page as every
 * session's, its project as the crumb.
 *
 * Steady while the list refreshes under it: its tabs are always the same
 * two (Usage says when nothing is measured, it never comes and goes), the
 * row last seen stays on screen when one refresh misses it, and the page
 * says it is gone only once it has stayed missing for GONE_MS.
 */
import { ProcessesView } from "../screens/processes/ProcessesView";
import { useCallback, useEffect, useMemo, useRef, useState, type JSX } from "react";
import { Button, Card } from "./primitives";
import { useActionHost, useItemMenu } from "./ItemMenu";
import { PageShell, WhenShown } from "../pages/PageShell";
import { PageHeader, type Crumb } from "../pages/PageHeader";
import { pageTabs } from "../pages/registry";
import { conversationTitle, useConversations } from "../lib/conversations";
import { useSubscriptions, accountOfProfile } from "../lib/subscriptions";
import { lazyNamed } from "../lib/lazy";
import { useReadState } from "../lib/loading";
import { LoadingState } from "./LoadingState";
import type { ConversationInfo } from "../lib/ipc/conversations";
import { SessionNotices } from "./SessionNotices";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import { REMINDER_CONVERSATION } from "../lib/notice-actions";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import { GoToButton, SessionChips, SessionMark, SessionWhere } from "../pages/session/SessionHead";
import { SessionToolChip } from "../pages/session/HeaderDoors";
import { fromConversation, type SessionModel } from "../pages/session/model";
import { conversationLevel } from "../pages/session/head-level";
import { useHasSubagents } from "../pages/session/useSubagents";
import { workingFor } from "../lib/working-for";
import { ConversationSubagents } from "./SessionNotes";
import { useLastPlace } from "../lib/places";
import { CONTINUE_IN_TERMINAL, continueWhy, heldByMove, resumeRefusalWords } from "../lib/resume-refusal";
import { OpenOriginal } from "./OpenOriginal";
import { OpenInPlace } from "./OpenInPlace";
import { WhyButton } from "./WhyTip";
import { useOwnRoom } from "../lib/own-room-notices";
import { useSeen } from "../lib/seen";
import { ownRoomWantsSwitch } from "./SwitchAccountButton";
import { Bone } from "./skeleton";

const SessionOverview = lazyNamed(() => import("../pages/session/SessionOverview"), "SessionOverview");
const UsagePanel = lazyNamed(() => import("../pages/session/UsagePanel"), "UsagePanel");
const SubagentsTab = lazyNamed(() => import("../pages/session/SubagentsTab"), "SubagentsTab");

/** How long a row may be missing from the list before the page says it's
 * gone: a refresh that briefly misses it never flashes "gone". */
export const GONE_MS = 10_000;

/** The row for this page: the list's, else the last one seen while it is
 * missing; `gone` once it has been missing for GONE_MS. */
function useSteadyRow(all: ConversationInfo[], accountId: string, id: string): { row: ConversationInfo | null; gone: boolean } {
  const found = all.find((row) => row.account_id === accountId && row.id === id) ?? null;
  const key = `${accountId}\u0000${id}`;
  const last = useRef<{ key: string; row: ConversationInfo } | null>(null);
  if (found) last.current = { key, row: found };
  else if (last.current?.key !== key) last.current = null;
  const [gone, setGone] = useState<string | null>(null);
  const missing = found === null;
  useEffect(() => {
    if (!missing) {
      setGone(null);
      return;
    }
    const timer = window.setTimeout(() => setGone(key), GONE_MS);
    return () => window.clearTimeout(timer);
  }, [missing, key]);
  return { row: found ?? last.current?.row ?? null, gone: missing && gone === key };
}

/** Opens the switch screen from a session (its id, or the key of one
 * another app runs) to a profile's launch settings, and (AJ-E2317) the
 * desktop App picked, by its place id. */
export type OpenSwitch = (source: string, targetProfileId: string, targetLabel: string, targetPlaceId?: string | null) => void;

/** Its notices' snooze and reminder need no session list. */
const NO_SESSIONS: InstanceInfo[] = [];

export function ConversationPage({
  accountId,
  id,
  now,
  projects = [],
  onSwitch,
}: {
  accountId: string;
  id: string;
  now: number;
  projects?: ProjectInfo[];
  onSwitch?: OpenSwitch;
}): JSX.Element {
  const { all, loaded, refresh } = useConversations();
  const { row, gone } = useSteadyRow(all, accountId, id);
  // AJ-E1552: the skeleton only while the list is read (Still loading
  // after 3 s, an error with Retry at the deadline); "gone" only once the
  // list answered without it.
  const [round, setRound] = useState(0);
  const read = useReadState(row, "this session", { round, isEmpty: () => false });
  const isGone = gone && (loaded || row !== null);
  if (!row || isGone) {
    return (
      <LoadingState
        state={isGone ? "empty" : read.state}
        slow={read.slow}
        what="this session"
        skeleton={
          <output className="m-6 flex flex-col gap-3" aria-label="Loading the session" data-testid="conversation-loading">
            <Bone className="h-12 w-2/3 rounded-xl" />
            <Bone className="h-64 rounded-xl" />
          </output>
        }
        empty={
          <Card className="m-6 p-6 text-body text-muted" data-testid="conversation-gone">
            This conversation isn't there any more. Find it in History, or open another from the rail.
          </Card>
        }
        onRetry={() => {
          refresh();
          setRound((was) => was + 1);
        }}
      >
        {null}
      </LoadingState>
    );
  }
  return <ConversationView conversation={row} now={now} projects={projects} onSwitch={onSwitch} />;
}

/** The page's model, the same object while nothing it shows has changed
 * (a list refresh hands over new rows with the same values). */
function useStableModel(conversation: ConversationInfo): SessionModel {
  useSeen(); // looked at now: its state here changes with its rail row's
  const next = fromConversation(conversation);
  const json = JSON.stringify(next);
  // eslint-disable-next-line react-hooks/exhaustive-deps
  return useMemo(() => next, [json]);
}

function ConversationView({
  conversation,
  now,
  projects,
  onSwitch,
}: {
  conversation: ConversationInfo;
  now: number;
  projects: ProjectInfo[];
  onSwitch?: OpenSwitch;
}): JSX.Element {
  const host = useActionHost();
  const title = conversationTitle(conversation);
  // On its own page: no "Open".
  const menu = useItemMenu("conversation", conversation, title, { openConversation: undefined });
  const accounts = useSubscriptions();
  const model = useStableModel(conversation);
  const project = projects.find((p) => p.id === conversation.project_id);
  const crumbs: Crumb[] = project
    ? [{ label: project.name, onOpen: () => host.openProjectById?.(project.id), testId: "crumb-project" }]
    : [];
  const latest = useRef(conversation);
  useEffect(() => {
    latest.current = conversation;
  }, [conversation]);
  const goTo = useCallback(() => void host.goToConversation?.(latest.current), [host]);
  // The rc3h walk: a conversation a session of AI Juggler's runs (its
  // "Show them") read as read-only, with no way to send.
  // It is AI Juggler's: its session's page is where you write to it.
  const own = conversation.session_id;
  const openOwn = useCallback(() => {
    if (own !== null) host.openSessionById?.(own);
  }, [host, own]);
  const openSession = (variant: "primary" | "secondary") =>
    own !== null && host.openSessionById ? (
      <Button size="md" variant={variant} onClick={openOwn} title="Its page in AI Juggler, where you write to it" data-testid="conversation-open-session">
        Open session
      </Button>
    ) : null;
  // 0.3.3: an ended session reopens in the app it was last open in (that
  // app started when it isn't running; Codex at the thread itself).
  const lastPlace = useLastPlace(conversation.tool, conversation.id, !conversation.live, conversation.started_in ? { account: conversation.account_id, app: conversation.started_in } : null);
  const carryIn = useCallback(() => void host.continueConversation?.(latest.current), [host]);
  // rc21: a copy its tool won't open by its id says why on Continue and
  // Copy resume command, with the original one click away.
  const refused = resumeRefusalWords(conversation.resume_refusal);
  const account = accounts ? accountOfProfile(accounts, model.profileId) : undefined;
  // D-143: out of room or low, the side column's Switch account… is the
  // page's one primary (BTN-1); its own steps down.
  const switchFirst = ownRoomWantsSwitch(useOwnRoom(model.profileId));
  // Always both tabs: Usage says when nothing is measured (a working
  // session's tokens come and go between refreshes).
  // AJ-E2404: a session open in its app has its processes (read-only but
  // for what it leaves behind once it ends).
  const live = conversation.live;
  // AJ-E1520: its Subagents, once it started some (or other sessions).
  const works = workingFor({ session: null, conversation, subagents: conversation.subtask_count ?? 0 });
  const hasSubagents = useHasSubagents(conversation.account_id, conversation.id, live, works.subagents + works.sessions);
  const tabs = useMemo(() => pageTabs("conversation", { hasUsage: true, live, hasSubagents }), [live, hasSubagents]);
  // A refresh that briefly lacks the counts keeps the last ones.
  const tokens = conversation.tokens;
  const lastTokens = useRef(tokens);
  useEffect(() => {
    if (tokens) lastTokens.current = tokens;
  }, [tokens]);
  return (
    <div className="mx-auto flex h-full w-full max-w-[1440px] flex-col" data-testid="conversation-page" {...menu.triggerProps}>
      <PageShell
        kind="conversation"
        subject={`${conversation.account_id}:${conversation.id}`}
        switchKey={model.switchSource}
        // D-103.3: an ended one's page stays quiet (its account's notice is a line under Continue).
        notice={<SessionNotices accountId={conversation.account_id} quiet={!conversation.live} reminderKey={`${REMINDER_CONVERSATION}${conversation.id}`} parkedId={null} sessions={NO_SESSIONS} />}
        tabs={tabs}
        header={
          <PageHeader
            kind="conversation"
            layout="session"
            mark={<SessionMark model={model} />}
            name={title}
            crumbs={crumbs}
            chips={<SessionChips model={model} account={account} now={now} head={conversationLevel(conversation)} />}
            // Its tool (a door to its details) and where it runs, as a
            // session AI Juggler runs says them.
            facts={
              <>
                <SessionToolChip tool={model.tool} />
                <SessionWhere model={model} now={now} />
                <ConversationSubagents accountId={conversation.account_id} conversationId={conversation.id} />
              </>
            }
            actions={
              <>
                {conversation.live ? (
                  (openSession(switchFirst ? "secondary" : "primary") ?? (host.goToConversation && <GoToButton onGo={goTo} why={null} quiet={model.state.asks} />))
                ) : (
                  <>
                    {/* AJ-E2326 R3: last open in a desktop app, it opens there
                        first; Continue as CLI says it starts a terminal. */}
                    {lastPlace && <OpenInPlace place={lastPlace} variant={switchFirst ? "secondary" : "primary"} accountId={conversation.account_id} conversationId={conversation.id} testId="conversation-open-in" />}
                    <WhyButton size="md" variant={switchFirst || lastPlace ? "secondary" : "primary"} why={refused} onClick={carryIn} title={lastPlace ? CONTINUE_IN_TERMINAL : undefined} data-testid="conversation-continue">
                      Continue as CLI
                    </WhyButton>
                    {openSession("secondary")}
                    <OpenOriginal refusal={conversation.resume_refusal} onOpen={host.openConversationById} size="md" />
                    <WhyButton size="md" variant="secondary" why={refused} onClick={() => void host.copyConversationResume?.(latest.current)} data-testid="conversation-copy-resume">
                      Copy resume command
                    </WhyButton>
                  </>
                )}
                {menu.button({ label: `Actions for ${title}`, shown: true, testId: "header-menu" })}
              </>
            }
          />
        }
        render={(tab, visible) =>
          tab === "usage" ? (
            <UsagePanel model={model} visible={visible} tokens={tokens ?? lastTokens.current} account={account} />
          ) : tab === "processes" ? (
            // Hidden tabs read once they're opened, not with the page (0.3.4).
            <WhenShown visible={visible}>
              <ProcessesView sessionId={conversation.id} height="calc(100vh - 22rem)" testId="conversation-processes" />
            </WhenShown>
          ) : tab === "subagents" ? (
            <WhenShown visible={visible}>
              <SubagentsTab model={model} title={title} visible={visible} now={now} />
            </WhenShown>
          ) : (
            <SessionOverview
              model={model}
              visible={visible}
              outside={own === null}
              onGoTo={conversation.live && own === null && host.goToConversation ? goTo : undefined}
              onPick={onSwitch ? (recipeId, label, placeId) => onSwitch(model.switchSource, recipeId, label, placeId) : undefined}
              onCarryIn={host.continueConversation && !heldByMove(conversation) ? carryIn : undefined}
              carryInWhy={continueWhy(conversation)}
            />
          )
        }
        footer={(tab) => (
          // R2: a window under 720 px tall gives this row to the page.
          <footer className="sticky bottom-0 z-10 mt-auto border-t border-hairline/60 bg-canvas pt-2 pb-1 text-label text-muted [@media(max-height:719px)]:hidden">From {tab.source}</footer>
        )}
      />
      {menu.element}
    </div>
  );
}

