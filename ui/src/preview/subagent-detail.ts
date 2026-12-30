/**
 * The preview's (and the gallery's) page for one subagent, and its turns,
 * from what a fixture seeds (`subagent-seeds.ts`), in the backend's
 * shapes. Preview only: the app asks the backend.
 */
import type { SubagentDetailInfo } from "../types/generated/SubagentDetailInfo";
import type { SeededTurn } from "./conversation-feed";
import { fixture, info, type SeedAgent } from "./subagent-seeds";

/** A subagent's page with nothing on it, from `tool`: what the backend
 * answers for one it doesn't know (specs build theirs on it too). */
export function blankDetail(tool: string): SubagentDetailInfo {
  return {
    state: "none", reason: null, agent: null, chain: [], prompt: null, result: null, failure: null, messages_off: false, asked: null, tools: null, lines: null,
    files: [], files_total: 0, children: [], children_total: 0, tokens: null, counted: "none", cost_usd: null, share_pct: null, processes: [], process_session: null,
    commands: 0, stop_hint: null, worktree: null, branch: null, stopped_by_user: null, tool,
  };
}

export function previewDetail(conversationId: string, subagentId: string): SubagentDetailInfo {
  const seeded = fixture().subagents?.[conversationId];
  const seed = seeded?.items.find((item) => item.id === subagentId);
  const empty = blankDetail(seeded?.tool ?? "Claude Code");
  if (!seeded || !seed) return empty;
  const live = seeded.live ?? false;
  const chain: SubagentDetailInfo["chain"] = [];
  for (let up = seed.parent; up; ) {
    const parent = seeded.items.find((item) => item.id === up);
    if (!parent) break;
    chain.unshift({ id: parent.id, title: parent.task ?? parent.kind ?? null });
    up = parent.parent ?? null;
  }
  let root: SeedAgent = seed;
  while (root.parent) root = seeded.items.find((item) => item.id === root.parent) ?? { ...root, parent: null };
  const kids = seeded.items.filter((item) => item.parent === seed.id).map((item) => info(item, live, seeded.items));
  return {
    ...empty,
    state: "shown",
    agent: info(seed, live, seeded.items),
    chain,
    prompt: seed.prompt ?? null,
    result: seed.result ?? null,
    failure: seed.failure ?? null,
    asked: root.asked ?? null,
    files: seed.files ?? [],
    files_total: seed.files?.length ?? 0,
    children: kids,
    children_total: kids.length,
    counted: seed.own_tokens ? "in_session" : "none",
    stop_hint: seeded.tool && seeded.tool !== "Claude Code" ? null : "In Claude Code: /tasks, select it, press x.",
    ...seed.detail,
  };
}

export function seededTurns(conversationId: string, subagentId: string): SeededTurn[] | undefined {
  return fixture().subagents?.[conversationId]?.turns?.[subagentId];
}
