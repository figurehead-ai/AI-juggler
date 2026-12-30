/**
 * AJ-E1520 — a session page's Subagents tab: who works for the session.
 * Every subagent it started (and theirs) from its tool's own records, and
 * the sessions it started as their app records them, read-only, in one
 * tree rooted at the session. The same tab for every session.
 *
 * The tree view (`pages/subagents/SubagentsView`), a subagent's own page
 * (`SubagentDetail`), and from it its conversation in the session page's
 * own chat view. Esc goes back a step, the list where it was scrolled.
 * The Usage tab's "see which ›" opens it sorted by most tokens, a
 * Processes row's "started by subagent" opens that subagent's page
 * (`lib/subagent-links`). "Working" is said only while the session is
 * open; once it has ended, one its records never saw end is "unknown"
 * (D-06).
 */
import { useCallback, useEffect, useMemo, useRef, useState, type JSX } from "react";
import { Button } from "../../components/primitives";
import { onSubagentsAsk, takeSubagentsAsk } from "../../lib/subagent-links";
import { subagentsFollow, type SubagentInfo, type SubagentRowInfo } from "../../lib/ipc/subagents";
import { SubagentDetail } from "../subagents/SubagentDetail";
import { SubagentsView, type SortId, type ViewMemory } from "../subagents/SubagentsView";
import { useOpenSession } from "../subagents/useOpenSession";
import { titleOf } from "../subagents/words";
import { LastMessages } from "./LastMessages";
import type { FeedSource } from "./useConversation";
import type { SessionModel } from "./model";
import { rootOf } from "./root-row";
import { useSessionSource } from "./useSubagents";

/** The session a subagent is in, when it isn't the page's own (one of a
 * session it started). */
type Owner = { profileId: string; conversationId: string; title: string } | null;

function ownerOf(agent: SubagentInfo): Owner {
  return agent.session ? { profileId: agent.session.account_id, conversationId: agent.session.conversation_id, title: agent.session.title ?? "A session it started" } : null;
}

/** Where the tab is. A detail keeps the details opened before it
 * (`trail`), so Esc goes back one step (AJ-E2811 R1). */
type Step = { at: "list" } | { at: "detail"; id: string; owner: Owner; trail: string[] } | { at: "chat"; agent: SubagentInfo; from: string; owner: Owner; trail: string[] };

/** `title`: the session's own title, as its page's header names it — the
 * first step of a subagent's breadcrumb ("Fix the cart totals ›
 * Subagents › …", D-56). */
export function SubagentsTab({ model, title, visible, now }: { model: SessionModel; title: string; visible: boolean; now: number }): JSX.Element {
  const [step, setStep] = useState<Step>({ at: "list" });
  const [sort, setSort] = useState<SortId>("newest");
  const keep = useRef(0);
  const memory = useRef<ViewMemory>({});
  // What another tab asked for: an order, or one subagent's page.
  useEffect(() => {
    const take = () => {
      const ask = takeSubagentsAsk();
      if (!ask) return;
      if (ask.sort) {
        memory.current = { sort: ask.sort };
        keep.current = 0;
        setSort(ask.sort);
        setStep({ at: "list" });
      }
      if (ask.subagent) setStep({ at: "detail", id: ask.subagent, owner: null, trail: [] });
    };
    take();
    return onSubagentsAsk(take);
  }, []);
  const source = useSessionSource(model.profileId, model.conversationId);
  const { state, live } = model;
  const root = useMemo(() => rootOf(state, live), [state, live]);
  // One step back: the subagent opened before this one, else the list.
  const back = useCallback(
    () =>
      setStep((was) => {
        if (was.at !== "detail" || was.trail.length === 0) return { at: "list" };
        return { at: "detail", id: was.trail[was.trail.length - 1]!, owner: was.owner, trail: was.trail.slice(0, -1) };
      }),
    [],
  );
  const toList = useCallback(() => setStep({ at: "list" }), []);
  const openSession = useOpenSession();
  const open = useCallback(
    (row: SubagentRowInfo) => {
      if (row.session) openSession(row.session);
      else if (row.agent) setStep({ at: "detail", id: row.agent.id, owner: ownerOf(row.agent), trail: [] });
    },
    [openSession],
  );
  if (step.at === "chat") {
    return <SubagentChat model={model} item={step.agent} owner={step.owner} onBack={() => setStep({ at: "detail", id: step.from, owner: step.owner, trail: step.trail })} />;
  }
  if (step.at === "detail" && model.conversationId) {
    return (
      <div className="w-full min-w-0 max-w-[1280px]">
        <SubagentDetail
          target={{ profileId: step.owner?.profileId ?? model.profileId, conversationId: step.owner?.conversationId ?? model.conversationId, subagentId: step.id }}
          sessionTitle={step.owner?.title ?? title}
          visible={visible}
          onBack={back}
          onList={toList}
          now={now}
          onOpen={(id) => setStep({ at: "detail", id, owner: step.owner, trail: [...step.trail, step.id] })}
          onConversation={(agent) => setStep({ at: "chat", agent, from: agent.id, owner: step.owner, trail: step.trail })}
        />
      </div>
    );
  }
  return (
    <div className="w-full min-w-0 max-w-[1280px]" data-testid="session-subagents">
      <SubagentsView
        key={sort}
        source={source}
        root={root}
        live={live}
        visible={visible}
        now={now}
        onOpen={open}
        firstSort={sort}
        keep={keep}
        memory={memory}
      />
    </div>
  );
}

/** A subagent's conversation, in the session page's own chat view. */
function SubagentChat({ model, item, owner, onBack }: { model: SessionModel; item: SubagentInfo; owner: Owner; onBack: () => void }): JSX.Element {
  const conversationId = owner?.conversationId ?? model.conversationId ?? "";
  const profileId = owner?.profileId ?? model.profileId;
  const running = item.status === "running";
  const reader = useMemo<FeedSource>(
    () => ({ key: `${profileId}\u0000${conversationId}\u0000${item.id}`, follow: (max, onDelta) => subagentsFollow(profileId, conversationId, item.id, max, onDelta) }),
    [profileId, conversationId, item.id],
  );
  // Its own state: followed while it runs; it asks no one.
  const sub = useMemo<SessionModel>(
    // One of another session's subagents runs while that session does.
    () => ({ ...model, live: (owner !== null || model.live) && running, state: { ...model.state, asks: false, working: running } }),
    [model, owner, running],
  );
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onBack();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onBack]);
  return (
    <div className="flex h-[calc(100vh-16rem)] min-h-[24rem] w-full min-w-0 max-w-[1080px] flex-col" data-testid="subagent-conversation">
      <LastMessages
        model={sub}
        visible
        source={reader}
        title={titleOf(item)}
        asker="The session asked"
        head={
          <Button size="sm" variant="ghost" onClick={onBack} data-testid="subagent-back" aria-label="Back to the subagent">
            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
              <path d="M15 6l-6 6 6 6" />
            </svg>
            Back
          </Button>
        }
      />
    </div>
  );
}
