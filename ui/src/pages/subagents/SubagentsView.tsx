/**
 * AJ-E1520 (0.3) — who works for a session: one line of counts ("3 working
 * now · 374 subagents · 1 session it started"), a search over task,
 * prompt, result and files (`type:` and `file:` narrow), a type, an
 * order and what needs attention, then one tree: what is working now
 * first, what finished by day under it. A session's tab and a project's
 * page show the same view, from the same read as the session's Overview
 * (`useSubagentRows`).
 */
import { matches } from "../../lib/shortcuts";
import { errorText } from "../../lib/bridge";
import { useLoadDeadline } from "../../lib/loading";
import { LoadingState } from "../../components/LoadingState";
import { useEffect, useMemo, useRef, useState, type JSX } from "react";
import { Picker, Segmented, type PickerOption } from "../../components/controls";
import type { SubagentRowInfo, SubagentsQuery } from "../../lib/ipc/subagents";
import { countParts } from "../../lib/subagents";
import { SubagentTree } from "./SubagentTree";
import type { RootRow } from "./tree-rows";
import { BASE, useSubagentRows, type SubagentsMeta, type SubagentsSource } from "./useSubagentRows";
import { kindWords, shareWords } from "./words";
import { Bone } from "../../components/skeleton";

/** The type filter's value for subagents with no type recorded (the
 * backend's `NO_KIND`). */
const NO_KIND = "-";
/** Its value for the sessions started (the backend's `SESSION_KIND`). */
const SESSION_KIND = "+session";

type ViewId = "attention" | "all";
export type SortId = "newest" | "tokens" | "longest";

const SORTS: PickerOption<SortId>[] = [
  { value: "newest", label: "Newest", hint: "The latest started first" },
  { value: "tokens", label: "Most tokens", hint: "With the ones each started" },
  { value: "longest", label: "Longest", hint: "The longest running first" },
];

/** What the view was set to, kept across a subagent's page (the list
 * comes back as it was left). */
export type ViewMemory = { view?: ViewId; sort?: SortId; kind?: string; typed?: string; groups?: { open: string[]; closed: string[] } };

/** What its subagents used of all the tokens, said once under the tree:
 * the sessions it started have their own, never counted here. */
function shareLine({ summary }: Pick<SubagentsMeta, "summary">, whose: string): string | null {
  const { share_pct, counted, sessions, sessions_further } = summary;
  if (share_pct === null) return null;
  const said = counted === "separate" ? `Its subagents used ${shareWords(share_pct)} of all tokens, with ${whose}` : `Its subagents used ${shareWords(share_pct)} of ${whose} tokens`;
  return sessions + sessions_further > 0 ? `${said}. A started session's tokens are its own.` : `${said}.`;
}

/** Needs attention, said in full: what its number is made of. */
function attentionWords({ failed, stopped, unknown, sessions_waiting }: SubagentsMeta["summary"]): string {
  const parts = [failed > 0 ? `${failed} failed` : null, stopped > 0 ? `${stopped} stopped` : null, unknown > 0 ? `${unknown} with no recorded end` : null, sessions_waiting > 0 ? `${sessions_waiting} waiting for you` : null].filter(Boolean);
  return parts.length > 0 ? parts.join(", ") : "Failed, stopped, waiting for you, or how it ended isn't on record";
}

export function SubagentsView({
  source,
  root = null,
  live = false,
  visible,
  now,
  onOpen,
  firstSort = "newest",
  whose = "this session's",
  height = "calc(100vh - 28rem)",
  keep,
  memory,
}: {
  source: SubagentsSource | null;
  /** The session the tree hangs from (none for a project's). */
  root?: RootRow | null;
  live?: boolean;
  visible: boolean;
  now: number;
  onOpen: (row: SubagentRowInfo) => void;
  firstSort?: SortId;
  /** Whose tokens the share is of ("this session's"). */
  whose?: string;
  height?: string;
  /** Where the list was scrolled. */
  keep: { current: number };
  /** What it was set to, when it was shown before. */
  memory?: { current: ViewMemory };
}): JSX.Element {
  const kept = memory?.current ?? {};
  const [view, setView] = useState<ViewId>(kept.view ?? "all");
  const [sort, setSort] = useState<SortId>(kept.sort ?? firstSort);
  const [kind, setKind] = useState<string>(kept.kind ?? "");
  const [typed, setTyped] = useState(kept.typed ?? "");
  const [search, setSearch] = useState((kept.typed ?? "").trim());
  const [groups, setGroups] = useState<{ open: string[]; closed: string[] }>(kept.groups ?? { open: [], closed: [] });
  useEffect(() => {
    if (memory) memory.current = { view, sort, kind, typed, groups };
  }, [memory, view, sort, kind, typed, groups]);
  useEffect(() => {
    const timer = window.setTimeout(() => setSearch(typed.trim()), 200);
    return () => window.clearTimeout(timer);
  }, [typed]);
  const filtered = view !== "all" || !!search || !!kind;
  // With nothing asked it is the one list every place shares.
  const query = useMemo<SubagentsQuery>(
    () => (!filtered && sort === "newest" && groups.open.length + groups.closed.length === 0 ? BASE : { view, search: search || null, kind: kind || null, sort, open: groups.open, closed: groups.closed }),
    [filtered, view, search, kind, sort, groups],
  );
  const { list, rows, meta } = useSubagentRows(source, query, visible, live);
  // AJ-E1552: the skeleton only while the first page is read, "Still
  // loading…" after 3 s (the read has its own deadline: then it fails and
  // says so below, with Try again).
  const firstRead = list.loading && rows.length === 0;
  const { slow } = useLoadDeadline(firstRead, "its subagents", { timeoutMs: Number.POSITIVE_INFINITY });
  const onGroup = (key: string, open: boolean) =>
    setGroups((now) => ({
      open: open ? [...now.open.filter((k) => k !== key), key] : now.open.filter((k) => k !== key),
      closed: open ? now.closed.filter((k) => k !== key) : [...now.closed.filter((k) => k !== key), key],
    }));
  const they = source?.kind === "project";
  const parts = meta && meta.state === "listed" ? countParts(meta.summary, they) : [];
  const listed = meta ? meta.summary.total + meta.summary.sessions + meta.summary.sessions_further : 0;
  const attention = meta?.summary.attention ?? 0;
  const types: PickerOption<string>[] = useMemo(
    () => [
      { value: "", label: "All types" },
      ...(meta?.kinds ?? []).map((k) =>
        k.kind === SESSION_KIND
          ? { value: k.kind, label: "Session", hint: `${k.count} ${k.count === 1 ? "session" : "sessions"} started` }
          : { value: k.kind, label: k.kind === NO_KIND ? "No type recorded" : (kindWords(k.kind) ?? k.kind), hint: `${k.count} ${k.count === 1 ? "subagent" : "subagents"}` },
      ),
    ],
    [meta?.kinds],
  );
  const searchBox = useRef<HTMLInputElement | null>(null);
  // AJ-E2810 R8: / goes to the search while the tab shows (not from a field).
  useEffect(() => {
    if (!visible) return undefined;
    const onKey = (event: KeyboardEvent) => {
      if (!matches("subagents-search", event)) return;
      event.preventDefault();
      searchBox.current?.focus();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [visible]);
  const share = meta ? shareLine(meta, whose) : null;
  return (
    <div className="flex w-full min-w-0 flex-col gap-3" data-testid="subagents-view">
      {parts.length > 0 && (
        <p className="flex flex-wrap items-baseline gap-x-1.5 gap-y-1 text-body text-muted" data-testid="subagents-summary">
          {parts.map((part, n) => (
            <span key={part.words} className="contents">
              {n > 0 && <span aria-hidden="true">·</span>}
              <span className={part.works ? "font-semibold text-ink" : undefined}>{part.words}</span>
            </span>
          ))}
          {meta?.reading && (
            <span className="ml-1 text-meta text-muted" role="status" data-testid="subagents-reading">
              · still reading a long session, more may appear
            </span>
          )}
        </p>
      )}
      {/* Nothing to filter, search or sort: no bar of dead controls. */}
      {!(meta && (meta.state !== "listed" || listed === 0)) && (
      <div className="flex flex-wrap items-center gap-2" data-testid="subagents-toolbar">
        <Segmented<ViewId>
          className="h-9 w-[15rem] max-w-full shrink-0"
          label="Which subagents and sessions"
          value={view}
          onChange={setView}
          testId="subagents-views"
          segments={[
            { value: "all", label: "All" },
            { value: "attention", label: attention > 0 ? `Needs attention ${attention}` : "Needs attention", title: meta ? attentionWords(meta.summary) : undefined },
          ]}
        />
        <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
          ref={searchBox}
          type="search"
          value={typed}
          onChange={(event) => setTyped(event.target.value)}
          placeholder="Search task, prompt, result, file:"
          aria-label="Search subagents (type: and file: narrow to one)"
          className="h-9 min-w-[12rem] max-w-80 flex-1 rounded-xl border border-frame bg-control px-3 text-body text-ink placeholder:text-muted outline-none hover:bg-control-hi focus-visible:ring-2 focus-visible:ring-accent/60"
          data-testid="subagents-search"
        />
        <div className="ml-auto flex items-center gap-2">
          <Picker<string> choice value={kind} options={types} onChange={setKind} ariaLabel="Type" prefix="Type:" heading="Type" testId="subagents-type" disabled={types.length < 3 && !kind} reason="They are all one type." />
          <Picker<SortId> choice value={sort} options={SORTS} onChange={setSort} ariaLabel="Sort" prefix="Sort:" heading="Sort by" testId="subagents-sort" />
        </div>
      </div>
      )}
      {firstRead ? (
        <LoadingState
          state="loading"
          slow={slow}
          what="its subagents"
          skeleton={
            <output className="flex flex-col gap-1.5" aria-label="Loading its subagents" data-testid="subagents-loading">
              {[0, 1, 2, 3].map((row) => (
                <Bone key={row} className="h-11 rounded-lg" />
              ))}
            </output>
          }
          empty={null}
          onRetry={list.refresh}
        >
          {null}
        </LoadingState>
      ) : list.error !== null && rows.length === 0 ? (
        // A read that failed says so (the E28 walk: an empty table with
        // its headers looked like "none", which it may not be).
        <p className="text-body text-ink-2" role="alert" data-testid="subagents-unread">
          Its subagents couldn't be read: {errorText(list.error)}{" "}
          <button type="button" className="rounded text-accent-hi underline-offset-2 hover:underline" onClick={list.refresh}>
            Try again
          </button>
        </p>
      ) : meta && meta.state !== "listed" ? (
        <p className="text-body text-ink-2" data-testid="subagents-unlisted" data-state={meta.state}>
          {meta.reason ?? "There's no record of these subagents on this computer."}
        </p>
      ) : meta && listed === 0 ? (
        <p className="text-body text-ink-2" data-testid="subagents-empty">
          {whose === "this session's" ? "This session hasn't started any subagents or sessions." : "None of these sessions has started a subagent."}
        </p>
      ) : rows.length === 0 && filtered ? (
        <div className="flex flex-col items-start gap-2 rounded-card border border-dashed border-hairline px-4 py-6" data-testid="subagents-none-match">
          <p className="text-body text-ink">{view === "attention" && !search && !kind ? "Nothing needs your attention." : "Nothing matches."}</p>
          <button type="button" className="rounded text-meta text-accent-hi underline-offset-2 hover:underline" onClick={() => (setView("all"), setTyped(""), setKind(""))}>
            Show all {listed.toLocaleString()}
          </button>
        </div>
      ) : (
        <SubagentTree rows={rows} root={root} label="Subagents and sessions" now={now} onOpen={onOpen} onGroup={onGroup} hasMore={list.hasMore} onNearEnd={list.loadMore} height={height} keep={keep} />
      )}
      {share && (
        <p className="text-meta text-muted" title={meta?.summary.tokens ? `${meta.summary.tokens.toLocaleString()} tokens: part of the session's total, not added to it` : undefined} data-testid="subagents-share">
          {share}
        </p>
      )}
      {meta?.conversations_note && (
        <p className="text-meta text-ink-2" data-testid="subagents-note">
          {meta.conversations_note}
        </p>
      )}
      {meta && meta.summary.tokens === null && meta.summary.total > 0 && (
        <p className="text-meta text-ink-2">Tokens per subagent: not recorded by {meta.tool || "its tool"}.</p>
      )}
      <span className="sr-only" aria-live="polite">
        {meta && filtered ? `${meta.matched} ${meta.matched === 1 ? "matches" : "match"}` : ""}
      </span>
    </div>
  );
}
