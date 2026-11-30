/**
 * 0.5.0 (D-142, DESIGN-SYSTEM §8, PAT-SER-5): the switch's summary panel,
 * what a choice does, said as a few fact rows on a tinted panel: each an
 * icon, a quiet label and the value, the loudest words in the row (COL-3).
 * The Move, Copy, wizard and done screens all say their facts with it.
 */
import type { JSX, ReactNode, SVGProps } from "react";

type Icon = (props: SVGProps<SVGSVGElement>) => JSX.Element;

/** The panel: DESIGN-SYSTEM §8's summary panel, the inset tone
 * (`surface-2`) with no ring and no rules, the rows apart by space
 * (AJ-E3614, D-117: the accent isn't a fact's colour). A neutral tag in a
 * value (its fill the same inset tone) steps up to `surface-3` so it
 * still reads as a tag on the panel. */
export function FactPanel({ children, testId, label }: { children: ReactNode; testId?: string; label?: string }): JSX.Element {
  return (
    <dl aria-label={label} className="flex min-w-0 flex-col rounded-card bg-surface-2 px-4 py-1.5 [&_dd_.bg-surface-2]:bg-surface-3" data-testid={testId}>
      {children}
    </dl>
  );
}

/** One fact: icon, label, value. `tone` colours the icon only (the words
 * say it): `done` for what went as planned, `warn` for what needs a look;
 * a plain fact's icon is muted. */
export function Fact({ icon: Glyph, label, children, testId, tone = "plain" }: { icon: Icon; label: string; children: ReactNode; testId?: string; tone?: "plain" | "done" | "warn" }): JSX.Element {
  const ink = tone === "done" ? "text-success" : tone === "warn" ? "text-warning" : "text-muted";
  return (
    <div className="grid grid-cols-[16px_6.5rem_minmax(0,1fr)] items-start gap-x-3 py-2" data-testid={testId}>
      <Glyph aria-hidden="true" width={16} height={16} className={`mt-0.5 ${ink}`} />
      <dt className="text-meta text-muted">{label}</dt>
      <dd className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1 text-body text-ink">{children}</dd>
    </div>
  );
}
