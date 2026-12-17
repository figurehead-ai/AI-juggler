/**
 * ADR-0042 §10.1 (D-169) — a Bot report in Home's feed, in the X-style
 * post shape and J23's three rows (the mock: `AIJuggler-design-refs/
 * feed-x-reports-055/2-bot-report`):
 *
 * 1. **The report**: the needs lines in code's words ("web asks you"),
 *    then Bot's checked sentences, each record cited by a numbered link
 *    that opens it. A briefing (0.5.9, docs/design/bot-briefings.md §2)
 *    says its window ("From 3 PM to 8 PM today"), then one group a
 *    project in code's rank: its heading opening the project (or the
 *    App, "Codex, no project"), code's verdict, a measured figure only
 *    when one was measured, its sentences and its needs lines; code's
 *    rest line last ("3 other projects were quiet."). A report kept
 *    before groups shows as it always did.
 * 2. **One status line** ("✓ checked · 6 records · your report time";
 *    D-172: no AI label, a Bot's words are AI's), a button with
 *    `aria-expanded`; open, it holds the model as plain information,
 *    Checked against N records with the records, and This is wrong per
 *    sentence.
 * 3. **The reactions**: Useful, Not useful, Less like this, Pin.
 *
 * A report that couldn't be checked is never shown: its gap line stands
 * in its place, code's words, no AI label ("No report for 1:00 PM · what
 * happened is under All"). Calm (D-126): normal ink; a need is said in
 * normal ink with its link (its loud copy is the pinned zone's, D-117).
 */
import { useEffect, useId, useRef, useState, type JSX } from "react";
import { IconBot, IconCheckCircle, IconMessage, IconSparkle } from "./bot/bot-icons";
import { FoldChevron } from "./controls/FoldChevron";
import { POST } from "./HomeFeedParts";
import { exactWhen } from "../lib/feed-words";
import { lean } from "../lib/feed-leans";
import { REPORT, clockWords, needWords, noteWords, progressWords, reportTitle, verdictWords, whyNow, windowWords } from "../lib/report-words";
import { reportPin, reportReact, reportSeen, reportWrong, reportsOpened } from "../lib/ipc/reports";
import type { FeedItemInfo } from "../lib/ipc/feed";
import type { BotReportInfo } from "../types/generated/BotReportInfo";
import type { NeedLine } from "../types/generated/NeedLine";
import type { ReportCite } from "../types/generated/ReportCite";
import type { ReportGroupInfo } from "../types/generated/ReportGroupInfo";
import type { ReportSentence } from "../types/generated/ReportSentence";

const LINK = "rounded text-accent outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60";
/** A group's heading: its title in the heading's ink, a link by its
 * underline on hover (the mock's bold project lead). */
const HEAD_LINK = "rounded font-semibold text-ink outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60";
const CHIP = "mx-0.5 inline-flex h-[18px] min-w-[18px] items-center justify-center rounded bg-surface-2 px-1 align-[1px] text-[11px] text-ink-2 outline-none hover:bg-surface-3 focus-visible:ring-1 focus-visible:ring-accent/60";
const ACTION = "inline-flex h-8 items-center gap-1.5 rounded-lg px-2.5 text-meta text-ink-2 outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60";
const ACTION_ON = "inline-flex h-8 items-center gap-1.5 rounded-lg bg-surface-2 px-2.5 text-meta font-medium text-ink outline-none hover:bg-surface-3 focus-visible:ring-2 focus-visible:ring-accent/60";

/** How long a report is on screen before it counts as seen (§7.1). */
const SEEN_MS = 2_000;

/** Tells the backend once that the report was on screen 2 s or more. */
function useSeen(id: string): React.RefObject<HTMLElement | null> {
  const ref = useRef<HTMLElement | null>(null);
  useEffect(() => {
    const node = ref.current;
    if (!node || typeof IntersectionObserver === "undefined") return undefined;
    let timer: number | null = null;
    let told = false;
    const seen = new IntersectionObserver((entries) => {
      const visible = entries.some((entry) => entry.isIntersecting);
      if (visible && !told && timer === null) {
        timer = window.setTimeout(() => {
          told = true;
          void reportSeen(id);
        }, SEEN_MS);
      } else if (!visible && timer !== null) {
        window.clearTimeout(timer);
        timer = null;
      }
    });
    seen.observe(node);
    return () => {
      seen.disconnect();
      if (timer !== null) window.clearTimeout(timer);
    };
  }, [id]);
  return ref;
}

type Open = (cite: Pick<ReportCite, "kind" | "id" | "account_key">) => void;

/** A needs line: code's words, the session's name its link, the agent's
 * own question quoted as theirs. Under a decision line that cites this
 * session (`told`), the line above is the telling: the row is its link,
 * the name and its question, never its state again (NA1, 10:51: "is
 * waiting on your answer." then "… asks you"). */
function NeedRow({ line, onOpen, told = false }: { line: NeedLine; onOpen: Open; told?: boolean }): JSX.Element {
  return (
    <p data-testid="report-need" data-told={told ? "above" : undefined}>
      <button type="button" className={LINK} onClick={() => onOpen({ kind: "session", id: line.session_id })}>{line.name}</button>
      {!told && <> {needWords(line)}</>}
      {line.why && <span className="text-muted">: “{line.why}”</span>}
    </p>
  );
}

/** The sessions a group's sentences cite, by the cite's own id (never by
 * matching words). */
function citedSessions(group: ReportGroupInfo, report: BotReportInfo): Set<string> {
  return new Set(
    group.sentences
      .flatMap((n) => report.sentences[n]?.cites ?? [])
      .map((at) => report.cites[at])
      .filter((cite): cite is ReportCite => cite?.kind === "session")
      .map((cite) => cite.id),
  );
}

/** One of Bot's checked sentences, each record it cites a numbered link. */
function SentenceRow({ sentence, cites, onOpen }: { sentence: ReportSentence; cites: readonly ReportCite[]; onOpen: Open }): JSX.Element {
  return (
    <p data-testid="report-sentence">
      {sentence.text}
      {sentence.cites.map((at) => {
        const cite = cites[at];
        return cite ? (
          <button key={at} type="button" className={CHIP} aria-label={REPORT.cite(at + 1, cite.name)} onClick={() => onOpen(cite)}>{at + 1}</button>
        ) : null;
      })}
    </p>
  );
}

/** A briefing's group (§2): its heading (a link to the project or App
 * when the record knew it), code's verdict, its measured figure, then
 * its sentences and its needs lines. */
function GroupRows({ group, report, onOpen }: { group: ReportGroupInfo; report: BotReportInfo; onOpen: Open }): JSX.Element {
  const target = group.id && (group.kind === "project" || group.kind === "app") ? { kind: group.kind, id: group.id } : null;
  const told = citedSessions(group, report);
  return (
    <div className="flex flex-col gap-1" data-testid="report-group" data-verdict={group.verdict}>
      <p className="flex flex-wrap items-baseline gap-x-1.5" data-testid="report-group-head">
        {target ? (
          <button type="button" className={HEAD_LINK} onClick={() => onOpen(target)}>{group.title}</button>
        ) : (
          <b className="font-semibold text-ink">{group.title}</b>
        )}
        <span className="text-ink-2" data-testid="report-verdict"><span aria-hidden="true">· </span>{verdictWords(group.verdict)}</span>
        {group.progress && <span className="text-muted tabular-nums" data-testid="report-progress"><span aria-hidden="true">· </span>{progressWords(group.progress)}</span>}
      </p>
      {group.sentences.map((n) => {
        const sentence = report.sentences[n];
        return sentence ? <SentenceRow key={n} sentence={sentence} cites={report.cites} onOpen={onOpen} /> : null;
      })}
      {group.needs.map((line) => <NeedRow key={`${line.key}:${line.session_id}`} line={line} onOpen={onOpen} told={told.has(line.session_id)} />)}
    </div>
  );
}

/** Row 1 of a briefing: its window, its groups in code's rank, anything
 * no group holds, the still-working line and code's rest line last. */
function Briefing({ groups, report, now, onOpen }: { groups: readonly ReportGroupInfo[]; report: BotReportInfo; now: number; onOpen: Open }): JSX.Element {
  const grouped = new Set(groups.flatMap((group) => group.sentences));
  const needKey = (line: NeedLine) => `${line.key}:${line.session_id}`;
  const groupedNeeds = new Set(groups.flatMap((group) => group.needs.map(needKey)));
  const needs = report.needs.filter((line) => line.key !== "working" && !groupedNeeds.has(needKey(line)));
  const working = report.needs.find((line) => line.key === "working");
  return (
    <>
      <p className="text-ink-2" data-testid="report-window">{windowWords(report, now)}:</p>
      {needs.map((line) => <NeedRow key={needKey(line)} line={line} onOpen={onOpen} />)}
      <div className="flex flex-col gap-2.5">
        {groups.map((group, g) => <GroupRows key={`${group.kind}:${group.id ?? group.title}:${g}`} group={group} report={report} onOpen={onOpen} />)}
      </div>
      {report.sentences.map((sentence, n) => (grouped.has(n) ? null : <SentenceRow key={n} sentence={sentence} cites={report.cites} onOpen={onOpen} />))}
      {working && <p className="text-muted" data-testid="report-working">{REPORT.stillWorking(working.count ?? 0, working.notes_next)}</p>}
      {report.rest && <p className="text-muted" data-testid="report-rest">{report.rest}</p>}
    </>
  );
}

/** The gap line: code's words, a fact, no AI label (§5.3). */
function GapLine({ item, report, onAll, rowKey }: { item: FeedItemInfo; report: BotReportInfo; onAll: () => void; rowKey?: string }): JSX.Element {
  return (
    <p data-row-key={rowKey} data-feed-item data-testid="feed-report-gap" data-feed-ids={item.id} className="px-4 py-3 text-label text-muted">
      {REPORT.gap(report.window_end_ms)} ·{" "}
      <button type="button" onClick={onAll} className={LINK}>
        {REPORT.gapAll}
      </button>
    </p>
  );
}

/** D-196: the progress notes Bot asked for this report, one line each
 * ("Asked shop-api's agent at 7:58 PM"), with the skips worth saying, in
 * "How this report was made". Nothing when none were asked. */
function NotesList({ report }: { report: BotReportInfo }): JSX.Element | null {
  const lines = (report.groups ?? []).flatMap((group) => {
    const notes = group.notes ?? [];
    const several = notes.length > 1;
    return notes.map((note) => {
      const cite = report.cites.find((c) => c.id === note.session_id);
      const name = several && cite ? `${group.title} (${cite.name})` : group.title;
      return { key: `${note.session_id}:${note.outcome}`, words: noteWords(note, name) };
    });
  });
  if (lines.length === 0) return null;
  return (
    <div className="flex flex-col gap-1 px-3 py-2" data-testid="report-notes">
      <p className="flex items-center gap-2"><IconMessage width={14} height={14} />{REPORT.notesLabel}</p>
      <ul className="flex flex-col gap-0.5 pl-6">
        {lines.map((line) => <li key={line.key}>{line.words}</li>)}
      </ul>
    </div>
  );
}

export function HomeFeedReport({ item, report, when, now, pos, rowKey, onOpen, onAll }: {
  item: FeedItemInfo;
  report: BotReportInfo;
  when: string;
  /** The clock a briefing's window is said against ("today"). */
  now?: number;
  pos?: number;
  /** J20: its row's key in the feed's window. */
  rowKey?: string;
  /** Opens a cited record or a need's session. */
  onOpen: (cite: Pick<ReportCite, "kind" | "id" | "account_key">) => void;
  /** The gap line's "under All". */
  onAll: () => void;
}): JSX.Element {
  const ref = useSeen(report.id);
  // A briefing's "today" is said against the clock it was drawn at.
  const [drawn] = useState(() => Date.now());
  if (report.state !== "posted") return <GapLine item={item} report={report} onAll={onAll} rowKey={rowKey} />;
  // ADR-0042 §7.1: a cite opened is observed (and the report is opened).
  const open = (cite: Pick<ReportCite, "kind" | "id" | "account_key">) => {
    void reportsOpened(report.id, cite.kind, cite.id);
    onOpen(cite);
  };
  return <Posted item={item} report={report} when={when} now={now ?? drawn} pos={pos} rowKey={rowKey} onOpen={open} seenRef={ref} />;
}

function Posted({ item, report, when, now, pos, rowKey, onOpen, seenRef }: {
  item: FeedItemInfo;
  report: BotReportInfo;
  when: string;
  now: number;
  pos?: number;
  rowKey?: string;
  onOpen: (cite: Pick<ReportCite, "kind" | "id" | "account_key">) => void;
  seenRef: React.RefObject<HTMLElement | null>;
}): JSX.Element {
  const id = `feed-${item.id.replace(/[^a-zA-Z0-9_-]/g, "_")}`;
  const panel = useId();
  const [open, setOpen] = useState(false);
  const [reaction, setReaction] = useState(report.reaction ?? null);
  const [pinned, setPinned] = useState(report.pinned);
  const [less, setLess] = useState(false);
  const [wrong, setWrong] = useState<ReadonlySet<number>>(new Set());
  // The still-working rollup is one quiet line after the sentences.
  const needs = report.needs.filter((line) => line.key !== "working");
  const working = report.needs.find((line) => line.key === "working");
  const groups = report.groups && report.groups.length > 0 ? report.groups : null;
  const react = (to: "useful" | "not_useful") => {
    const next = reaction === to ? null : to;
    setReaction(next);
    void reportReact(report.id, next);
  };
  const markWrong = (n: number, text: string) => {
    const said = !wrong.has(n);
    setWrong((was) => {
      const next = new Set(was);
      if (said) next.add(n);
      else next.delete(n);
      return next;
    });
    void reportWrong(report.id, n, text, said);
  };
  return (
    <article
      ref={seenRef}
      data-row-key={rowKey}
      aria-labelledby={`${id}-who ${id}-what`}
      aria-posinset={pos}
      aria-setsize={pos === undefined ? undefined : -1}
      tabIndex={-1}
      data-feed-item
      data-home-item
      data-testid="feed-report"
      data-kind={item.kind}
      data-feed-ids={item.id}
      className={POST + " pb-3"}
    >
      <span aria-hidden="true" className="flex size-10 shrink-0 items-center justify-center rounded-[11px] bg-surface-3 text-ink-2"><IconBot width={22} height={22} /></span>
      <div className="flex min-w-0 flex-col gap-1">
        <p className="flex min-w-0 items-baseline gap-1.5 text-body text-muted">
          <span id={`${id}-who`} className="truncate"><b className="font-semibold text-ink">{REPORT.bot}</b> {reportTitle(report)}</span>
          <time className="shrink-0 text-faint" dateTime={new Date(item.at_ms).toISOString()} title={exactWhen(item.at_ms)} aria-label={exactWhen(item.at_ms)}>· {when}</time>
          {pinned && <span className="shrink-0 text-label text-faint">· {REPORT.pinned}</span>}
        </p>
        {/* Row 1: the needs lines (code's words), then Bot's sentences. */}
        <div id={`${id}-what`} className="flex flex-col gap-1.5 text-body leading-normal text-ink" data-testid="report-words">
          {groups ? (
            <Briefing groups={groups} report={report} now={now} onOpen={onOpen} />
          ) : (
            <>
              {needs.map((line) => <NeedRow key={`${line.key}:${line.session_id}`} line={line} onOpen={onOpen} />)}
              {report.sentences.map((sentence, n) => <SentenceRow key={n} sentence={sentence} cites={report.cites} onOpen={onOpen} />)}
              {working && <p className="text-muted" data-testid="report-working">{REPORT.stillWorking(working.count ?? 0, working.notes_next)}</p>}
            </>
          )}
        </div>
        {/* Row 2: one status line; open, how the report was made. Its words are its name (label in name); what it does is its description (its title: a button's own aria-description isn't supported for its role). */}
        <button type="button" aria-expanded={open} aria-controls={panel} title={REPORT.statusLabel} onClick={() => setOpen((was) => !was)} className="mt-0.5 inline-flex items-center gap-1.5 self-start rounded text-label text-muted outline-none hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="report-status">
          <FoldChevron open={open} />
          <span className="inline-flex items-center gap-1"><IconCheckCircle width={12} height={12} className="text-success" />{REPORT.checked}</span>
          <span aria-hidden="true">·</span>
          <span>{REPORT.records(report.records_checked)}</span>
          <span aria-hidden="true">·</span>
          <span>{whyNow(report)}</span>
        </button>
        {open && (
          <div id={panel} className="flex flex-col divide-y divide-line rounded-xl bg-surface-2 text-label text-ink-2" data-testid="report-made">
            {report.model && <p className="flex items-center gap-2 px-3 py-2" data-testid="report-model"><IconSparkle width={14} height={14} />{report.model}</p>}
            <div className="flex flex-col gap-1 px-3 py-2">
              <p className="flex items-center gap-2"><IconCheckCircle width={14} height={14} />{REPORT.checkedAgainst(report.records_checked)}</p>
              <p className="flex flex-wrap gap-x-3 gap-y-1 pl-6">
                {report.cites.map((cite, at) => (
                  <button key={`${cite.kind}:${cite.id}`} type="button" className="rounded outline-none hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60" onClick={() => onOpen(cite)}>
                    <span className="mr-1 text-faint">{at + 1}</span>{cite.name}
                  </button>
                ))}
              </p>
            </div>
            <NotesList report={report} />
            <p className="flex flex-wrap gap-2 px-3 py-2">
              {report.sentences.map((sentence, n) => (
                <button key={n} type="button" className={wrong.has(n) ? ACTION_ON : ACTION} aria-pressed={wrong.has(n)} onClick={() => markWrong(n, sentence.text)} data-testid="report-wrong">
                  {report.sentences.length > 1 ? `${n + 1} · ` : ""}{wrong.has(n) ? REPORT.wrongSaid : REPORT.wrong}
                </button>
              ))}
            </p>
            <p className="px-3 py-2 text-faint">{clockWords(report.window_start_ms)} – {clockWords(report.window_end_ms)}</p>
          </div>
        )}
        {/* Row 3: the reactions. */}
        <div className="-ml-2.5 flex flex-wrap items-center gap-0.5" data-testid="report-actions">
          <button type="button" aria-pressed={reaction === "useful"} className={reaction === "useful" ? ACTION_ON : ACTION} onClick={() => react("useful")}>{REPORT.useful}</button>
          <button type="button" aria-pressed={reaction === "not_useful"} className={reaction === "not_useful" ? ACTION_ON : ACTION} onClick={() => react("not_useful")}>{REPORT.notUseful}</button>
          <button type="button" aria-pressed={less} className={less ? ACTION_ON : ACTION} onClick={() => { setLess(true); void lean({ lean: "less", group: "report", folder: null, project: null }); }}>{REPORT.less}</button>
          <button type="button" aria-pressed={pinned} className={pinned ? ACTION_ON : ACTION} onClick={() => { setPinned(!pinned); void reportPin(report.id, !pinned); }}>{pinned ? REPORT.pinned : REPORT.pin}</button>
        </div>
      </div>
    </article>
  );
}
