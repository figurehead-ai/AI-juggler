/**
 * AJ-E1520 (0.3) — a project's subagents: the Subagents view over its
 * newest sessions together (each session a row, what it started under
 * it), and a subagent's own page from it. The project page's Subagents tab
 * (`pages/project/ProjectSubagents.tsx`) mounts it.
 */
import { useCallback, useMemo, useRef, useState, type JSX } from "react";
import type { SubagentRowInfo } from "../../lib/ipc/subagents";
import { SubagentDetail, type DetailTarget } from "./SubagentDetail";
import { useOpenSession } from "./useOpenSession";
import { SubagentsView, type ViewMemory } from "./SubagentsView";
import type { SubagentsSource } from "./useSubagentRows";

export function ProjectSubagentsView({ projectId, visible = true, now = Date.now() }: { projectId: string; visible?: boolean; now?: number }): JSX.Element {
  const [open, setOpen] = useState<(DetailTarget & { title: string }) | null>(null);
  const keep = useRef(0);
  const memory = useRef<ViewMemory>({});
  const source = useMemo<SubagentsSource>(() => ({ kind: "project", projectId }), [projectId]);
  const openSession = useOpenSession();
  const onOpen = useCallback((row: SubagentRowInfo) => {
    const agent = row.agent;
    if (row.session) return openSession(row.session);
    if (!agent?.session) return;
    setOpen({ profileId: agent.session.account_id, conversationId: agent.session.conversation_id, subagentId: agent.id, title: agent.session.title ?? "Its session" });
  }, [openSession]);
  if (open) {
    return (
      <div className="w-full min-w-0 max-w-[1280px]" data-testid="project-subagents">
        <SubagentDetail
          now={now}
          target={open}
          sessionTitle={open.title}
          visible={visible}
          onBack={() => setOpen(null)}
          onOpen={(id) => setOpen({ ...open, subagentId: id })}
          onConversation={null}
        />
      </div>
    );
  }
  return (
    <div className="w-full min-w-0 max-w-[1280px]" data-testid="project-subagents">
      <SubagentsView source={source} visible={visible} now={now} onOpen={onOpen} whose="these sessions'" keep={keep} memory={memory} />
    </div>
  );
}
