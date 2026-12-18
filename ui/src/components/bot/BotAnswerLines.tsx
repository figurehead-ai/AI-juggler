/**
 * 0.5.11 (the maintainer: "How often do you create bot reports?" came
 * back as one unreadable paragraph): an answer's sentences, laid out to
 * be read. The first answers the question and stands alone; when two or
 * more sentences follow, they are a short list under it. One or two
 * sentences stay one paragraph. The places they name are links
 * (AJ-E3872 R4, `BotPlaceText`).
 *
 * The layout comes from the answer's own sentences, never from markup
 * in them: Bot's words are checked as plain words (no markdown marks),
 * so nothing here parses or injects HTML.
 */
import type { JSX } from "react";
import { BotPlaceText } from "./BotPlaceText";

/** How many sentences an answer needs before the ones after its first
 * are listed. */
const LISTED_FROM = 3;

/** A general answer's sentences: one per line, as the backend joins them
 * (a stored answer from before 0.5.11 is one line). */
export function answerLines(text: string): string[] {
  return text
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line.length > 0);
}

export function BotAnswerLines({ parts, className }: { parts: string[]; className: string }): JSX.Element {
  // The whole answer: a place named in one sentence links in another.
  const whole = parts.join(" ");
  if (parts.length < LISTED_FROM) {
    return (
      <p className={className}>
        {parts.map((part, i) => (
          <span key={i}>
            {i > 0 ? " " : ""}
            <BotPlaceText text={part} whole={whole} />
          </span>
        ))}
      </p>
    );
  }
  const [lead, ...rest] = parts;
  return (
    <div className="flex flex-col gap-1.5" data-testid="bot-answer-lines">
      <p className={className} data-testid="bot-answer-lead">
        <BotPlaceText text={lead ?? ""} whole={whole} />
      </p>
      <ul className={`${className} list-disc space-y-1 pl-5 marker:text-muted`} data-testid="bot-answer-points">
        {rest.map((part, i) => (
          <li key={i}>
            <BotPlaceText text={part} whole={whole} />
          </li>
        ))}
      </ul>
    </div>
  );
}
