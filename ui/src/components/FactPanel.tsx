/**
 * 0.5.0 (D-142, DESIGN-SYSTEM §8, PAT-SER-5): the summary panel, what a
 * choice does, said as a few fact rows on a tinted panel: each an icon, a
 * quiet label and the value, the loudest words in the row (COL-3). The
 * switch's Move, Copy, wizard and done screens say their facts with it.
 *
 * AJ-E3618 (D-126): promoted from `switch/` to the shared kit, the one
 * "What happens" panel for every making screen, with `CarryList` beside
 * it: what a copy takes and what it never takes, as two short lists
 * (Add a fresh app's "Copied · Never copied", the d126 kit mock).
 */
import type { JSX, ReactNode, SVGProps } from "react";
import { IconCheck, IconClose } from "./icons-controls";

type Icon = (props: SVGProps<SVGSVGElement>) => JSX.Element;

/** The panel: DESIGN-SYSTEM §8's summary panel, the inset tone
 * (`surface-2`) with no ring and no rules, the rows apart by space
 * (AJ-E3614, D-117: the accent isn't a fact's colour). A neutral tag in a
 * value (its fill the same inset tone) steps up to `surface-3` so it
 * still reads as a tag on the panel. */
export function FactPanel({ children, testId, label }: { children: ReactNode; testId?: string; label?: string }): JSX.Element {
  return (
    <dl aria-label={label} className="flex min-w-0 flex-col rounded-card bg-surface-2 px-4 py-1.5 [&_dd_.bg-surface-2]:bg-surface-3" data-kit="summary" data-testid={testId}>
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

/** One side of a `CarryList`: its label ("Copied") and its items. */
export interface CarrySide {
  label: string;
  items: readonly string[];
}

/**
 * What a copy takes and what it never takes, side by side: two short
 * lists under quiet capitals, a ✓ before each item taken and a ✕ before
 * each one left (the marks differ in shape, never in colour alone). Not
 * drawn when both are empty; a side with no items is left out. It sits
 * inside the row or card that offers the copy, so it has no panel of its
 * own (put it in a `FactPanel`'s value, or under a `CheckRow`).
 */
export function CarryList({ yes, no, label, testId }: { yes: CarrySide; no?: CarrySide; label?: string; testId?: string }): JSX.Element | null {
  const sides = [
    { side: yes, taken: true },
    ...(no ? [{ side: no, taken: false }] : []),
  ].filter(({ side }) => side.items.length > 0);
  if (sides.length === 0) return null;
  return (
    <fieldset aria-label={label} className="m-0 flex min-w-0 flex-wrap gap-x-10 gap-y-3 border-0 p-0" data-kit="carry" data-testid={testId}>
      {sides.map(({ side, taken }) => {
        const Mark = taken ? IconCheck : IconClose;
        return (
          <div key={side.label} className="flex min-w-0 flex-col gap-1.5" data-carry={taken ? "yes" : "no"}>
            <p className="section-label">{side.label}</p>
            <ul aria-label={side.label} className="flex flex-col gap-1">
              {side.items.map((item) => (
                <li key={item} className={"flex items-center gap-2 text-meta " + (taken ? "text-ink" : "text-ink-2")}>
                  <Mark aria-hidden="true" width={14} height={14} strokeWidth={taken ? 2.4 : 2} className={"shrink-0 " + (taken ? "text-accent-hi" : "text-muted")} />
                  {item}
                </li>
              ))}
            </ul>
          </div>
        );
      })}
    </fieldset>
  );
}
