/**
 * The canvas's palette: the open sessions this pool could take, to drag
 * onto the canvas (or add with the keyboard: Add puts it in the next free
 * place). While a member is dragged, it turns into the place to drop it
 * to take it out of the pool.
 *
 * D-126 §3: closed, it's one button, "Add a member", at the canvas's top
 * left (it was an always-open list beside the diagram); open, the same
 * button heads the list and folds it again.
 */
import { useState, type JSX, type PointerEvent, type ReactNode } from "react";
import { usePendingAdds } from "../../lib/pool-pending";
import { keep, keepInPlace, type Kept } from "../../lib/in-place";

import { AppIcon } from "../../components/AppIcon";
import { Button } from "../../components/primitives";
import { AppKindBadge } from "../../components/AppKindBadge";
import { appOfSession } from "../../lib/app-of";
import { IconGrip } from "../../components/icons-places";
import { IconPlus, IconRemove } from "../../components/icons-actions";
import type { InstanceInfo } from "../../types/generated/InstanceInfo";
import type { ProjectInfo } from "../../types/generated/ProjectInfo";
import { nameOf } from "./actions";
import { sessionNames } from "../../lib/session-titles";

/** Search shows once the palette holds more than this many. */
const SEARCH_FROM = 8;
/** The most shown at once; typing finds the rest. */
const SHOWN = 30;

export function Palette({
  poolId,
  sessions,
  projects,
  removing,
  open,
  onOpen,
  onStartDrag,
  onAdd,
  more,
  quiet = false,
  onTemplate,
  names: given,
}: {
  /** SK48-3: every session's one name (`sessionNames` over all of them),
   * so a candidate reads here as in the rail; without it, its own list's. */
  names?: ReadonlyMap<string, string>;
  /** SK-7: while the pool is set up, "Use a template" beside Add a member,
   * however many have joined (it went once a member did). */
  onTemplate?: () => void;
  /** The pool runs (D-126): no Add a member until it's asked for (Edit
   * setup's Who's in opens it); dragging a member out still shows here. */
  quiet?: boolean;
  /** Its pool: a row being added shows so at once (round 4 #5). */
  poolId: string;
  sessions: InstanceInfo[];
  /** D-62: every other candidate, by kind, with its reason. */
  more?: ReactNode;
  projects: ProjectInfo[];
  /** A member is being dragged: `over` while it's over the palette, `why`
   * when it can't be taken out. */
  removing: { over: boolean; why: string | null } | null;
  /** Unfolded (the canvas decides: folded on a narrow canvas). */
  open: boolean;
  onOpen: (open: boolean) => void;
  onStartDrag: (session: InstanceInfo, event: PointerEvent<HTMLElement>) => void;
  onAdd: (session: InstanceInfo) => void;
}): JSX.Element | null {
  const [words, setWords] = useState("");
  const adding = new Set(usePendingAdds(poolId).map((one) => one.ref));
  // Round 5: an added row stays where it was, marked added (no jump).
  const [kept, setKept] = useState<ReadonlyMap<string, Kept<InstanceInfo>>>(new Map());
  const query = words.trim().toLowerCase();
  const projectOf = (session: InstanceInfo) => projects.find((project) => project.id === session.project_id)?.name ?? null;
  // D-96 D: alike names told apart, as the nodes are (the rc27 pool pass);
  // SK48-3: by each session's one name, as everywhere else.
  const names = given ?? sessionNames(sessions);
  const named = (session: InstanceInfo) => names.get(session.id) ?? nameOf(session);
  const shown = keepInPlace(
    sessions.filter((session) => !query || `${named(session)} ${projectOf(session) ?? ""} ${session.account_label}`.toLowerCase().includes(query)).slice(0, SHOWN),
    kept,
    (session) => session.id,
  );

  if (removing) {
    return (
      <div
        data-canvas-palette
        data-testid="canvas-remove-zone"
        className={
          "pointer-events-auto flex w-60 flex-col items-center gap-1.5 rounded-xl border-2 border-dashed p-4 text-center text-meta shadow-card " +
          (removing.why ? "border-hairline bg-surface text-muted" : removing.over ? "border-danger bg-danger-soft text-danger" : "border-danger/60 bg-surface text-ink")
        }
      >
        <IconRemove width={18} height={18} aria-hidden="true" />
        {removing.why ?? "Drop here to take it out of the pool"}
      </div>
    );
  }
  const toggle = () => {
    setKept(new Map());
    onOpen(!open);
  };
  if (!open && quiet) return null;
  if (!open)
    return (
      <section data-canvas-palette aria-label="Add a member" className="pointer-events-auto flex w-fit items-center gap-1.5" data-testid="canvas-palette">
        <Button size="sm" variant="secondary" aria-expanded={false} onClick={toggle} className="shadow-card" data-testid="canvas-add-member">
          <IconPlus width={14} height={14} aria-hidden="true" />
          Add a member
        </Button>
        {onTemplate && (
          <Button size="sm" variant="secondary" onClick={onTemplate} className="shadow-card" data-testid="canvas-use-template">
            Use a template
          </Button>
        )}
      </section>
    );
  return (
    <section data-canvas-palette aria-label="Add a member" className="pointer-events-auto flex max-h-full w-60 flex-col rounded-xl border border-hairline bg-surface/95 shadow-card backdrop-blur" data-testid="canvas-palette">
      <button
        type="button"
        aria-expanded
        onClick={toggle}
        className="flex items-center gap-2 rounded-xl px-3 py-2 text-left text-meta font-semibold text-ink outline-none hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60"
        data-testid="canvas-add-member"
      >
        <IconPlus width={14} height={14} aria-hidden="true" />
        <span className="flex-1">Add a member</span>
        <span className="font-mono text-muted" aria-label={`${sessions.length} running ${sessions.length === 1 ? "session" : "sessions"} can join`}>
          {sessions.length}
        </span>
        <svg aria-hidden="true" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round">
          <path d="M6 15l6-6 6 6" />
        </svg>
      </button>
      {/* One scroll area under the header (the P6 walk at 1024 × 700: the
          list and More squeezed over each other and ran under the zoom bar). */}
      <div className="flex min-h-0 flex-col overflow-y-auto overscroll-contain" data-canvas-scroll data-testid="canvas-palette-body">
          <div className="flex flex-col gap-1.5 px-2 pb-2">
          {sessions.length === 0 ? (
            <p className="px-1 pb-1 text-label text-muted" data-testid="canvas-palette-empty">
              Every open session that can join is here already. Start one and it shows up here.
            </p>
          ) : (
            <>
              <p className="px-1 text-label text-muted">Drag one onto the diagram, or Add.</p>
              {sessions.length > SEARCH_FROM && (
                <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
                  type="search"
                  value={words}
                  onChange={(event) => setWords(event.target.value)}
                  placeholder="Find a session"
                  aria-label="Find a session to add"
                  className="h-8 rounded-lg border border-hairline bg-surface-2 px-2 text-meta text-ink outline-none placeholder:text-faint focus-visible:ring-1 focus-visible:ring-accent/60"
                />
              )}
              <ul className="flex flex-col gap-1" data-testid="canvas-palette-list">
                {shown.map(({ row: session, added }, at) => (
                  <li
                    key={session.id}
                    onPointerDown={(event) => {
                      if (added || (event.target as HTMLElement).closest("button")) return;
                      onStartDrag(session, event);
                    }}
                    className="group flex touch-none cursor-grab items-center gap-2 rounded-lg border border-dashed border-hairline bg-surface px-2 py-1.5 hover:border-accent/60 hover:bg-surface-2"
                    data-testid="canvas-palette-item"
                    data-session={session.id}
                  >
                    <IconGrip width={14} height={14} className="shrink-0 text-faint" aria-hidden="true" />
                    <AppIcon {...appOfSession(session)} size={16} />
                    {/* D-100: its App's kind, Desktop or CLI, beside the icon. */}
                    <AppKindBadge kind={session.kind === "desktop" ? "desktop" : "cli"} />
                    <span className="flex min-w-0 flex-1 flex-col">
                      <span className="truncate text-meta text-ink">{named(session)}</span>
                      <span className="truncate text-label text-faint">{[projectOf(session), session.account_label].filter(Boolean).join(" · ")}</span>
                    </span>
                    {added ? (
                      <output className="flex h-6 shrink-0 items-center text-label text-muted" data-testid="canvas-palette-added">
                        Added
                      </output>
                    ) : adding.has(`session:${session.id}`) ? (
                      <output className="flex h-6 shrink-0 items-center text-label text-muted" data-testid="canvas-palette-adding">
                        Adding…
                      </output>
                    ) : (
                      <button
                        type="button"
                        onClick={() => {
                          setKept((was) => keep(was, session.id, session, at));
                          onAdd(session);
                        }}
                        aria-label={`Add ${named(session)} to this pool`}
                        className="flex size-6 shrink-0 items-center justify-center rounded-md text-muted outline-none hover:bg-accent-soft hover:text-accent-hi focus-visible:ring-1 focus-visible:ring-accent/60"
                        data-testid="canvas-palette-add"
                      >
                        <IconPlus width={14} height={14} />
                      </button>
                    )}
                  </li>
                ))}
              </ul>
            </>
          )}
          </div>
          {more}
      </div>
    </section>
  );
}
