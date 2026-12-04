/**
 * AJ-E3831 (D-154) — a finished turn's AI summary on its feed post: what
 * the turn came to against what was asked, in one line, like someone
 * watching the agent and telling you. On by default wherever an engine
 * runs it (D-157); switched off ("AI summaries in the feed" in Settings ›
 * AI › Models), nothing here shows or runs.
 *
 *   Partly done: added the priority option · open: calendar sync
 *                                Show its words · This is wrong
 *
 * D-172: no AI label and no "Summary by", and nothing about the model on
 * the card's face (the eye check, 2026-12-04: "✧ <model>" under every
 * line was the AI label again under another name). The model is plain
 * information shown with Show its words, as Bot's answers keep theirs in
 * their opened status line: on the summary's own row, above the agent's
 * words (J35), never under the quote.
 *
 * The agent's own words are one tap away ("Show its words"), and stand in
 * the line's place when every draft was refused. Asked once the post is
 * near the view (a page of posts never runs the model for every turn at
 * once); the post never waits on it.
 */
import { useEffect, useState, type JSX } from "react";
import { isShown, useAiJob } from "../lib/ai-availability";
import { feedLine, feedLineWrong, onFeedLine, type FeedLineInfo } from "../lib/ipc/feed-line";
import type { ReviewAsk } from "../lib/ipc/turn-review";
import { REVIEW } from "../lib/review-words";
import { onceByTurn } from "../lib/turn-asks";
import { useNear } from "./TurnReview";
import { ClampedQuote } from "./ClampedQuote";

/** AJ-E805 R3: a turn's summary, asked once (an answer saying why there
 * is none yet is asked again). */
const lineOnce = onceByTurn(feedLine, (got) => got.state === "shown" || got.state === "plain");

const LINK = "rounded text-label text-muted outline-none hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60";

/** The agent's words, quoted under their label. */
function Words({ text, label }: { text: string; label: string }): JSX.Element {
  return (
    <figure className="m-0" data-testid="feed-summary-words">
      <figcaption className="text-label text-faint">{label}</figcaption>
      {/* AJ-E3708 R2: two lines, Show more in place. */}
      <div className="mt-1 text-meta">
        <ClampedQuote text={text} who={label} />
      </div>
    </figure>
  );
}

/** `inline`: the post shows the line in its lead's place (AJ-E3705 Part
 * B); here only who wrote it and the links. */
function Line({ info, inline = false }: { info: FeedLineInfo; inline?: boolean }): JSX.Element {
  const [words, setWords] = useState(false);
  const [wrong, setWrong] = useState(false);
  const mark = (on: boolean) => {
    setWrong(on);
    void feedLineWrong(info.turn, info.line ?? "", on);
  };
  return (
    <div className="mb-2 flex flex-col gap-1.5" data-testid="feed-summary">
      {!inline && (
        <p className="flex items-baseline gap-2 text-body text-ink">
          <span data-testid="feed-summary-line">{info.line}</span>
        </p>
      )}
      <div className="flex flex-wrap items-center gap-x-2.5 gap-y-1 text-label text-faint">
        {/* D-157: on by default, never a Beta chip. D-172: the model is
            named only once Show its words is open, as plain information on
            the summary's own row, so it reads as the line's (J35: under the
            quote it read as if the model wrote the agent's words). */}
        <span className="min-w-0 flex-1">
          {words && info.model && <span data-testid="feed-summary-model">{REVIEW.model(info.model)}</span>}
        </span>
        {info.excerpt && (
          <button type="button" aria-expanded={words} onClick={() => setWords((was) => !was)} className={LINK} data-testid="feed-summary-words-toggle">
            {words ? REVIEW.hideWords : REVIEW.showWords}
          </button>
        )}
        {wrong ? (
          <output data-testid="feed-summary-wrong-kept">
            {REVIEW.wrongKept}{" "}
            <button type="button" onClick={() => mark(false)} className={LINK}>{REVIEW.undo}</button>
          </output>
        ) : (
          <button type="button" onClick={() => mark(true)} className={LINK} data-testid="feed-summary-wrong">
            {REVIEW.wrong}
          </button>
        )}
      </div>
      {words && info.excerpt && <Words text={info.excerpt} label={REVIEW.summaryWords} />}
    </div>
  );
}

/** The summary of the post's turn, while its job runs. `onLine` (AJ-E3705
 * Part B): the post puts the line in its lead's place, told it here. */
export function FeedSummary({ ask, onLine }: { ask: ReviewAsk; onLine?: (line: string | null) => void }): JSX.Element | null {
  const ready = isShown(useAiJob("feed"));
  const [ref, near] = useNear();
  const [info, setInfo] = useState<FeedLineInfo | null>(null);
  const key = `${ask.session_id ?? ""}|${ask.conversation_id ?? ""}|${ask.until_ms ?? ""}`;
  useEffect(() => {
    let live = ready && near;
    if (live) {
      setInfo(null);
      // AJ-E805 R3: once per turn, however often the post is drawn again.
      lineOnce(ask).then(
        (got) => live && setInfo(got),
        () => live && setInfo(null),
      );
    }
    return () => {
      live = false;
    };
    // `key` stands for `ask`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ready, near, key]);
  // Written after the wait: the line when it lands; asked again after
  // the window was hidden meanwhile (the backend kept it, or still writes).
  const turn = info?.state === "waiting" ? info.turn : null;
  useEffect(() => {
    if (turn === null) return undefined;
    let live = true;
    const stop = onFeedLine((got) => {
      if (got === null) {
        lineOnce(ask).then((again) => live && setInfo(again), () => undefined);
      } else if (got.turn === turn) {
        setInfo(got);
      }
    });
    return () => {
      live = false;
      stop();
    };
    // `turn` stands for the answer being waited on; `ask` is its post's.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [turn]);
  const line = ready && info?.state === "shown" ? info.line : null;
  useEffect(() => {
    onLine?.(line);
  }, [onLine, line]);
  if (!ready) return null;
  if (info?.state === "shown" && info.line) return <Line info={info} inline={onLine !== undefined} />;
  // A refused draft, or the line still being written: the agent's own
  // words in the line's place.
  if ((info?.state === "plain" || info?.state === "waiting") && info.excerpt) {
    return (
      <div className="mb-2" data-testid="feed-summary-plain">
        <Words text={info.excerpt} label={REVIEW.lastReply} />
      </div>
    );
  }
  return <span ref={ref} aria-hidden="true" className="block h-0" data-testid="feed-summary-probe" />;
}
