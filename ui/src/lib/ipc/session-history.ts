/**
 * AJ-E1007: session lifecycle: search, archive, replay, retention.
 */
import { call, liveBackend as hasBackend } from "./transport";
import type { AccountStorageInfo } from "../../types/generated/AccountStorageInfo";
import type { DeletePreviewInfo } from "../../types/generated/DeletePreviewInfo";
import type { ReplayInfo } from "../../types/generated/ReplayInfo";
import type { EarlierPageInfo } from "../../types/generated/EarlierPageInfo";
import type { TurnInfo } from "../../types/generated/TurnInfo";
import type { RetentionPreviewInfo } from "../../types/generated/RetentionPreviewInfo";
import type { TranscriptHitInfo } from "../../types/generated/TranscriptHitInfo";
import { previewHooks } from "../preview-hooks";
import { markArchived, markUnarchived } from "../archived-here";
import { needsMoved } from "../notices-store";


interface HistorySeams {
  __AIJ_HISTORY_CALLS__?: string[];
  __AIJ_TRANSCRIPT_HITS__?: TranscriptHitInfo[];
  /** The preview's replay; its messages as stored (`entries`), paged
   * as the backend pages a stored transcript (J20). */
  __AIJ_REPLAY__?: ReplayInfo & { entries?: ReplayEntry[] };
  __AIJ_DELETE_PREVIEW__?: DeletePreviewInfo;
  __AIJ_ACCOUNT_STORAGE__?: AccountStorageInfo[];
  __AIJ_RETENTION_PREVIEW__?: RetentionPreviewInfo;
}
const historySeams = () => window as unknown as HistorySeams;
const historyCall = (called: string) => {
  const seams = historySeams();
  seams.__AIJ_HISTORY_CALLS__ = [...(seams.__AIJ_HISTORY_CALLS__ ?? []), called];
};
const setMockLifecycle = (sessionId: string, event: string) => {
  const row = previewHooks().fixtures.MOCK_SESSIONS.find((session) => session.id === sessionId);
  if (row) {
    row.lifecycle = event;
    row.lifecycle_at_ms = Date.now();
  }
};

/** Archives an ended Instance: out of the active views, nothing deleted;
 * its needs leave Needs you at once (NY1, rc32: `archived-here.ts`), and
 * the bell's count with them (rc3a: `needsMoved`, read again here). */
export async function instanceArchive(sessionId: string): Promise<number> {
  markArchived(sessionId);
  if (!hasBackend) {
    historyCall(`archive:${sessionId}`);
    setMockLifecycle(sessionId, "archived");
    return Date.now();
  }
  let at: number;
  try {
    at = await call("instance_archive", { sessionId });
  } catch (error) {
    markUnarchived(sessionId);
    throw error;
  }
  void needsMoved();
  return at;
}

/** Unarchives an Instance — back exactly as it was, its needs in Needs
 * you and the bell's count again at once (rc3a: `needsMoved`). */
export async function instanceUnarchive(sessionId: string): Promise<number> {
  if (!hasBackend) {
    historyCall(`unarchive:${sessionId}`);
    setMockLifecycle(sessionId, "unarchived");
    markUnarchived(sessionId);
    return Date.now();
  }
  const at = await call("instance_unarchive", { sessionId });
  markUnarchived(sessionId);
  void needsMoved();
  return at;
}

/** What deleting an Instance would remove and keep (and its token). */
export async function instanceDeletePreview(sessionId: string): Promise<DeletePreviewInfo> {
  if (!hasBackend) {
    historyCall(`delete-preview:${sessionId}`);
    return (
      historySeams().__AIJ_DELETE_PREVIEW__ ?? {
        session_id: sessionId,
        account_label: "Work Max",
        refused: null,
        removes: ["Its record in AI Juggler", "Its history: 4 events", "Its search index: 120 lines"],
        keeps: ["The tool's own transcript file", "The process and cleanup audit", "Its usage in your usage totals"],
        token: "mock-token",
      }
    );
  }
  return call("instance_delete_preview", { sessionId });
}

/** Deletes an Instance's AI Juggler records (with its preview's token). */
export async function instanceDelete(sessionId: string, token: string): Promise<void> {
  if (!hasBackend) {
    historyCall(`delete:${sessionId}:${token}`);
    const at = previewHooks().fixtures.MOCK_SESSIONS.findIndex((session) => session.id === sessionId);
    if (at >= 0) previewHooks().fixtures.MOCK_SESSIONS.splice(at, 1);
    return;
  }
  return call("instance_delete", { sessionId, token });
}

/** Transcript text search (local index). */
export async function transcriptSearch(query: string): Promise<TranscriptHitInfo[]> {
  if (!hasBackend) {
    historyCall(`search:${query}`);
    const needle = query.trim().toLowerCase();
    return (historySeams().__AIJ_TRANSCRIPT_HITS__ ?? []).filter((hit) => hit.snippet.toLowerCase().includes(needle));
  }
  return call("transcript_search", { query });
}

/** A stored message, as the preview seeds a replay. */
export type ReplayEntry = { role: string; text: string };

/** The stored messages as the conversation view's turns: yours and the
 * agent's (its consecutive messages one turn); a line of another kind
 * (a system note, a tool's record) isn't part of the conversation. */
export function replayTurns(entries: readonly ReplayEntry[]): TurnInfo[] {
  const turns: TurnInfo[] = [];
  for (const entry of entries) {
    const speaker = entry.role === "user" ? "you" : entry.role === "assistant" ? "assistant" : null;
    if (speaker === null || !entry.text.trim()) continue;
    const block = { kind: "text", text: entry.text, steps: [], hidden: 0, calls: [], thoughts: [], title: null, title_running: null, after_thinking: false, message_id: null, at_ms: null, final_answer: false };
    const last = turns[turns.length - 1];
    if (last && last.speaker === speaker && speaker === "assistant") {
      last.blocks.push(block);
      continue;
    }
    turns.push({ id: `replay-${turns.length}`, revision: 0, offset: turns.length, open: false, speaker, blocks: [block], blocks_hidden: 0, at_ms: null, model: null, redacted: 0 });
  }
  return turns;
}

/** 0.5.5 J20: a page of an ended session's stored conversation, the
 * turns before `before` (its newest when null), redacted as the session
 * page shows them; never the whole transcript in one answer. */
export async function instanceReplayPage(sessionId: string, before: number | null, max = 30): Promise<EarlierPageInfo> {
  if (!hasBackend) {
    const seeded = historySeams().__AIJ_REPLAY__;
    if (!seeded?.entries) return { state: "none", generation: 0, turns: [], earlier: null };
    const all = replayTurns(seeded.entries);
    const end = before === null ? all.length : Math.min(before, all.length);
    const start = Math.max(0, end - Math.min(Math.max(max, 1), 60));
    return { state: "shown", generation: 1, turns: all.slice(start, end), earlier: start > 0 ? start : null };
  }
  return call("instance_replay_page", { sessionId, before, max });
}

/** The read-only replay of an ended or archived Instance. */
export async function instanceReplay(sessionId: string): Promise<ReplayInfo> {
  if (!hasBackend) {
    historyCall(`replay:${sessionId}`);
    const seeded = historySeams().__AIJ_REPLAY__;
    if (seeded) return { ...seeded, session_id: sessionId };
    throw new Error("No transcript recorded for this session");
  }
  return call("instance_replay", { sessionId });
}

/** Every Account's retention policy and storage used. */
export async function accountStorage(): Promise<AccountStorageInfo[]> {
  if (!hasBackend) {
    const seeded = historySeams().__AIJ_ACCOUNT_STORAGE__;
    if (seeded) return seeded.map((row) => ({ ...row }));
    return previewHooks().fixtures.MOCK_ACCOUNTS.map((account) => {
      const rows = previewHooks().fixtures.MOCK_SESSIONS.filter((session) => session.account_id === account.id);
      return {
        account_id: account.id,
        label: account.label,
        retention_days: null,
        instances: rows.length,
        history_events: rows.length * 3,
        index_lines: 0,
        transcript_bytes: 0,
      };
    });
  }
  return call("account_storage");
}

/** Sets an Account's retention (null = keep forever). */
export async function retentionSet(accountId: string, days: number | null): Promise<void> {
  if (!hasBackend) {
    historyCall(`retention:${accountId}:${days ?? "forever"}`);
    const row = (historySeams().__AIJ_ACCOUNT_STORAGE__ ?? []).find((entry) => entry.account_id === accountId);
    if (row) row.retention_days = days;
    return;
  }
  return call("retention_set", { accountId, days });
}

/** The retention dry run (nothing is deleted). */
export async function retentionPreview(accountId: string): Promise<RetentionPreviewInfo> {
  if (!hasBackend) {
    historyCall(`retention-preview:${accountId}`);
    return (
      historySeams().__AIJ_RETENTION_PREVIEW__ ?? {
        account_id: accountId,
        retention_days: null,
        deletes: [],
        kept: [],
        keeps: [],
        token: null,
      }
    );
  }
  return call("retention_preview", { accountId });
}

/** Applies the retention cleanup its dry run listed. */
export async function retentionApply(accountId: string, token: string): Promise<number> {
  if (!hasBackend) {
    historyCall(`retention-apply:${accountId}:${token}`);
    return historySeams().__AIJ_RETENTION_PREVIEW__?.deletes.length ?? 0;
  }
  return call("retention_apply", { accountId, token });
}
