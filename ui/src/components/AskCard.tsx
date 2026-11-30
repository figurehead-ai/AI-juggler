/**
 * AJ-E2307 (D-28 as amended by D-40) — a session's open ask, answered in
 * AI Juggler: an approval with the tool's own options, in the tool's own
 * words ("Allow once", "Always allow `npm test`", "Deny"), or a question
 * with the tool's choices and a reply box. The user's click is the answer;
 * nothing here answers on a timer or by default. "Always allow" is the
 * tool's own rule, so it shows (and can be taken back) in the tool too.
 *
 * Small approvals come often (the lab of 2026-10-25: even `ls` asks), so
 * the batch view lists every open ask at once and each card answers from
 * the keyboard: `1`–`9` pick an option, `Enter` the first.
 *
 * A terminal session's ask (from its hooks) has no options here: it is
 * answered in its terminal, and the card says so.
 */
import { useState, type JSX, type KeyboardEvent } from "react";
import { Button } from "./primitives";
import { errorText } from "../lib/bridge";
import { runtimeAnswer, useOpenAsks, type AskInfo } from "../lib/ipc/runtime";
import { noteStop } from "../lib/turn-words";
import type { AskOptionInfo } from "../types/generated/AskOptionInfo";

/** The option's button style: the first allow is the primary. */
function variantOf(option: AskOptionInfo, first: boolean): "primary" | "secondary" | "danger" {
  if (option.effect === "deny_and_stop") return "danger";
  return first && option.effect === "allow_once" ? "primary" : "secondary";
}

function kindWords(ask: AskInfo): string {
  if (ask.kind === "question") return "Asks you";
  switch (ask.approval_kind) {
    case "command":
      return "Wants to run";
    case "file_change":
      return "Wants to change files";
    case "permissions":
      return "Wants more access";
    case "tool":
      return "A tool asks";
    default:
      return "Asks to";
  }
}

function Approval({ ask, busy, answer, lead }: { ask: AskInfo; busy: boolean; answer: (option: string) => void; lead: boolean }): JSX.Element {
  if (ask.options.length === 0) {
    return <p className="text-label text-muted" data-testid="ask-in-terminal">Answer it in its terminal: Go to it.</p>;
  }
  return (
    <div className="flex flex-wrap items-center gap-1.5" role="group" aria-label="The tool's own options">
      {ask.options.map((option, index) => (
        <Button
          key={option.id}
          size="sm"
          variant={variantOf(option, lead && index === 0)}
          disabled={busy}
          title={option.rule ? `The tool remembers: ${option.rule}. Take it back in the tool.` : undefined}
          aria-keyshortcuts={index < 9 ? String(index + 1) : undefined}
          data-testid={`ask-option-${option.id}`}
          onClick={() => answer(option.id)}
        >
          {index < 9 && <span aria-hidden="true" className="opacity-60">{index + 1}</span>}
          {option.label}
        </Button>
      ))}
    </div>
  );
}

function QuestionForm({ ask, busy, reply, lead }: { ask: AskInfo; busy: boolean; reply: (parts: { part: string; answers: string[] }[]) => void; lead: boolean }): JSX.Element {
  const [picked, setPicked] = useState<Record<string, string[]>>({});
  const [typed, setTyped] = useState<Record<string, string>>({});
  const answersOf = (id: string) => {
    const free = (typed[id] ?? "").trim();
    return free ? [...(picked[id] ?? []), free] : (picked[id] ?? []);
  };
  const ready = ask.parts.every((part) => answersOf(part.id).length > 0);
  return (
    <form
      className="flex flex-col gap-2"
      onSubmit={(event) => {
        event.preventDefault();
        if (ready) reply(ask.parts.map((part) => ({ part: part.id, answers: answersOf(part.id) })));
      }}
    >
      {ask.parts.map((part) => (
        <fieldset key={part.id} className="flex flex-col gap-1.5">
          <legend className="text-label text-ink">
            {part.header && <span className="mr-1.5 text-label uppercase tracking-wider text-muted">{part.header}</span>}
            {part.question}
          </legend>
          {part.choices.length > 0 && (
            <div className="flex flex-wrap gap-1.5">
              {part.choices.map((choice) => {
                const on = (picked[part.id] ?? []).includes(choice.label);
                return (
                  <Button
                    key={choice.label}
                    size="sm"
                    variant={on ? "chosen" : "secondary"}
                    aria-pressed={on}
                    title={choice.description ?? undefined}
                    disabled={busy}
                    onClick={() =>
                      setPicked((was) => {
                        const list = was[part.id] ?? [];
                        const next = on ? list.filter((label) => label !== choice.label) : part.multi ? [...list, choice.label] : [choice.label];
                        return { ...was, [part.id]: next };
                      })
                    }
                  >
                    {choice.label}
                  </Button>
                );
              })}
            </div>
          )}
          {part.free_text && (
            <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
              type={part.secret ? "password" : "text"}
              aria-label={part.choices.length > 0 ? `Or your own answer to: ${part.question}` : `Your answer to: ${part.question}`}
              placeholder={part.choices.length > 0 ? "Or your own answer…" : "Your answer…"}
              className="h-8 rounded-lg border border-hairline bg-surface-2 px-2.5 text-label text-ink outline-none focus:border-accent/60"
              value={typed[part.id] ?? ""}
              disabled={busy}
              onChange={(event) => setTyped((was) => ({ ...was, [part.id]: event.target.value }))}
            />
          )}
        </fieldset>
      ))}
      <div>
        <Button type="submit" size="sm" variant={lead ? "primary" : "secondary"} disabled={busy || !ready} data-testid="ask-reply">
          Send answer
        </Button>
      </div>
    </form>
  );
}

/** One open ask. `title` names its session when shown among others.
 * `answer` carries the click elsewhere (E18: an agent's held message
 * goes to the pool's ask, not a tool's); the card is the same. */
/** `plain`: inside a panel that already frames it (a pool's inspector),
 * a tinted section without its own border (design review #36). */
/** `lead`: its first allow is the view's one filled button (false when
 * another card above it already has it: Home's Needs you, one per view). */
export function AskCard({ ask, title, kindLabel, answer, onAnswered, plain = false, lead = true }: { ask: AskInfo; title?: string; kindLabel?: string; answer?: (option: string) => Promise<void>; onAnswered?: () => void; plain?: boolean; lead?: boolean }): JSX.Element {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const send = (reply: Parameters<typeof runtimeAnswer>[2]) => {
    setBusy(true);
    setError(null);
    // F-rc3f-5: the turn a tool's Deny and stop ends then says so in
    // words (the tool's own code for it was "error_during_execution").
    const stops = !answer && ask.options.find((option) => option.id === reply.option)?.effect === "deny_and_stop";
    const undo = stops ? noteStop(ask.session_id, "deny_and_stop") : null;
    const sent = answer && reply.option ? answer(reply.option) : runtimeAnswer(ask.session_id, ask.id, reply);
    void sent.then(
      () => {
        setBusy(false);
        onAnswered?.();
      },
      (cause) => {
        undo?.();
        setBusy(false);
        setError(errorText(cause));
      },
    );
  };
  const onKey = (event: KeyboardEvent<HTMLDivElement>) => {
    if (ask.kind !== "approval" || busy || event.target instanceof HTMLInputElement) return;
    const index = event.key === "Enter" ? 0 : Number.parseInt(event.key, 10) - 1;
    const option = Number.isInteger(index) && index >= 0 ? ask.options[index] : undefined;
    if (option) {
      event.preventDefault();
      send({ option: option.id });
    }
  };
  return (
    <div
      tabIndex={0}
      onKeyDown={onKey}
      // 0.5.1 F59 (PAT-COLOR-2, PAT-SURF-1): a need card's look, by tone,
      // with an amber mark; never an amber fill behind words or an outline.
      // Inside a panel that already frames it (`plain`), one tone step up.
      className={"flex flex-col gap-2 outline-none focus-visible:ring-1 focus-visible:ring-accent/60 " + (plain ? "rounded-lg bg-surface-2 p-3" : "rounded-xl bg-surface px-3.5 py-3")}
      data-testid="ask-card"
      data-level={2}
      data-ask={ask.id}
      aria-label={`${kindLabel ?? kindWords(ask)}: ${ask.summary}${title ? ` — ${title}` : ""}`}
    >
      <div className="flex min-w-0 flex-col gap-0.5">
        <span className="flex min-w-0 items-center gap-1.5 text-label font-semibold uppercase tracking-wider text-warning" data-testid="ask-kind">
          {/* The ask's mark: its level's amber dot (decoration, the words say it). */}
          <span aria-hidden="true" className="level-mark shrink-0" data-level={2} data-testid="ask-mark" />
          <span className="min-w-0">
            {kindLabel ?? kindWords(ask)}
            {title ? ` · ${title}` : ""}
          </span>
        </span>
        {kindLabel ? (
          <span className="text-body text-ink">{ask.summary}</span>
        ) : ask.kind === "approval" ? (
          <code className="truncate font-mono text-label text-ink" title={ask.summary}>
            {ask.summary}
          </code>
        ) : (
          ask.parts.length === 0 && <span className="text-label text-ink">{ask.summary}</span>
        )}
        {ask.reason && <span className="whitespace-pre-wrap text-meta text-muted">{ask.reason}</span>}
      </div>
      {ask.kind === "approval" ? (
        <Approval ask={ask} busy={busy} answer={(option) => send({ option })} lead={lead} />
      ) : ask.parts.length > 0 ? (
        <QuestionForm ask={ask} busy={busy} reply={(replies) => send({ replies })} lead={lead} />
      ) : (
        <p className="text-label text-muted" data-testid="ask-in-terminal">Answer it in its terminal: Go to it.</p>
      )}
      {error && (
        <p role="alert" className="text-label text-danger">
          {error}
        </p>
      )}
    </div>
  );
}

/** Every open ask of the driven sessions, together (Needs you's batch
 * view): small approvals answered one after another without leaving
 * Home. `titleOf` names each one's session. */
export function AskBatch({ titleOf }: { titleOf: (sessionId: string) => string | undefined }): JSX.Element | null {
  return <AskBatchOf asks={useBatchAsks()} titleOf={titleOf} />;
}

/** The open asks the batch shows (Needs you reads them once, to know
 * whether a card above its own has the view's one filled button). */
export function useBatchAsks(): AskInfo[] {
  return useOpenAsks().filter((ask) => ask.options.length > 0 || ask.parts.length > 0);
}

/** The batch drawn from asks read elsewhere; `lead`: its first card has
 * the view's one filled button. */
export function AskBatchOf({ asks, titleOf, lead = true }: { asks: AskInfo[]; titleOf: (sessionId: string) => string | undefined; lead?: boolean }): JSX.Element | null {
  if (asks.length === 0) return null;
  return (
    <div className="flex flex-col gap-2" data-testid="ask-batch">
      <span className="text-label text-muted">
        {asks.length === 1 ? "1 question from a session" : `${asks.length} questions from your sessions`}
        {" · answer here, or go to the session"}
      </span>
      {asks.map((ask, index) => (
        <AskCard key={`${ask.session_id}:${ask.id}`} ask={ask} title={titleOf(ask.session_id)} lead={lead && index === 0} />
      ))}
    </div>
  );
}
