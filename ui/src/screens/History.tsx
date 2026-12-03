/**
 * AJ-E1007, AJ-E1536 — History you can scan: every session that has
 * ended, AI Juggler's and the ones started outside it (AJ-E1529), each
 * named by what it was about (its title, else the first thing asked),
 * with its tool, project and account marks, opening its page. One search
 * covers the title, project, account, tool, model, branch, date
 * (YYYY-MM-DD) and, for AI Juggler's sessions, the transcript text (a
 * local index; the matching words show in context). Ended and Archived
 * are separate lists. Replay, Archive and Delete… are in the row's ⋯
 * menu (and on right-click), with every other item for what it is;
 * Delete is its own confirmed dialog naming what goes and what stays.
 */
import { showToast } from "../components/Toast";
import { useEffect, useMemo, useRef, useState, type JSX } from "react";
import { ActionHostProvider, useActionHost } from "../components/ItemMenu";
import type { ActionHost } from "../lib/actions";
import { ReplayDialog } from "../components/ReplayDialog";
import { DeleteInstanceDialog } from "../components/DeleteInstanceDialog";
import { EmptyList, PagedSessions, dayWords, useSessionRows, type Row } from "../pages/SessionsList";
import { Page } from "../components/Page";
import { sessionsQuery, type SessionsCountsInfo } from "../lib/ipc/sessions";
import { refreshPaged } from "../lib/paged";
import { historyKey } from "../lib/prefetch-data";
import { providerDisplayName } from "../lib/providers";
import { cliAppName } from "../lib/app-name";
import { archivedHereWords } from "../lib/archive-words";
import { lastDesktopApp, useKnownPlaces } from "../lib/places";
import { outsideSearchStatus } from "../lib/ipc/outsideSearch";
import { errorText, hasLiveBackend } from "../lib/bridge";
import { instanceArchive, instanceUnarchive, transcriptSearch } from "../lib/ipc/session-history";
import type { TranscriptHitInfo } from "../types/generated/TranscriptHitInfo";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import { OutsideSearchLink } from "../components/OutsideSearchSetting";
import { SEGMENTED_TRACK, SELECTED_STRONG } from "../components/controls/selected";
import { FacetChips, type FacetChip } from "../components/related/FacetChips";
import { useBelongs } from "../components/related/local";
import { NO_FILTERS, filtersOn, passesChosen, type FacetKind, type Filters } from "../components/related/order";
import { chosenKey, useFacetNames, useFacets } from "../components/related/useFacets";
import { UnlinkedHits } from "../components/usage/UnlinkedHits";

/** History's filters, the related lists' chips (a project's tab: no Project). */
const CHIPS: readonly FacetChip[] = [{ kind: "project", label: "Project" }, { kind: "app", label: "App" }, { kind: "tool", label: "Tool" }];
type ListId = "ended" | "archived";
function localDate(ms: number): string {
  const at = new Date(ms);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${at.getFullYear()}-${pad(at.getMonth() + 1)}-${pad(at.getDate())}`;
}

/** Does every word of `query` match one of these fields? */
function matchesWords(fields: (string | null | undefined)[], query: string): boolean {
  const text = fields.filter(Boolean).join(" ").toLowerCase();
  return query
    .toLowerCase()
    .split(/\s+/)
    .filter(Boolean)
    .every((word) => text.includes(word));
}

/** Does every word of `query` match one of the Instance's fields? */
export function matchesFields(session: InstanceInfo, project: string, query: string): boolean {
  return matchesWords(
    [
      session.label,
      session.title,
      project,
      session.account_label,
      session.provider,
      providerDisplayName(session.provider),
      session.model,
      session.git_branch,
      localDate(session.started_at_ms),
      session.last_activity_ms ? localDate(session.last_activity_ms) : null,
    ],
    query,
  );
}

/** A row's fields for the search: the session's, or the conversation's. */
function rowMatches(row: Row, project: string, query: string): boolean {
  if (row.item.kind !== "conversation") return matchesFields(row.item.session, project, query);
  const c = row.item.conversation;
  return matchesWords(
    [
      row.title,
      project,
      c.account_label,
      c.tool,
      providerDisplayName(c.tool),
      c.git_branch,
      c.started_ms ? localDate(c.started_ms) : null,
      c.last_activity_ms ? localDate(c.last_activity_ms) : null,
    ],
    query,
  );
}

/** A hit's key: its session, or (AJ-E1538) an outside conversation's
 * account and id, as the rows name them. */
export function hitKey(hit: TranscriptHitInfo): string {
  return hit.session_id ?? `${hit.account_id ?? ""}:${hit.conversation_id ?? ""}`;
}

/** Every session that has ended (a project's History tab: its own). */
export function History({
  sessions,
  projects,
  accounts = [],
  onChanged,
  initialQuery = "",
  projectId: fixedProject,
}: {
  sessions: InstanceInfo[];
  projects: ProjectInfo[];
  /** The profiles, for the account filter. */
  accounts?: AccountInfo[];
  onChanged: () => void;
  /** ⌘K's "Search History for …" (the 0.2 walk, F7): the words to search. */
  initialQuery?: string;
  /** 0.3: a project page's History tab: that project's past sessions,
   * without the page's own title. */
  projectId?: string;
}): JSX.Element {
  const live = hasLiveBackend();
  const [list, setList] = useState<ListId>("ended");
  const [query, setQuery] = useState(initialQuery);
  // The backend's search waits for typing to pause; the preview's is instant.
  const [searched, setSearched] = useState("");
  const [snippets, setSnippets] = useState<Map<string, string>>(new Map());
  const [searching, setSearching] = useState(false);
  const [found, setFound] = useState<number | null>(null);
  const [counts, setCounts] = useState<SessionsCountsInfo | null>(null);
  // AJ-E1538: whether outside sessions' words are searched (opt-in).
  const [everyWord, setEveryWord] = useState(false);
  useEffect(() => void outsideSearchStatus().then((info) => setEveryWord(info.enabled), () => null), []);
  // Filters (the review of 0.1.4; F-K2-5): a project, an App, a tool,
  // each offering what the others' choices leave, with its count.
  const [filters, setFilters] = useState<Filters>(NO_FILTERS);
  const filtered = filtersOn(filters) > 0;
  // A session ended, was archived or went: the filters' values read again.
  const [stamp, setStamp] = useState(0);
  const [replay, setReplay] = useState<{ id: string; tool: string } | null>(null);
  // AJ-E3619 rank 25: the session, so the confirm names it and offers Archive instead.
  const [deleting, setDeleting] = useState<InstanceInfo | null>(null);
  const searchRef = useRef<HTMLInputElement | null>(null);
  const names = new Map(projects.map((project) => [project.id, project.name]));
  const projectName = (id: string | null) => (id ? (names.get(id) ?? "") : "");
  const host = useActionHost();
  const openSession = (id: string) => host.openSessionById?.(id);
  const all = useSessionRows(live ? [] : sessions, {}, openSession, Date.now());
  // A project's History tab leaves the keyboard on its tab (APG tabs).
  useEffect(() => void (fixedProject ? undefined : searchRef.current?.focus()), [fixedProject]);
  useEffect(() => {
    const trimmed = query.trim();
    if (!live) {
      setSearched(trimmed);
      return;
    }
    setSearching(trimmed.length >= 2);
    const timer = window.setTimeout(() => setSearched(trimmed), 250);
    return () => window.clearTimeout(timer);
  }, [query, live]);
  // The preview's transcript words (the backend searches them itself).
  useEffect(() => {
    if (live) return;
    const trimmed = query.trim();
    if (trimmed.length < 2) {
      setSnippets(new Map());
      return;
    }
    let alive = true;
    setSearching(true);
    const timer = window.setTimeout(() => {
      transcriptSearch(trimmed)
        .then((hits) => alive && setSnippets(new Map(hits.map((hit) => [hitKey(hit), hit.snippet]))))
        .catch(() => alive && setSnippets(new Map()))
        .finally(() => alive && setSearching(false));
    }, 250);
    return () => {
      alive = false;
      window.clearTimeout(timer);
    };
  }, [query, live]);
  const archived = (session: InstanceInfo) => session.lifecycle === "archived";
  // The desktop app a closed session was last open in, for its mark's words.
  const places = useKnownPlaces();
  const lastApp = (c: { account_id: string; tool: string; id: string }) => lastDesktopApp(places, c.account_id, c.tool, c.id);
  const sessionOf = (row: Row) => (row.item.kind === "conversation" ? null : row.item.session);
  const snippetOf = (row: Row) =>
    row.snippet ??
    (row.item.kind === "conversation"
      ? snippets.get(`${row.item.conversation.account_id}:${row.item.conversation.id}`)
      : snippets.get(row.item.session.id));
  // The design preview's rows (no backend): narrowed here, as before.
  const localRows = () =>
    all
      .filter((row) => !row.live)
      .filter((row) => {
        const session = sessionOf(row);
        // Archived here: AI Juggler's own, or another app's archived in AI
        // Juggler (0.4.1). One its app archived stays under Ended, marked.
        const shelved = session !== null ? archived(session) : row.item.kind === "conversation" && row.item.conversation.archived_here === true;
        return list === "archived" ? shelved : !shelved;
      })
      .filter((row) => fixedProject === undefined || row.projectId === fixedProject)
      .filter((row) => !searched || snippetOf(row) !== undefined || rowMatches(row, projectName(row.projectId), searched))
      .map((row) => ({ ...row, snippet: snippetOf(row) ?? null }));
  const belongs = useBelongs(!live);
  const scope = sessionsQuery({ which: list, text: searched || null, project_id: fixedProject ?? null });
  const facets = useFacets(`history:${list}|${fixedProject ?? ""}|${searched}`, scope, filters, (chosen) => localRows().filter((row) => passesChosen(belongs(row), chosen)).map(belongs), true, stamp);
  const nameOf = useFacetNames(accounts, projects, facets);
  const archivedCount = live
    ? (counts?.archived ?? 0)
    : sessions.filter(archived).length + all.filter((row) => !row.live && row.item.kind === "conversation" && row.item.conversation.archived_here === true).length;

  // What the preview pages changes with its inputs; the backend's list is
  // read again when a session ends, is archived or goes.
  const version = useMemo(
    () => (live ? "" : `${sessions.length}:${all.length}:${snippets.size}:${sessions.map((s) => `${s.id}${s.status}${s.lifecycle ?? ""}`).join(",")}`),
    [live, sessions, all.length, snippets],
  );
  const changes = useMemo(() => sessions.map((s) => `${s.id}:${s.status}:${s.lifecycle ?? ""}`).join(","), [sessions]);
  // Only when a session changed since it opened (the list reads itself then; 0.3.4).
  const readFor = useRef(changes);
  useEffect(() => {
    if (!live || readFor.current === changes) return;
    readFor.current = changes;
    refreshPaged("history:");
    setStamp((now) => now + 1);
  }, [live, changes]);
  const changed = () => {
    refreshPaged("history:");
    setStamp((now) => now + 1);
    onChanged();
  };

  // AJ-E1503: archiving answers in a toast, with Undo (the other way).
  const act = async (session: InstanceInfo, run: () => Promise<unknown>, done: string, undo: () => Promise<unknown>) => {
    const app = cliAppName(session.provider, session.account_label);
    const label = session.project_id ? `${projectName(session.project_id)} · ${app}` : app;
    try {
      await run();
      showToast({
        id: `archive:${session.id}`,
        message: `${label}: ${done}.`,
        // Undo under the words: a long name never runs under it (rc31)
        actionBelow: true,
        undo: {
          onUndo: async () => {
            await undo();
            changed();
          },
        },
      });
      changed();
    } catch (cause) {
      showToast({ tone: "warning", message: `${label}: ${errorText(cause)}` });
    }
  };

  // AJ-E1537: what History gives each row's menu.
  const historyHost: ActionHost = {
    replay: (session) => setReplay({ id: session.id, tool: session.provider }),
    archive: (session) => act(session, () => instanceArchive(session.id), "archived — nothing deleted", () => instanceUnarchive(session.id)),
    unarchive: (session) => act(session, () => instanceUnarchive(session.id), "unarchived", () => instanceArchive(session.id)),
    isArchived: archived,
    deleteHistory: (session) => setDeleting(session),
  };

  return (
    <Page
      title={fixedProject ? undefined : "History"}
      subtitle="Every session that has ended, in AI Juggler and in your other apps, by day."
      testId="history"
      actions={
        <div role="tablist" aria-label="Which sessions" className={`flex ${SEGMENTED_TRACK}`}>
          {(
            [
              { id: "ended", label: "Ended" },
              { id: "archived", label: `Archived (${archivedCount})` },
            ] as const
          ).map((tab) => (
            <button
              key={tab.id}
              type="button"
              role="tab"
              aria-selected={list === tab.id}
              onClick={() => setList(tab.id)}
              className={"rounded-[7px] px-3 py-1 text-meta " + (list === tab.id ? SELECTED_STRONG : "font-medium text-ink-2 hover:bg-hover hover:text-ink")}
              data-testid={`history-tab-${tab.id}`}
            >
              {tab.label}
            </button>
          ))}
        </div>
      }
    >
      <div className="flex flex-col gap-2">
        <div className="flex flex-wrap items-center gap-2">
          <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
            ref={searchRef}
            type="search"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Search by title, project, branch, date or what was said"
            aria-label="Search history"
            className="h-9 min-w-[min(24rem,100%)] flex-1 rounded-lg border border-hairline bg-surface px-3 text-body text-ink placeholder:text-muted"
            data-testid="history-search"
          />
          {/* D-62: an App as the rail and every page name it; the tool is its own filter. */}
          <FacetChips chips={CHIPS.filter((chip) => !(fixedProject && chip.kind === "project"))} facets={facets} filters={filters} nameOf={nameOf} onChange={(kind: FacetKind, value) => setFilters((now) => ({ ...now, [kind]: value }))} testIdOf={(kind) => `history-filter-${kind}`} />
          {filtered && (
            <button
              type="button"
              onClick={() => setFilters(NO_FILTERS)}
              className="h-8 rounded-full px-2.5 text-meta text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60"
              data-testid="history-filter-clear"
            >
              Clear filters
            </button>
          )}
        </div>
        {/* What the search reaches, said while searching (the review of
            0.1.4: a four-line paragraph headed the page). */}
        {query.trim() && (
          <p className="text-meta text-ink-2" data-testid="history-scope">
            {everyWord ? "Words are searched in every session." : "Words are searched in AI Juggler's sessions; Settings › Privacy turns it on for the rest."}
          </p>
        )}
      </div>
      <p className="sr-only" aria-live="polite" data-testid="history-status">
        {searching ? "Searching transcripts…" : found === null ? "" : `${found} found`}
      </p>
      <ActionHostProvider host={historyHost}>
        <PagedSessions
          listKey={historyKey(list, searched, version) + (fixedProject || filtered ? `|${fixedProject ?? ""}|${chosenKey(filters)}` : "")}
          query={{ ...scope, project_id: filters.project ?? scope.project_id, app_id: filters.app, tool_id: filters.tool }}
          local={() => localRows().filter((row) => passesChosen(belongs(row), filters))}
          onOpenSession={openSession}
          projects={projects}
          onCounts={setCounts}
          onTotal={(total) => {
            setFound(total);
            if (live) setSearching(false);
          }}
          empty={
            query.trim() ? <EmptyList empty={<>Nothing matches “{query.trim()}”{searching ? " yet — still searching transcripts" : ""}.{!everyWord && <> Words said in sessions started outside AI Juggler aren&apos;t searched (<OutsideSearchLink />).</>}</>} />
              : list === "archived"
                ? "Nothing archived. Archive an ended session to tidy the rail — nothing is deleted."
                : "No ended sessions yet."
          }
          badge={(row) => {
            const session = sessionOf(row);
            // rc7 walk: one its app archived read as plainly ended. It stays
            // under Ended (archiving here is AI Juggler's), marked.
            const other = row.item.kind === "conversation" ? row.item.conversation : null;
            const here = other?.archived_here === true;
            const inApp = !here && other?.app_archived === true;
            return (session && archived(session)) || here || inApp ? (
              <span
                className="shrink-0 rounded-full bg-surface-2 px-2 py-0.5 text-label text-muted"
                data-testid={inApp ? "history-archived-in-app" : here ? "history-archived-here" : undefined}
                title={here && other ? archivedHereWords(other, lastApp(other)) : undefined}
              >
                {inApp ? "Archived in its app" : "Archived"}
              </span>
            ) : null;
          }}
          below={(row) => {
            const snippet = snippetOf(row);
            return snippet ? (
              <p className="mx-4 mb-2.5 ml-[3.75rem] rounded-md bg-surface-2/60 px-2.5 py-1.5 text-meta text-ink" data-testid="history-snippet">
                {snippet}
              </p>
            ) : null;
          }}
          groupOf={(row) => dayWords(row.last, Date.now())}
        />
      </ActionHostProvider>
      <UnlinkedHits className="mt-6" hidden={Boolean(fixedProject) || list !== "ended" || query.trim() !== ""} />
      {replay && <ReplayDialog sessionId={replay.id} tool={replay.tool} onClose={() => setReplay(null)} />}
      {deleting && (
        <DeleteInstanceDialog
          sessionId={deleting.id}
          name={[deleting.project_id ? projectName(deleting.project_id) : null, cliAppName(deleting.provider, deleting.account_label)].filter(Boolean).join(" · ")}
          onArchive={archived(deleting) ? undefined : () => (setDeleting(null), void historyHost.archive?.(deleting))}
          onClose={(deleted) => {
            setDeleting(null);
            if (deleted) {
              showToast({ message: "Deleted." });
              changed();
            }
          }}
        />
      )}
    </Page>
  );
}
