/**
 * E18 — messages between the agents of a pool, and the user's (one IPC
 * module per feature, ENGINEERING-GUIDE U3). Only the app's window calls
 * these: an agent reaches messages through its own tools, never here.
 *
 * Every write is the user's: their message, their Deliver (it puts a
 * message into a session run in AI Juggler as its next prompt, between
 * turns), pausing a thread or a pool, answering a held ask, linking pools.
 *
 * The preview keeps its own messages, seeded by `__AIJ_MESSAGES__`, and
 * records the calls that change them in `__AIJ_MESSAGES_CALLS__`.
 */
import { useEffect, useMemo, useState } from "react";
import { call } from "./transport";
import { listenWhileShown } from "../shown-window";
import { hasLiveBackend, refused } from "../bridge";
import type { ThreadsPage } from "../../types/generated/ThreadsPage";
import type { ThreadInfo } from "../../types/generated/ThreadInfo";
import type { ThreadPage } from "../../types/generated/ThreadPage";
import type { MessageInfo } from "../../types/generated/MessageInfo";
import type { RecipientInfo } from "../../types/generated/RecipientInfo";
import type { ComposeInput } from "../../types/generated/ComposeInput";
import type { DocInfo } from "../../types/generated/DocInfo";
import type { DocsPage } from "../../types/generated/DocsPage";
import type { DocContent } from "../../types/generated/DocContent";
import type { MessageNeedInfo } from "../../types/generated/MessageNeedInfo";
import type { PauseInfo } from "../../types/generated/PauseInfo";
import type { Page } from "../../types/generated/Page";
import type { PageRequest } from "../../types/generated/PageRequest";

export type { ThreadsPage, ThreadInfo, ThreadPage, MessageInfo, RecipientInfo, ComposeInput, DocInfo, DocsPage, DocContent, MessageNeedInfo, PauseInfo };

/** The event the backend sends when messages change (the pools' ids). */
export const MESSAGES_CHANGED = "messages://changed";

/** What the preview starts with. */
export interface MessagesSeed {
  threads?: ThreadInfo[];
  /** Each thread's messages, oldest first. */
  messages?: Record<string, MessageInfo[]>;
  docs?: DocInfo[];
  docText?: Record<string, string>;
  needs?: MessageNeedInfo[];
  paused?: PauseInfo[];
  links?: Record<string, string[]>;
}
interface Seams {
  __AIJ_MESSAGES__?: MessagesSeed;
  __AIJ_MESSAGES_CALLS__?: string[];
}
const seams = () => window as unknown as Seams;
const record = (called: string) => (seams().__AIJ_MESSAGES_CALLS__ ??= []).push(called);
const PAGE = 30;

let store: Required<MessagesSeed> | null = null;
const preview = (): Required<MessagesSeed> => {
  if (store === null) {
    const seed = seams().__AIJ_MESSAGES__ ?? {};
    store = {
      threads: [...(seed.threads ?? [])],
      messages: Object.fromEntries(Object.entries(seed.messages ?? {}).map(([id, list]) => [id, [...list]])),
      docs: [...(seed.docs ?? [])],
      docText: { ...(seed.docText ?? {}) },
      needs: [...(seed.needs ?? [])],
      paused: [...(seed.paused ?? [])],
      links: { ...(seed.links ?? {}) },
    };
  }
  return store;
};
const listeners = new Set<() => void>();
const changed = () => listeners.forEach((fn) => fn());

/** The preview's messages in a pool, oldest first (the pool canvas's
 * stand-in reads its edges from them). Preview only. */
export function previewPoolMessages(poolId: string): MessageInfo[] {
  const data = preview();
  const threads = new Set(data.threads.filter((t) => t.pool_id === poolId).map((t) => t.id));
  return Object.entries(data.messages)
    .filter(([id]) => threads.has(id))
    .flatMap(([, list]) => list)
    .sort((a, b) => a.at_ms - b.at_ms);
}

/** Tests: forget the preview's messages between cases. */
export function resetPreviewMessages(): void {
  store = null;
}

function involves(thread: ThreadInfo, sessionId: string): boolean {
  return (preview().messages[thread.id] ?? []).some(
    (m) => m.from_session_id === sessionId || m.recipients.some((r) => r.session_id === sessionId),
  );
}

/** A preview page of `rows` from the page's cursor (`<prefix><index>`). */
function previewSlice<T>(rows: T[], page: PageRequest | null, prefix: string, size: number): Page<T> {
  const from = page?.cursor ? Number(page.cursor.slice(1)) : 0;
  const limit = page?.limit ?? size;
  return { items: rows.slice(from, from + limit), next_cursor: rows.length > from + limit ? `${prefix}${from + limit}` : null, total: null };
}

function previewPage(threadId: string, page: PageRequest | null = null): ThreadPage {
  const data = preview();
  const thread = data.threads.find((t) => t.id === threadId);
  if (!thread) throw refused("That thread isn't there any more");
  const all = data.messages[threadId] ?? [];
  for (const m of all) for (const r of m.recipients) if (r.id === "user" && r.state === "unread") r.state = "read";
  thread.unread = 0;
  // Newest first to page, oldest first on the page (as the backend).
  const messages = previewSlice([...all].reverse(), page, "m", PAGE);
  return { thread: { ...thread }, messages: { ...messages, items: messages.items.reverse() } };
}

/** One page of a pool's threads, or a session's, newest first. */
export async function messagesThreads(scope: { poolId?: string; sessionId?: string }, page: PageRequest | null = null): Promise<ThreadsPage> {
  if (!hasLiveBackend()) {
    const data = preview();
    const rows = data.threads
      .filter((t) => (!scope.poolId || t.pool_id === scope.poolId) && (!scope.sessionId || involves(t, scope.sessionId)))
      .sort((a, b) => b.updated_at_ms - a.updated_at_ms);
    const threads = previewSlice(rows, page, "t", PAGE);
    return {
      threads: { ...threads, items: threads.items.map((t) => ({ ...t })) },
      paused: data.paused.find((p) => p.pool_id === scope.poolId) ?? null,
    };
  }
  return call("messages_threads", { poolId: scope.poolId ?? null, sessionId: scope.sessionId ?? null, page });
}

/** One page of a thread, oldest message first (yours are marked read). */
export async function messagesThread(threadId: string, page: PageRequest | null = null): Promise<ThreadPage> {
  if (!hasLiveBackend()) return previewPage(threadId, page);
  return call("messages_thread", { threadId, page });
}

/** As the backend's `messaging::subject_from`: a body's first line as a
 * subject, cut at a word near the end and marked "…" when cut. */
export function subjectFrom(line: string, max: number): string {
  const whole = line.replace(/\s+/g, " ").trim();
  const chars = Array.from(whole);
  if (chars.length <= max || max < 2) return chars.slice(0, max).join("");
  const kept = chars.slice(0, max - 1).join("");
  const space = kept.lastIndexOf(" ");
  const atWord = space >= 0 && Array.from(kept.slice(0, space)).length * 4 >= (max - 1) * 3 ? kept.slice(0, space) : kept;
  return `${atWord.replace(/[ ,;:-]+$/, "")}…`;
}

/** You write to a member or the whole pool (Deliver: also into their
 * sessions run in AI Juggler, at their next turn boundary). */
export async function messagesSend(input: ComposeInput): Promise<ThreadPage> {
  if (!hasLiveBackend()) {
    const body = input.body.trim();
    if (!body) throw refused("A message needs a body.");
    record(`send:${input.to}:${input.deliver}`);
    const data = preview();
    let thread = input.thread_id ? data.threads.find((t) => t.id === input.thread_id) : undefined;
    const now = Date.now();
    if (!thread) {
      thread = { id: `thr-preview-${data.threads.length + 1}`, pool_id: input.pool_id, pool_name: "", subject: input.subject?.trim() || subjectFrom(body.split("\n")[0]!, 60), people: ["You"], count: 0, hop: 0, hop_cap: 6, state: "open", state_reason: null, updated_at_ms: now, last_from: "You", last_line: "", unread: 0 };
      data.threads.push(thread);
    }
    Object.assign(thread, { state: "open", state_reason: null, hop: 0, updated_at_ms: now, last_from: "You", last_line: body.split("\n")[0]!, count: thread.count + 1 });
    const message: MessageInfo = { id: `msg-preview-${now}`, thread_id: thread.id, from_name: "You", from_kind: "user", from_session_id: null, kind: input.kind ?? "note", subject: thread.subject, body, hop: 0, redacted: 0, to_all: input.to === "pool", at_ms: now, recipients: [] };
    (data.messages[thread.id] ??= []).push(message);
    changed();
    return previewPage(thread.id);
  }
  return call("messages_send", { input });
}

/** Your Deliver for one recipient of a message. */
export async function messagesDeliver(messageId: string, recipient: string): Promise<ThreadPage> {
  if (!hasLiveBackend()) {
    record(`deliver:${messageId}:${recipient}`);
    const data = preview();
    const threadId = Object.keys(data.messages).find((id) => data.messages[id]!.some((m) => m.id === messageId));
    const row = threadId && data.messages[threadId]!.find((m) => m.id === messageId)!.recipients.find((r) => r.id === recipient);
    if (!threadId || !row) throw refused("It wasn't sent to them");
    Object.assign(row, { state: "queued", deliverable: false, how: "Goes in at its next turn" });
    changed();
    return previewPage(threadId);
  }
  return call("messages_deliver", { messageId, recipient });
}

/** Your Deliver for everything waiting for a session run in AI Juggler. */
export async function messagesDeliverWaiting(sessionId: string): Promise<number> {
  if (!hasLiveBackend()) {
    record(`deliver-waiting:${sessionId}`);
    preview().needs = preview().needs.filter((n) => !(n.kind === "waiting" && n.session_id === sessionId));
    changed();
    return 1;
  }
  return call("messages_deliver_waiting", { sessionId });
}

let focused: string | null = null;
let replying: string | null = null;
/** The thread a pool's Messages tab opens on next (from Needs you);
 * `reply`: its reply box takes the focus (Home's Reply, D-118's mock). */
export function focusThread(threadId: string | null, reply = false): void {
  focused = threadId;
  replying = reply ? threadId : null;
  // E19: a Messages tab already open (a task's thread) takes it now.
  window.dispatchEvent(new Event(FOCUS_THREAD));
}
/** The event a Messages tab already open listens for. */
export const FOCUS_THREAD = "aij:focus-thread";
/** Whether this thread's reply box was asked for (taken once). */
export function takeReplyFocus(threadId: string): boolean {
  if (replying !== threadId) return false;
  replying = null;
  return true;
}
/** …taken once. */
export function takeFocusedThread(): string | null {
  const thread = focused;
  focused = null;
  return thread;
}

/** You pause, stop or resume (`open`) a thread. */
export async function messagesSetThread(threadId: string, to: "open" | "paused" | "stopped"): Promise<ThreadPage> {
  if (!hasLiveBackend()) {
    record(`thread:${threadId}:${to}`);
    const thread = preview().threads.find((t) => t.id === threadId);
    if (thread) Object.assign(thread, { state: to, state_reason: to === "open" ? null : `you ${to} it`, hop: to === "open" ? 0 : thread.hop });
    changed();
    return previewPage(threadId);
  }
  return call("messages_set_thread", { threadId, to });
}

/** You pause or resume a pool's messages. */
export async function messagesSetPool(poolId: string, paused: boolean): Promise<ThreadsPage> {
  if (!hasLiveBackend()) {
    record(`pool:${poolId}:${paused}`);
    const data = preview();
    data.paused = data.paused.filter((p) => p.pool_id !== poolId);
    if (paused) data.paused.push({ pool_id: poolId, pool_name: "", at_ms: Date.now(), reason: "you paused them" });
    data.needs = data.needs.filter((n) => !(n.kind === "pool_paused" && n.pool_id === poolId));
    changed();
    return messagesThreads({ poolId });
  }
  return call("messages_set_pool", { poolId, paused });
}

/** What about messages waits on you (Needs you). */
export async function messagesNeeds(): Promise<MessageNeedInfo[]> {
  if (!hasLiveBackend()) return preview().needs.map((n) => ({ ...n }));
  return call("messages_needs");
}

/** Your answer to a held ask: deliver (D-139: allowed and put into its
 * sessions at once), once (allowed, for their next turn), always (a rule in
 * this pool) or deny. On a chain paused at the hop limit, once is Deliver. */
export async function messagesAnswer(askId: string, answer: "deliver" | "once" | "always" | "deny"): Promise<void> {
  if (!hasLiveBackend()) {
    record(`answer:${askId}:${answer}`);
    preview().needs = preview().needs.filter((n) => n.ask_id !== askId);
    changed();
    return;
  }
  return call("messages_answer", { askId, answer });
}

/** One page of a pool's shared documents. */
export async function messagesDocs(poolId: string, page: PageRequest | null = null): Promise<DocsPage> {
  if (!hasLiveBackend()) {
    const docs = preview().docs.filter((d) => d.pool_id === poolId).sort((a, b) => b.at_ms - a.at_ms);
    return { docs: previewSlice(docs, page, "d", 20) };
  }
  return call("messages_docs", { poolId, page });
}

/** One shared document's text. */
export async function messagesDoc(poolId: string, docId: string): Promise<DocContent> {
  if (!hasLiveBackend()) {
    const doc = preview().docs.find((d) => d.id === docId && d.pool_id === poolId);
    if (!doc) throw refused("That document isn't in this pool");
    return { doc, text: preview().docText[docId] ?? "" };
  }
  return call("messages_doc", { poolId, docId });
}

/** You're typing in a session's message box, or stopped (a delivery
 * waits while you type). */
export async function messagesTyping(sessionId: string, typing: boolean): Promise<void> {
  if (!hasLiveBackend()) {
    record(`typing:${sessionId}:${typing}`);
    return;
  }
  return call("messages_typing", { sessionId, typing });
}

/** A pool's messages with every word of `query`, newest first. */
export async function messagesSearch(poolId: string, query: string): Promise<MessageInfo[]> {
  if (!hasLiveBackend()) {
    const words = query.toLowerCase().split(/\W+/).filter(Boolean);
    const data = preview();
    return data.threads
      .filter((t) => t.pool_id === poolId)
      .flatMap((t) => data.messages[t.id] ?? [])
      .filter((m) => words.length > 0 && words.every((w) => `${m.subject} ${m.body}`.toLowerCase().includes(w)))
      .reverse();
  }
  return call("messages_search", { poolId, query });
}

/** The pools linked with a pool (their members may message each other). */
export async function messagesLinks(poolId: string): Promise<string[]> {
  if (!hasLiveBackend()) return [...(preview().links[poolId] ?? [])];
  return call("messages_links", { poolId });
}

/** You link two pools, or take the link back. */
export async function messagesLink(poolId: string, other: string, on: boolean): Promise<string[]> {
  if (!hasLiveBackend()) {
    record(`link:${poolId}:${other}:${on}`);
    const links = preview().links;
    const set = (a: string, b: string) => {
      const list = (links[a] ??= []).filter((x) => x !== b);
      links[a] = on ? [...list, b] : list;
    };
    set(poolId, other);
    set(other, poolId);
    return [...links[poolId]!];
  }
  return call("messages_link", { poolId, other, on });
}

/** Calls `handler` when messages change (the backend's event, or the
 * preview's own writes). */
export function onMessagesChanged(handler: () => void): () => void {
  if (!hasLiveBackend()) {
    listeners.add(handler);
    return () => listeners.delete(handler);
  }
  // AJ-E805: not heard while the window is hidden; read once when it shows.
  return listenWhileShown<string[]>(MESSAGES_CHANGED, () => handler(), handler);
}

/** What waits on you about messages, kept current. */
/** D-118's mock (Home round 3): what an agent's question or waiting
 * message is about, by its Needs you subject (`message:<key>`): its
 * thread ("Export flow") and its pool, so the rail's row leads with the
 * subject, as a session's row leads with its title. */
export function useMessageAbout(): ReadonlyMap<string, { subject: string; context: string }> {
  const needs = useMessageNeeds();
  return useMemo(() => {
    const out = new Map<string, { subject: string; context: string }>();
    for (const need of needs) if ((need.kind === "question" || need.kind === "waiting") && need.thread) out.set(`message:${need.key}`, { subject: need.thread, context: need.pool_name });
    return out;
  }, [needs]);
}

export function useMessageNeeds(): MessageNeedInfo[] {
  const [needs, setNeeds] = useState<MessageNeedInfo[]>([]);
  useEffect(() => {
    let alive = true;
    const read = () => void messagesNeeds().then((next) => alive && setNeeds(next), () => undefined);
    read();
    const off = onMessagesChanged(read);
    return () => {
      alive = false;
      off();
    };
  }, []);
  return needs;
}
