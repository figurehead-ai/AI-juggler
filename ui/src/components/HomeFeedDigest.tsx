/**
 * AJ-E3712 (D-132, ADR-0036 §1.3–§1.4) — the agent digest in Home's feed:
 * a few short lines saying what each agent is on and what is notable,
 * needs and failures first, every changed agent accounted for.
 *
 *   [◎]  AI Juggler · Digest                                 10:45 AM
 *        5 agents
 *        [▣] web · failed: “The build failed: missing module auth.”
 *        [▣] api · asks you: “Should I bump the major version?”
 *        [▣] docs · finished · tests passed (52)
 *        and 2 more agents · 3 quiet
 *
 * D-157: a line the model wrote (where an engine runs the digest job) has
 * "This is wrong" and its Undo beside it; under the lines, once, the model
 * that wrote them as plain information ("✦ Apple's on-device model";
 * D-172: no AI label, no "Summary by").
 *
 * Calm (D-126): normal ink, no amber or red, even for a need (its loud
 * copy is the pinned zone's, D-117). Each name opens its session. The
 * words are `feed-words.ts`'s; the rollup's facts are the backend's.
 *
 * 0.5.2 G21 (the RW1 walk): a session the app holds is named as the rail
 * names it and said in its state now (`live`), never by its folder with a
 * counter ("web (1)") or the state it had when the digest was made ("web
 * (2) · working" for one that had finished); the digest's own words are
 * the fallback for one the rail no longer lists.
 */
import { useState, type JSX } from "react";
import { CliAppMark } from "./PlaceMarks";
import { REVIEW } from "../lib/review-words";
import { digestLineWrong } from "../lib/ipc/digest-line";
import { IconJuggler } from "./icons";
import { POST } from "./HomeFeedParts";
import { ModelName } from "./FeedSummary";
import { digestHeader, digestLineWords, digestMoreWords, exactWhen } from "../lib/feed-words";

/** AJ-E3713 R4: the digest's header as its story's first line. */
function digestStory(digest: DigestInfo): string {
  const count = digest.lines.length;
  return count === 0 ? "Nothing changed in your sessions." : `${digestHeader(digest)} changed:`;
}
import { tellApart } from "../lib/session-titles";
import type { FeedItemInfo } from "../lib/ipc/feed";
import type { DigestInfo } from "../types/generated/DigestInfo";
import type { DigestLineInfo } from "../types/generated/DigestLineInfo";

function Mark({ line }: { line: DigestLineInfo }): JSX.Element {
  const { provider, folder, folder_label } = line.author;
  if (provider && folder) {
    return <span className="app-tone inline-flex shrink-0"><CliAppMark tool={provider} folderId={folder} folder={folder_label ?? ""} size={14} ring="var(--color-canvas)" /></span>;
  }
  return <span aria-hidden="true" className="size-3.5 shrink-0 rounded-full bg-surface-3" />;
}

/** A session as the rail says it now: its name and its state's words. */
export interface LiveSession {
  name: string;
  state: string;
}

const LINK = "rounded text-label text-muted outline-none hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60";

/** D-157: a line the model wrote (the map step's pick), tagged AI, with
 * "This is wrong" and its Undo, kept on this Mac only. */
function Picked({ digest, line }: { digest: string; line: DigestLineInfo & { picked: string } }): JSX.Element {
  const [wrong, setWrong] = useState(false);
  const mark = (on: boolean) => {
    setWrong(on);
    void digestLineWrong(digest, line.session_id, line.picked, on);
  };
  return (
    <span data-testid="digest-line-ai">
      <span className="text-muted"> · </span>
      <span className="text-muted">{line.picked}</span>{" "}
      {wrong ? (
        <output data-testid="digest-line-wrong-kept" className="text-label text-faint">
          {REVIEW.wrongKept}{" "}
          <button type="button" onClick={() => mark(false)} className={LINK}>{REVIEW.undo}</button>
        </output>
      ) : (
        <button type="button" onClick={() => mark(true)} className={LINK} data-testid="digest-line-wrong">
          {REVIEW.wrong}
        </button>
      )}
    </span>
  );
}

function Line({ digest, line, name, now, onOpen }: { digest: string; line: DigestLineInfo; name: string; now: LiveSession | null; onOpen: (sessionId: string) => void }): JSX.Element {
  const words = digestLineWords(line);
  if (now) words.state = ` · ${now.state.charAt(0).toLowerCase()}${now.state.slice(1)}`;
  return (
    <li className="flex min-w-0 items-baseline gap-2 text-meta text-ink-2" data-testid="digest-line" data-level={line.level}>
      <Mark line={line} />
      <span className="min-w-0">
        <button type="button" onClick={() => onOpen(line.session_id)} className="rounded font-semibold text-ink outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60">{name}</button>
        <span>{words.state}</span>
        {words.said && <span>{words.said}</span>}
        {words.facts && <span className="text-muted">{words.facts}</span>}
        {line.picked ? <Picked digest={digest} line={{ ...line, picked: line.picked }} /> : words.last && <span className="text-muted">{words.last}</span>}
      </span>
    </li>
  );
}

/** The digest's body: its header, its first lines, the rest folded. */
export function HomeFeedDigest({ item, digest, when, pos, rowKey, onOpen, live = () => null }: { item: FeedItemInfo; digest: DigestInfo; when: string; pos?: number; /** J20: its row's key in the feed's window. */ rowKey?: string; onOpen: (sessionId: string) => void; /** The rail's name and state now of a session it holds. */ live?: (sessionId: string) => LiveSession | null }): JSX.Element {
  const [all, setAll] = useState(false);
  const shown = all ? digest.lines : digest.lines.slice(0, digest.shown);
  const more = digestMoreWords(all ? 0 : digest.lines.length - digest.shown, digest.quiet);
  const id = `feed-${item.id.replace(/[^a-zA-Z0-9_-]/g, "_")}`;
  const now = new Map(digest.lines.map((line) => [line, live(line.session_id)] as const));
  // AJ-E1548 #20: twins the rail doesn't name told apart as everywhere
  // else ("api (1)", "api (2)"); the rail's own names are its own.
  const names = tellApart(digest.lines.filter((line) => !now.get(line)), (line) => line.name, (line) => [line.at_ms, line.session_id]);
  return (
    <article
      data-row-key={rowKey}
      aria-labelledby={`${id}-who ${id}-what`}
      aria-describedby={`${id}-lines`}
      aria-posinset={pos}
      aria-setsize={pos === undefined ? undefined : -1}
      tabIndex={-1}
      data-feed-item
      data-home-item
      data-testid="feed-digest"
      data-kind={item.kind}
      data-feed-ids={item.id}
      className={POST + " pb-3"}
    >
      {/* AJ-E3713: AI Juggler's own post, its mark on its tile. */}
      <span aria-hidden="true" className="flex size-10 shrink-0 items-center justify-center rounded-[11px] bg-surface-3"><IconJuggler width={26} height={26} /></span>
      <div className="flex min-w-0 flex-col gap-0.5">
        {/* 0.5.5 (D-169): the head as every post's, its time faint. */}
        <p className="flex min-w-0 items-baseline gap-1.5 text-body text-muted">
          <span id={`${id}-who`} className="truncate"><b className="font-semibold text-ink">AI Juggler</b> · Digest</span>
          <time className="shrink-0 text-faint" dateTime={new Date(item.at_ms).toISOString()} title={exactWhen(item.at_ms)} aria-label={exactWhen(item.at_ms)}>· {when}</time>
        </p>
        <p id={`${id}-what`} className="mt-[3px] text-body leading-normal text-ink" data-testid="digest-header">{digestStory(digest)}</p>
        <ul id={`${id}-lines`} className="mt-1 flex flex-col gap-1" data-testid="digest-lines">
          {shown.map((line) => <Line key={line.session_id} digest={item.id} line={line} name={now.get(line)?.name ?? names.get(line) ?? line.name} now={now.get(line) ?? null} onOpen={onOpen} />)}
        </ul>
        {/* D-157: the model that picked the lines, said once, never a Beta chip; D-172: as plain information. */}
        {digest.model && shown.some((line) => line.picked) && (
          <p className="text-label text-faint">
            <ModelName model={digest.model} testId="digest-ai-by" />
          </p>
        )}
        {more && (
          digest.lines.length > digest.shown && !all ? (
            <button type="button" aria-expanded={false} onClick={() => setAll(true)} className="self-start rounded text-label text-ink-2 outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="digest-more">{more}</button>
          ) : (
            <p className="text-label text-muted" data-testid="digest-quiet">{more}</p>
          )
        )}
      </div>
    </article>
  );
}
