/**
 * AJ-E1520 (0.2) — whether a session's page shows its Subagents tab: only
 * when it started subagents or other sessions (progressive disclosure).
 * The page's one read of who works for it (`useSubagentRows`' shared
 * list): its Overview's list, its tab and its header's line draw that
 * same read, so they always say the same.
 */
import { useEffect, useMemo, useRef } from "react";
import { BASE, lastSaid, refreshSubagents, useSaid, useSubagentRows, type SubagentsMeta, type SubagentsSource } from "../subagents/useSubagentRows";

/** What is counted: the tree's own summary. */
export type SubagentCounts = SubagentsMeta["summary"];

/** What the rail said, by session: a page shows the tab at once. */
const heard = new Map<string, boolean>();

const keyOf = (profileId: string, conversationId: string): string => `${profileId}\u0000${conversationId}`;

/** A session's, as every place on its page names it. */
export function useSessionSource(profileId: string | null, conversationId: string | null): SubagentsSource | null {
  return useMemo(() => (profileId && conversationId ? { kind: "session", profileId, conversationId } : null), [profileId, conversationId]);
}

/** Whether there is anything to list. */
function anyOf(meta: SubagentsMeta | null): boolean {
  return meta !== null && meta.state === "listed" && meta.summary.total + meta.summary.sessions > 0;
}

/** Something already knows this session started some (the rail's count):
 * its page shows the tab from its first render. */
export function markHasSubagents(profileId: string, conversationId: string): void {
  heard.set(keyOf(profileId, conversationId), true);
}

/** AJ-E1551: what is already known, with no read, about whether this
 * session started any (the rail's count, or a read before): a page
 * reserves its tree's column from its first frame on this. */
export function knownHasSubagents(profileId: string | null, conversationId: string | null): boolean {
  if (!profileId || !conversationId) return false;
  const said = lastSaid({ kind: "session", profileId, conversationId });
  return said ? anyOf(said) : heard.get(keyOf(profileId, conversationId)) === true;
}

/** `railCount`: what the rail's row says works for it now. The rail hears
 * of a change first (every 2 s): the page reads again when it moves. */
export function useHasSubagents(profileId: string | null, conversationId: string | null, live: boolean, railCount: number | null = null): boolean {
  const source = useSessionSource(profileId, conversationId);
  const { meta } = useSubagentRows(source, BASE, true, live);
  const last = useRef(railCount);
  useEffect(() => {
    if (last.current === railCount) return;
    last.current = railCount;
    if (source) refreshSubagents(source);
  }, [railCount, source]);
  return meta ? anyOf(meta) : knownHasSubagents(profileId, conversationId);
}

/** The counts the page's read last heard for a session (`null` before it
 * has read them, or when its tool keeps none); no read of its own. */
export function useHeardSubagentCounts(profileId: string | null, conversationId: string | null): SubagentCounts | null {
  const said = useSaid(useSessionSource(profileId, conversationId));
  return said?.state === "listed" ? said.summary : null;
}
