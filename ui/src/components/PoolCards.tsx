import { useState, type JSX, type ReactNode } from "react";

import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { CardField, ContextCard, PoolMemberRow } from "../lib/ipc/pools";
import type { PagedList as Paged } from "../lib/paged";
import { roleLabel } from "../lib/pools";
import { agoWords } from "../lib/time-words";
import { sessionState, STATE_TONE } from "../lib/rail-items";
import { useActionHost } from "./ItemMenu";
import { sessionNames, shortName } from "../lib/session-titles";
import { PagedList } from "./PagedList";
import { ProjectMark } from "./ProjectMark";
import { ToolMark } from "./ToolMark";
import { ShellOnly, useShellOnly } from "./ShellOnly";

/**
 * AJ-E1703: a pool's context cards, as rows like Home's — name, place
 * (project · app · profile), state in the rail's one vocabulary (AJ-E2104),
 * tool and last activity — with the rest behind each row's
 * disclosure: its role, what it says it's doing (marked as its own
 * words), its task and the files it changed. A field AI Juggler doesn't
 * know says "Unavailable" and why (D-06).
 *
 * A page at a time (I6): a big project's pool holds every session it ever
 * ran. A member the rail holds shows its live state; the rest, the state
 * their page was read with.
 */
/** `renderOwn`: a row's own choices in its pool, behind its disclosure
 * (the pool page's List view: what it may do on its own there, the rc2
 * walk P5). */
// `names`: a page's own names for its members (a pool's page: its
// diagram's, AJ-E2314 L3); the rest by `sessionNames`.
export function PoolCardRows({ list, sessions, now, names: page, renderOwn, renderRole }: { list: Paged<PoolMemberRow>; sessions: InstanceInfo[]; now: number; names?: ReadonlyMap<string, string>; renderOwn?: (row: PoolMemberRow, name: string) => ReactNode; renderRole?: (row: PoolMemberRow, name: string) => ReactNode }): JSX.Element {
  const all = sessionNames(sessions);
  const names = page ? new Map([...all, ...page]) : all;
  return (
    <PagedList
      list={list}
      keyOf={(row) => row.session.id}
      label="Sessions in this pool"
      rowHeight={56}
      skeletonRows={3}
      testId="pool-cards"
      // AJ-E3605 (D-117): a pool's member rows on their box's tone, no edge, no rules.
      calm
      empty={<p className="text-xs text-ink-2">No sessions here yet. Move one in from its menu in the list.</p>}
      renderRow={(row) => <CardRow card={row.card} session={sessions.find((session) => session.id === row.session.id) ?? row.session} named={names} now={now} heldBy={row.held_by} own={renderOwn ? (name) => renderOwn(row, name) : undefined} role={renderRole ? (name) => renderRole(row, name) : undefined} />}
    />
  );
}

/** `heldBy`: a sealed pool holds it out of this one (D-62, the P7 walk):
 * shown greyed, saying where it is. */
function CardRow({ card, session, named, now, heldBy = null, own, role }: { card: ContextCard; session: InstanceInfo; named?: ReadonlyMap<string, string>; now: number; heldBy?: string | null; own?: (name: string) => ReactNode; role?: (name: string) => ReactNode }): JSX.Element {
  // SK-13: its role set in its row, as its card's ⋯ sets it on the canvas.
  const roleHere = role && !heldBy ? role : undefined;
  const host = useActionHost();
  const [open, setOpen] = useState(false);
  // The rail's words and dot (Asks you, Working, Idle, Ended).
  const said = sessionState(session);
  const detailId = `pool-card-${card.session_id}`;
  // The session's one title, the rail's and its page's (label, title,
  // else its facts, D-96: "web · started 1:14 AM"): the card's own fallback said
  // "its folder" where the rail named the same session (the 0.3
  // re-render).
  // One rule with the canvas (the rc12 walk: the list showed the whole
  // first prompt while the canvas said its first words).
  // SK48-3: and told apart as everywhere else ("(1)"), by the one name.
  const name = named?.get(session.id) ?? shortName(session);
  // Why it works through its shell only, written out (the rc19 walk: the
  // chip alone never said why).
  const shell = useShellOnly(session.provider, session.account_id, session.project_id);
  return (
    // H44: the row measures itself (a List view beside the inspector at
    // 1024 px is ~500 px wide): short of room, the tool says itself by its
    // mark alone and the gaps and time close up, so the name keeps real room.
    <div data-home-item data-testid="pool-card" data-held={heldBy ? "" : undefined} className={"@container/card" + (heldBy ? " opacity-60" : "")}>
      <div className="flex items-center">
        <button
          type="button"
          data-home-row
          className="flex min-w-0 flex-1 items-center gap-2.5 px-4 py-2.5 text-left @min-[40rem]/card:gap-3.5 outline-none hover:bg-surface-2 focus-visible:ring-1 focus-visible:ring-inset focus-visible:ring-accent/60"
          onClick={() => host.openSessionById?.(card.session_id)}
        >
          <span
            aria-hidden="true"
            data-state-dot={said.state}
            className={"size-2 shrink-0 rounded-full " + STATE_TONE[said.state].dot}
          />
          <ProjectMark projectId={session.project_id} size={16} />
          <span className="flex min-w-0 flex-1 flex-col">
            {/* The name gives way, never its state ("En…" at 1024 px). */}
            <span className="flex min-w-0 items-baseline gap-1 text-sm">
              {/* Cut with an ellipsis, the whole name on hover; its text
                  stays whole for screen readers. */}
              <span className="truncate text-ink" title={name} data-testid="pool-card-name">
                {name}
              </span>
              <span className="shrink-0 whitespace-nowrap text-faint">
                · <span className={said.tone} data-testid="pool-card-state">{said.word}</span>
              </span>
            </span>
            <span className="truncate text-xs text-faint">{card.place}</span>
            {shell && (
              // SK48-4: whole, on as many lines as it takes (it was cut
              // at "…can't read the pool, p…").
              <span className="text-xs text-muted [overflow-wrap:anywhere]" data-testid="pool-card-shell-why">
                {shell}
              </span>
            )}
          </span>
          <span className="flex shrink-0 items-center gap-1.5 text-xs text-muted" title={card.tool} data-testid="pool-card-tool">
            <ToolMark tool={session.provider} size={12} className="shrink-0" />
            {/* The place line names the profile; the tool stands alone here
                (H44: by its mark alone in a narrow row, named on hover and
                to screen readers). */}
            <span className="sr-only @min-[40rem]/card:not-sr-only">{card.tool}</span>
          </span>
          {heldBy ? (
            <span className="shrink-0 rounded-md bg-surface-3 px-1.5 text-label text-ink-2" data-testid="pool-card-held">
              in {heldBy} (sealed)
            </span>
          ) : (
            card.role === "lead" && !roleHere && <span className="shrink-0 rounded-md bg-accent-soft px-1.5 text-label text-accent-hi">Lead</span>
          )}
          <ShellOnly tool={session.provider} account={session.account_id} project={session.project_id} inRow />
          <span className="w-[4.5rem] shrink-0 whitespace-nowrap text-right @min-[40rem]/card:w-20 font-mono text-xs text-faint">
            {card.last_activity_ms === null ? "—" : agoWords(card.last_activity_ms, now)}
          </span>
        </button>
        {roleHere && (
          // H45: one width for every role (Reviewer is the widest), so the
          // tool and the time line up row to row whatever role each holds.
          <span className="ml-1 flex min-w-[7.75rem] shrink-0" data-testid="pool-card-role">
            {roleHere(name)}
          </span>
        )}
        <button
          type="button"
          aria-expanded={open}
          aria-controls={detailId}
          aria-label={`${open ? "Hide" : "Show"} what ${name} is doing`}
          onClick={() => setOpen((shown) => !shown)}
          className="mr-2 flex size-7 shrink-0 items-center justify-center rounded-md text-faint outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60"
          data-testid="pool-card-more"
        >
          <svg aria-hidden="true" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round">
            <path d={open ? "M6 15l6-6 6 6" : "M6 9l6 6 6-6"} />
          </svg>
        </button>
      </div>
      {open && (
        <dl id={detailId} className="grid grid-cols-[max-content_1fr] gap-x-4 gap-y-1.5 border-t border-hairline/40 px-4 py-2.5 text-label" data-testid="pool-card-detail">
          <dt className="text-muted">Role</dt>
          <dd className="text-ink">{roleLabel(card.role)}</dd>
          {own && !heldBy && (
            <>
              <dt className="pt-1 text-muted">On its own</dt>
              <dd data-testid="pool-card-own">{own(name)}</dd>
            </>
          )}
          <dt className="text-muted">It says</dt>
          <dd data-testid="pool-card-said">
            <Field field={card.said} said />
          </dd>
          {shell && (
            <>
              <dt className="text-muted">Agent tools</dt>
              <dd className="text-ink" data-testid="pool-card-detail-shell">
                {shell}
              </dd>
            </>
          )}
          <dt className="text-muted">Task</dt>
          <dd>
            <Field field={card.task} />
          </dd>
          <dt className="text-muted">Files changed</dt>
          <dd data-testid="pool-card-files">
            {card.files_unavailable ? (
              <span className="text-faint">{card.files_unavailable}</span>
            ) : card.files.length === 0 ? (
              <span className="text-muted">None yet</span>
            ) : (
              <ul className="flex flex-col gap-0.5 font-mono text-label text-ink">
                {card.files.map((file) => (
                  <li key={file} className="truncate">
                    {file}
                  </li>
                ))}
              </ul>
            )}
          </dd>
        </dl>
      )}
    </div>
  );
}

/** One field: its value, or why it's unavailable. What the agent says is
 * marked as its own words. */
function Field({ field, said = false }: { field: CardField; said?: boolean }): JSX.Element {
  if (field.value === null) return <span className="text-faint">{field.unavailable ?? "Unavailable"}</span>;
  return (
    <span className="text-ink">
      {said ? `“${field.value}”` : field.value}
      {said && <span className="ml-1.5 text-label text-faint">said by the agent</span>}
    </span>
  );
}
