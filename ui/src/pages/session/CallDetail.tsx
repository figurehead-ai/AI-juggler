/**
 * AJ-E3401 R1 — a call's detail, one click deeper, as the tools' apps
 * show it: what a command printed (its colours, its head and tail with
 * Show all), what an edit changed (red and green lines), the plan it
 * wrote, what a web call found. A step line says what there is ("Output
 * · 1,204 lines", "Diff +12 −3", "Plan"); opening it asks the backend for
 * the detail by its lines' offsets, redacted (D-14). A step with nothing
 * recorded has no button (D-127).
 */
import { memo, useEffect, useMemo, useState, type JSX } from "react";
import { ansiRuns } from "../../lib/ansi";
import { conversationsCallDetail, type CallDetailInfo, type TurnCallInfo } from "../../lib/ipc/conversations";
import { useFeedRef } from "./feed-ref";
import { Markdown } from "./Markdown";
import { LoadingState } from "../../components/LoadingState";
import { runsByLine, WindowedLines } from "./WindowedLines";
import { TextLines } from "../../components/skeleton";

/** Lines shown at each end of a long output before Show all. */
const OUTPUT_ENDS = 40;
/** Diff lines shown before Show all. */
const DIFF_SHOWN = 400;

/** What a call's detail button says ("Output · 12 lines", "Diff +2 −1"). */
function detailWords(call: TurnCallInfo): string | null {
  const detail = call.detail;
  if (!detail) return null;
  switch (detail.kind) {
    case "diff":
      return detail.added !== null || detail.removed !== null ? `Diff +${detail.added ?? 0} −${detail.removed ?? 0}` : "Diff";
    case "plan":
      return "Plan";
    case "web":
      return "Found";
    default: {
      const lines = detail.lines;
      const exit = detail.exit_code !== null && detail.exit_code !== 0 ? ` · exit ${detail.exit_code}` : "";
      return lines ? `Output · ${lines.toLocaleString()} ${lines === 1 ? "line" : "lines"}${exit}` : `Output${exit}`;
    }
  }
}

/** A step's detail button and, opened, its detail under the line. */
export function StepDetail({ call }: { call: TurnCallInfo }): JSX.Element | null {
  const [open, setOpen] = useState(false);
  const words = detailWords(call);
  const feed = useFeedRef();
  if (!words || !call.call_id || !feed) return null;
  return (
    <>
      <button
        type="button"
        aria-expanded={open}
        onClick={() => setOpen((now) => !now)}
        className="ml-2 inline-flex shrink-0 items-center rounded-md px-1.5 py-px font-sans text-label font-medium text-muted outline-none transition-colors hover:bg-surface-2 hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60"
        data-testid="step-detail-toggle"
        data-kind={call.detail?.kind}
      >
        {words}
      </button>
      {open && <DetailView call={call} />}
    </>
  );
}

/** The detail, read when opened. */
function DetailView({ call }: { call: TurnCallInfo }): JSX.Element {
  const feed = useFeedRef();
  const [answered, setAnswered] = useState<{ round: number; answer: CallDetailInfo } | null>(null);
  const [round, setRound] = useState(0);
  const detail = call.detail!;
  useEffect(() => {
    if (!feed || !call.call_id) return undefined;
    let live = true;
    const asked = round;
    conversationsCallDetail(feed, detail.kind, detail.call_line, detail.result_line, call.call_id).then(
      (answer) => live && setAnswered({ round: asked, answer }),
      () => live && setAnswered({ round: asked, answer: { state: "unreadable", kind: detail.kind, text: "", lines: 0, cut_lines: 0, exit_code: null, redacted: 0 } }),
    );
    return () => {
      live = false;
    };
  }, [feed, call.call_id, detail.kind, detail.call_line, detail.result_line, round]);
  // An answer to an earlier round (before Try again) isn't shown.
  const got = answered?.round === round ? answered.answer : null;
  const box = "mt-1.5 block w-full min-w-0 font-sans";
  if (!got) {
    // Drawn through LoadingState (AJ-E1552): the skeleton only while the
    // detail is read.
    return (
      <LoadingState state="loading" what="this step's detail" skeleton={
          // The step's detail as it lands: a few lines of its output.
          <output className={box + " flex flex-col rounded-lg bg-surface-2 px-3 py-2"} aria-busy="true" data-testid="step-detail" data-state="loading" aria-label="Loading this step's detail">
            <span className="sr-only">Loading this step's detail</span>
            <TextLines lines={3} size="meta" />
          </output>
        } empty={null} onRetry={() => setRound((n) => n + 1)}>
        {null}
      </LoadingState>
    );
  }
  if (got.state !== "shown") {
    const words: Record<string, string> = {
      gone: "It is no longer where it was in its transcript.",
      none: "Nothing of it was recorded.",
      off: "Last messages are off.",
    };
    return (
      <div className={box + " text-label text-muted"} data-testid="step-detail" data-state={got.state} role="note">
        {words[got.state] ?? "Couldn't read it just now."}{" "}
        {got.state === "unreadable" && (
          <button type="button" className="font-medium text-ink underline decoration-hairline underline-offset-2" onClick={() => setRound((n) => n + 1)}>
            Try again
          </button>
        )}
      </div>
    );
  }
  return (
    <div className={box} data-testid="step-detail" data-state="shown" data-kind={got.kind}>
      {got.kind === "diff" ? <DiffView text={got.text} /> : got.kind === "plan" ? <Markdown text={got.text} /> : <OutputBlock text={got.text} sans={got.kind === "web"} />}
      {got.redacted > 0 && <span className="mt-1 block text-label text-muted">{got.redacted === 1 ? "1 key" : `${got.redacted} keys`} taken out</span>}
    </div>
  );
}

/** A command's output: its head and tail, Show all for the rest. */
const OutputBlock = memo(function OutputBlock({ text, sans = false }: { text: string; sans?: boolean }): JSX.Element {
  const [all, setAll] = useState(false);
  const lines = useMemo(() => text.replace(/\n$/, "").split("\n"), [text]);
  const long = lines.length > OUTPUT_ENDS * 2 + 1;
  const shown = all || !long ? lines.join("\n") : null;
  const pre = `block max-h-[480px] overflow-auto whitespace-pre-wrap rounded-lg border border-hairline bg-surface-2 px-3 py-2 text-meta leading-[1.5] text-ink [overflow-wrap:anywhere] ${sans ? "font-sans" : "font-mono"}`;
  return (
    <span className="flex flex-col gap-1" data-testid="output-block">
      {all && long ? (
        // J20 (S4): every line, only the ones in view drawn.
        <AllLines text={text} className={pre} count={lines.length} />
      ) : shown !== null ? (
        <code className={pre}>
          <Coloured text={shown} />
        </code>
      ) : (
        <code className={pre}>
          <Coloured text={lines.slice(0, OUTPUT_ENDS).join("\n")} />
          {"\n"}
          <span className="font-sans text-label text-muted" data-testid="output-cut">{`… ${(lines.length - OUTPUT_ENDS * 2).toLocaleString()} lines …`}</span>
          {"\n"}
          <Coloured text={lines.slice(-OUTPUT_ENDS).join("\n")} />
        </code>
      )}
      {long && (
        <button type="button" onClick={() => setAll((now) => !now)} className="w-fit text-label font-medium text-muted underline decoration-hairline underline-offset-2 hover:text-ink" data-testid="output-show-all">
          {all ? "Show the start and end" : `Show all ${lines.length.toLocaleString()} lines`}
        </button>
      )}
    </span>
  );
});

/** Show all's output: every line, its colours kept, only the ones in
 * view drawn (J20). */
function AllLines({ text, className, count }: { text: string; className: string; count: number }): JSX.Element {
  const lines = useMemo(() => runsByLine(ansiRuns(text.replace(/\n$/, ""))), [text]);
  return (
    <WindowedLines
      count={Math.min(count, lines.length)}
      className={className.replace("whitespace-pre-wrap", "")}
      lineClass={() => "block whitespace-pre-wrap"}
      testId="output-all"
      line={(index) => {
        const runs = lines[index] ?? [];
        return runs.length === 0 ? " " : runs.map((run, at) => (run.className ? <span key={at} className={run.className}>{run.text}</span> : run.text));
      }}
    />
  );
}

function Coloured({ text }: { text: string }): JSX.Element {
  const runs = useMemo(() => ansiRuns(text), [text]);
  return (
    <>
      {runs.map((run, index) =>
        run.className ? (
          <span key={index} className={run.className}>
            {run.text}
          </span>
        ) : (
          run.text
        ),
      )}
    </>
  );
}

/** A line's look by its first character in a unified diff. */
function diffLine(line: string): string {
  if (line.startsWith("+++") || line.startsWith("---")) return "text-muted";
  if (line.startsWith("@@")) return "text-accent-hi";
  if (line.startsWith("*** ")) return "text-muted";
  if (line.startsWith("+")) return "bg-success-soft text-ink";
  if (line.startsWith("-")) return "bg-danger-soft text-ink";
  return "text-ink-2";
}

/** A unified diff (or a patch as Codex writes it): added lines on green,
 * removed on red, at most DIFF_SHOWN before Show all. */
const DiffView = memo(function DiffView({ text }: { text: string }): JSX.Element {
  const [all, setAll] = useState(false);
  const lines = useMemo(() => text.replace(/\n$/, "").split("\n"), [text]);
  const shown = all ? lines : lines.slice(0, DIFF_SHOWN);
  return (
    <span className="flex flex-col gap-1" data-testid="diff-view">
      {all && lines.length > DIFF_SHOWN ? (
        // J20 (S4): every line, only the ones in view drawn.
        <WindowedLines
          count={lines.length}
          className="block max-h-[480px] overflow-auto rounded-lg border border-hairline bg-surface-2 py-1.5 font-mono text-meta leading-[1.5]"
          lineClass={(index) => `block whitespace-pre-wrap px-3 [overflow-wrap:anywhere] ${diffLine(lines[index] ?? "")}`}
          testId="diff-all"
          line={(index) => lines[index] || " "}
        />
      ) : (
        <code className="block max-h-[480px] overflow-auto rounded-lg border border-hairline bg-surface-2 py-1.5 font-mono text-meta leading-[1.5]">
          {shown.map((line, index) => (
            <span key={index} className={`block whitespace-pre-wrap px-3 [overflow-wrap:anywhere] ${diffLine(line)}`} data-diff={line.startsWith("+") && !line.startsWith("+++") ? "add" : line.startsWith("-") && !line.startsWith("---") ? "del" : undefined}>
              {line || " "}
            </span>
          ))}
        </code>
      )}
      {lines.length > DIFF_SHOWN && (
        <button type="button" onClick={() => setAll((now) => !now)} className="w-fit text-label font-medium text-muted underline decoration-hairline underline-offset-2 hover:text-ink" data-testid="diff-show-all">
          {all ? `Show the first ${DIFF_SHOWN} lines` : `Show all ${lines.length.toLocaleString()} lines`}
        </button>
      )}
    </span>
  );
});
