/**
 * 0.5.5 J20 stress fixtures (docs/design/growing-lists.md §5.6): the
 * lists that grow, each at its worst case. Invented, generic text only.
 * Used by `growing-lists-stress.spec.ts`.
 */
import { previewMac, type PreviewMac } from "../../../src/preview/processes-fixture";

const MIN = 60_000;
const WORDS = ["the retry", "the build", "the cart", "the login", "the export", "the schema", "the cache", "the router"];

/** Bot's thread: `count` turns over 60 days, newest first (as the seam keeps them). */
export function botTurns(now: number, count = 1_000, days = 60) {
  return Array.from({ length: count }, (_, n) => {
    const id = `t${count - n}`;
    return {
      id, cursor: id, at_ms: now - n * Math.floor((days * 24 * 60 * MIN) / count), question: `What changed in ${WORDS[n % WORDS.length]}? (${count - n})`,
      lang: "en", outcome: "rows", scope: null, rows: [], total: 0, tallies: [], unknown: null, shortcut: null,
      looked: { reach: "everything", scope: null, memories: 0 }, written: null, memory: null, used: [], live: true, redacted: false, flagged: false,
    };
  });
}

/** One pool thread of `count` messages, oldest first. */
export function threadMessages(now: number, count = 3_000) {
  return Array.from({ length: count }, (_, n) => ({
    id: `m${n}`, thread_id: "thr-big", from_name: n % 3 === 0 ? "You" : n % 3 === 1 ? "Planner" : "Builder", from_kind: n % 3 === 0 ? "user" : "agent",
    from_session_id: n % 3 === 0 ? null : n % 3 === 1 ? "sess-live-1" : "sess-done-1", kind: "note", subject: "A long thread", body: `Note ${n + 1}: ${WORDS[n % WORDS.length]} is done; next is ${WORDS[(n + 3) % WORDS.length]}.`,
    hop: 0, redacted: 0, to_all: false, at_ms: now - (count - n) * MIN, recipients: [],
  }));
}

export function bigThread(now: number, count: number) {
  return [{ id: "thr-big", pool_id: "pool-checkout", pool_name: "Checkout redesign", subject: "A long thread", people: ["Planner", "Builder", "You"], count, hop: 0, hop_cap: 6, state: "open", state_reason: null, updated_at_ms: now - MIN, last_from: "Builder", last_line: "Done.", unread: 0 }];
}

/** `count` tasks of one pool across the statuses, newest first. */
export function manyTasks(now: number, pool: string, count = 5_000) {
  const status = ["ready", "in_progress", "in_review", "todo", "done"];
  return Array.from({ length: count }, (_, n) => ({
    id: `aj-${n.toString(16).padStart(5, "0")}`, pool_id: pool, kind: "task", parent_id: null, title: `Task ${n + 1}: ${WORDS[n % WORDS.length]}`, status: status[n % status.length]!,
    stored_status: null, priority: "normal", holder: null, holder_session_id: null, blocked_by: [], waits_on: [], items: 0, items_done: 0, written_by: "Planner", by_agent: true,
    updated_at_ms: now - n * MIN, issue_label: null,
  }));
}

/** A Mac of `sessions` sessions (the preview's large Mac, 40 processes each), cloned from its 50. */
export function bigMac(sessions = 125): PreviewMac {
  const stub = globalThis as unknown as { location?: { search: string } };
  const had = stub.location;
  stub.location = { search: "?aij_processes=large" };
  const base = previewMac();
  if (had) stub.location = had;
  else delete stub.location;
  const app = base.apps[0]!;
  const first = app.sessions;
  app.sessions = Array.from({ length: sessions }, (_, s) => {
    const src = first[s % first.length]!;
    const lap = Math.floor(s / first.length);
    const off = lap * 1_000_000;
    return {
      ...src, key: `${src.key}-${lap}`, session_id: `${src.session_id}-${lap}`, title: `Session ${s + 1}`, root_pid: src.root_pid === null ? null : src.root_pid + off,
      processes: src.processes.map((p) => ({ ...p, pid: p.pid + off, parent_pid: p.parent_pid === null ? null : p.parent_pid + off, key: `${p.key}-${lap}` })),
    };
  });
  return base;
}
