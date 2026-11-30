/**
 * AJ-E3708 R2 — an agent's own words, quoted as the approved story-feed
 * mock draws them (`AIJuggler-design-refs/story-feed`: a hairline on the
 * left, the words in ink-2), two lines, then "Show more" in place.
 *
 *   ┃ “I rewrote the date parser so it reads ISO week dates and kept
 *   ┃  the old formats working. All 92 tests pass.”
 *     Claude’s last reply · Show more
 *
 * One line of the excerpt each (its opening, a caveat, git's line). Show
 * more is a real button (Enter and Space), says what it opens to a screen
 * reader ("Show more of Claude's last reply") and whether it is open; it
 * shows only when the words don't fit, measured on screen.
 */
import { useId, useLayoutEffect, useRef, useState, type JSX, type ReactNode } from "react";
import { QUOTE_LESS, QUOTE_MORE } from "../lib/feed-words";

/** About what two lines hold at the narrowest post: the guess where the
 * page can't be measured. */
const TWO_LINES = 140;

/** The words are longer than two lines, as a guess from the text alone. */
export function looksLong(text: string): boolean {
  return text.split("\n").length > 2 || text.length > TWO_LINES;
}

const LINK = "rounded text-label text-muted outline-none hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60";

/** `who` names the words for a screen reader ("Claude's last reply");
 * `foot` is shown before Show more on the line under the quote. */
export function ClampedQuote({ text, who, foot }: { text: string; who: string; foot?: ReactNode }): JSX.Element {
  const id = useId();
  const ref = useRef<HTMLQuoteElement>(null);
  const [open, setOpen] = useState(false);
  const [long, setLong] = useState(() => looksLong(text));
  useLayoutEffect(() => {
    const quote = ref.current;
    if (!quote || open) return undefined;
    // The page lays it out: measure, and again when its size changes (new
    // words, a narrower post); a test page can't, and keeps the guess.
    const measure = () => {
      if (quote.clientHeight > 0) setLong(quote.scrollHeight > quote.clientHeight + 1);
    };
    measure();
    if (typeof ResizeObserver === "undefined") return undefined;
    const watch = new ResizeObserver(measure);
    watch.observe(quote);
    return () => watch.disconnect();
  }, [open]);
  const more = long || open;
  return (
    <>
      <blockquote
        ref={ref}
        id={id}
        className={`${open ? "" : "line-clamp-2 "}whitespace-pre-line border-l-[3px] border-hairline pl-2.5 text-ink-2`}
        data-testid="quote-words"
      >
        “{text}”
      </blockquote>
      {(foot || more) && (
        <p className="mt-1 flex flex-wrap items-baseline gap-x-2 pl-[13px] text-label text-faint">
          {foot}
          {foot && more && <span aria-hidden="true">·</span>}
          {more && (
            <button
              type="button"
              aria-expanded={open}
              aria-controls={id}
              // The visible words first (WCAG 2.5.3), then what they open.
              aria-label={`${open ? QUOTE_LESS : QUOTE_MORE} of ${who}`}
              onClick={() => setOpen((was) => !was)}
              className={LINK}
              data-testid="quote-more"
            >
              {open ? QUOTE_LESS : QUOTE_MORE}
            </button>
          )}
        </p>
      )}
    </>
  );
}
