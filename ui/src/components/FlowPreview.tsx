/**
 * AJ-E3618 (D-126, WIZ-8): the live preview for a making screen that has
 * no diagram of its own (Add a fresh app, Notifications' "Looks like
 * this", a new project): what is about to be made, in the words and look
 * of the result, matching the form as it changes. It goes in
 * `FlowLayout`'s `preview` slot; `FlowPreviewStrip` is its folded form,
 * for the `summary` slot under 960 px.
 *
 * - The frame is the pool wizard's preview's (`NewPoolPreview`): a raised
 *   card, its label in quiet capitals, the result's own line on an inset
 *   tile (its logo, its name, one line), then a line each for what it
 *   will be, the line for the field being edited lit in the accent's soft
 *   step with an edge (the same look as the pool preview's current row),
 *   and a foot that says what comes next.
 * - A value not chosen yet shows the one it will take, in a quieter ink
 *   (`pending`), never a blank box.
 * - It takes the values the form holds; it never keeps a copy of them.
 *
 * The accent is used only for the lit line (selection) and the preview
 * itself is never a control: it reads as a list for screen readers.
 */
import type { JSX, ReactNode } from "react";
import type { ControlIcon } from "./controls";
import { IconChevronRight } from "./icons-controls";

/** The result's own line: its logo (a `ToolLogo` at 40, or a tile), its
 * name and one line under it. */
export interface PreviewHero {
  logo?: ReactNode;
  /** A quiet line over the title (AJ-E3619: a notification's "AI
   * Juggler · now"). */
  eyebrow?: ReactNode;
  title: ReactNode;
  sub?: ReactNode;
  /** Not named yet: the name it will take, in a quieter ink. */
  pending?: boolean;
  /** Its words wrap instead of ending in "…" (a notification's title). */
  wrap?: boolean;
}

export function FlowPreview({
  label = "Preview",
  hero,
  next,
  children,
  testId = "flow-preview-card",
}: {
  /** The preview's name, shown in capitals and read as its region's name
   * ("Preview", "Looks like this"). */
  label?: string;
  hero?: PreviewHero;
  /** What comes after the primary ("Next: sign in now, or later from
   * Accounts"), in the foot. */
  next?: ReactNode;
  /** `PreviewLine`s. */
  children?: ReactNode;
  testId?: string;
}): JSX.Element {
  return (
    <aside aria-label={label} className="flex min-h-0 flex-col overflow-hidden rounded-card bg-surface shadow-card inset-ring-1 inset-ring-hairline/75" data-kit="preview" data-testid={testId}>
      <p aria-hidden="true" className="section-label px-4 pb-2.5 pt-3.5">
        {label}
      </p>
      {hero && (
        <div className={"mx-3 flex min-w-0 gap-3 rounded-[10px] bg-surface-2 px-3.5 py-3 last:mb-3 " + (hero.wrap ? "items-start" : "items-center")} data-testid={`${testId}-hero`}>
          {hero.logo && <span className="flex shrink-0">{hero.logo}</span>}
          <span className="flex min-w-0 flex-1 flex-col gap-0.5">
            {hero.eyebrow && <span className="flex min-w-0 items-center gap-2 text-label text-muted">{hero.eyebrow}</span>}
            <span className={(hero.wrap ? "" : "truncate ") + "type-section " + (hero.pending ? "text-ink-2" : "")}>{hero.title}</span>
            {hero.sub && <span className={(hero.wrap ? "" : "truncate ") + "text-meta text-ink-2"}>{hero.sub}</span>}
          </span>
        </div>
      )}
      {children && <ul className="flex flex-col gap-0.5 px-2 pb-2.5 pt-2.5">{children}</ul>}
      {next && (
        <p className="flex items-center gap-2 border-t border-divider px-4 pb-3.5 pt-2.5 text-label text-faint" data-testid={`${testId}-next`}>
          <IconChevronRight aria-hidden="true" width={14} height={14} className="shrink-0" />
          <span className="min-w-0">{next}</span>
        </p>
      )}
    </aside>
  );
}

/** One line of the preview: its icon and what it will be. `on` lights
 * the line for the field being edited; `pending`, a value not chosen
 * yet, reads quieter. */
export function PreviewLine({ icon: Glyph, on = false, pending = false, children, testId }: { icon: ControlIcon; on?: boolean; pending?: boolean; children: ReactNode; testId?: string }): JSX.Element {
  return (
    <li
      className={"flex items-start gap-2.5 rounded-lg px-2.5 py-[7px] text-meta " + (on ? "bg-accent-soft shadow-[inset_3px_0_0_var(--color-accent)]" : "")}
      aria-current={on ? "true" : undefined}
      data-current={on || undefined}
      data-testid={testId}
    >
      <Glyph aria-hidden="true" width={16} height={16} className={"mt-px shrink-0 " + (on ? "text-accent-hi" : "text-faint")} />
      <span className={"min-w-0 " + (pending ? "text-ink-2" : "text-ink")}>{children}</span>
    </li>
  );
}

/** The preview folded (under 960 px, `FlowLayout`'s `summary`): the
 * result's logo and name, then its lines in one muted run. */
export function FlowPreviewStrip({ hero, summary, testId = "flow-preview-strip" }: { hero: PreviewHero; summary?: ReactNode; testId?: string }): JSX.Element {
  return (
    <div className="flex min-w-0 items-center gap-3 rounded-xl bg-surface px-3.5 py-2.5 inset-ring-1 inset-ring-hairline/75" data-kit="preview-strip" data-testid={testId}>
      {hero.logo && <span className="flex shrink-0">{hero.logo}</span>}
      <span className="min-w-0 flex-1 truncate text-meta text-ink-2">
        <span className={"font-semibold " + (hero.pending ? "text-ink-2" : "text-ink")}>{hero.title}</span>
        {summary && <> · {summary}</>}
      </span>
    </div>
  );
}
