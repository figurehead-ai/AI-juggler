/**
 * 0.5.11 — the card a forget asks with (the coordinator's ruling: nothing
 * goes before the user's yes). Each memory it might mean, best first, in
 * its own words, read from the store by its key (no words are kept with
 * the turn): a skeleton while that read runs, a plain error with Retry if
 * it fails, and "Forgotten." only when the store says the key is gone.
 * Forget… opens the memory screen's own sheet (the same words, the same
 * component); Keep it closes the card and nothing changes. A yes in the
 * next message does what Forget does. More matches than it shows are
 * counted, with the way to What Bot remembers. Once every memory on it is
 * gone (by Forget…, or on What Bot remembers) it says only "Forgotten.",
 * with no question and no Keep it; with some gone, it asks about the rest.
 */
import { useCallback, useEffect, useState, type JSX } from "react";
import { ConfirmShell } from "./BotConfirmParts";
import { Bar } from "../skeleton/Bones";
import { askForget, MEMORY_CHANGED } from "../../lib/bot-memory";
import { expandBot } from "../../lib/bot-store";
import { errorText } from "../../lib/bridge";
import { memoryDetail } from "../../lib/ipc/bot-memory-screen";
import type { BotMemoryInfo } from "../../types/generated/BotMemoryInfo";

export const FORGET_CARD = {
  eyebrow: "Confirm · Forget",
  /** Once everything on it is gone: nothing left to confirm. */
  doneEyebrow: "Forget",
  close: "Close",
  label: "Forget a memory",
  one: "Forget this?",
  several: "Which one should Bot forget?",
  forget: "Forget…",
  keep: "Keep it",
  keepAll: "Keep them all",
  unsaved: "Couldn’t save your choice, so the card stays open. Try again.",
  gone: "Forgotten.",
  loading: "Reading the memory",
  failed: "Couldn’t read this memory.",
  retry: "Retry",
  more: (n: number) => (n === 1 ? "1 more like it is in What Bot remembers." : `${n} more like it are in What Bot remembers.`),
  open: "Open What Bot remembers",
};

type Read = { state: "loading" } | { state: "failed"; error: string } | { state: "gone" } | { state: "here"; memory: BotMemoryInfo };

/** One memory by its key, read again when the memory changes (Retry
 * mounts a fresh read: `ChoiceRead`'s key). */
function useMemory(key: string): Read {
  const [read, setRead] = useState<Read>({ state: "loading" });
  useEffect(() => {
    let live = true;
    const load = () =>
      memoryDetail(key).then(
        (detail) => {
          if (live) setRead(detail?.item.memory ? { state: "here", memory: detail.item.memory } : { state: "gone" });
        },
        (cause: unknown) => {
          if (live) setRead({ state: "failed", error: errorText(cause) });
        },
      );
    void load();
    const again = () => void load();
    window.addEventListener(MEMORY_CHANGED, again);
    return () => {
      live = false;
      window.removeEventListener(MEMORY_CHANGED, again);
    };
  }, [key]);
  return read;
}

function Choice({ memoryKey, onGone }: { memoryKey: string; onGone: (key: string, gone: boolean) => void }): JSX.Element {
  const [tries, setTries] = useState(0);
  return <ChoiceRead key={tries} memoryKey={memoryKey} retry={() => setTries((n) => n + 1)} onGone={onGone} />;
}

function ChoiceRead({ memoryKey, retry, onGone }: { memoryKey: string; retry: () => void; onGone: (key: string, gone: boolean) => void }): JSX.Element {
  const read = useMemory(memoryKey);
  // Only the store saying the key is gone counts: a failed read keeps it.
  const gone = read.state === "gone";
  useEffect(() => onGone(memoryKey, gone), [memoryKey, gone, onGone]);
  return (
    <li className="flex min-h-11 items-center gap-2 rounded-[10px] bg-surface px-3 py-2.5 inset-ring-1 inset-ring-hairline/75 [[data-theme=dark]_&]:bg-surface-2" data-testid="bot-forget-choice" aria-busy={read.state === "loading"}>
      {read.state === "loading" && (
        <output className="grow" aria-label={FORGET_CARD.loading}>
          <Bar className="h-3.5 w-3/4" />
        </output>
      )}
      {read.state === "failed" && (
        <>
          <span className="grow text-meta text-ink-2" title={read.error} data-testid="bot-forget-failed">
            {FORGET_CARD.failed}
          </span>
          <button type="button" className="inline-flex h-7 items-center rounded-lg px-2.5 text-meta font-medium text-accent-hi outline-none hover:bg-surface-2 focus-visible:ring-2 focus-visible:ring-accent/60" onClick={retry}>
            {FORGET_CARD.retry}
          </button>
        </>
      )}
      {read.state === "gone" && <span className="grow text-[15px] leading-normal text-muted">{FORGET_CARD.gone}</span>}
      {read.state === "here" && (
        <>
          <span className="grow text-[15px] leading-normal text-ink-2">{`“${read.memory.text}”`}</span>
          <button type="button" className="inline-flex h-7 items-center rounded-lg bg-surface-2 px-2.5 text-meta font-medium text-danger inset-ring-1 inset-ring-hairline outline-none hover:bg-surface-3 focus-visible:ring-2 focus-visible:ring-accent/60" onClick={() => askForget(read.memory)} data-testid="bot-forget-choice-forget">
            {FORGET_CARD.forget}
          </button>
        </>
      )}
    </li>
  );
}

/** Opens What Bot remembers (as a memory row does). */
function openMemories(): void {
  expandBot();
  window.setTimeout(() => window.dispatchEvent(new Event("aij:bot-memories")), 0);
}

/** The card, on the newest answer until it is closed. `onClose` saves
 * the closing on the turn; the card goes only once that has worked, and
 * a failed save says so with the same button to try again. */
export function BotForgetCard({ keys, more, onClose }: { keys: string[]; more: number; onClose: () => Promise<void> }): JSX.Element {
  const [unsaved, setUnsaved] = useState(false);
  const [gone, setGone] = useState<ReadonlySet<string>>(new Set());
  const onGone = useCallback((key: string, isGone: boolean) => {
    setGone((was) => {
      if (was.has(key) === isGone) return was;
      const next = new Set(was);
      if (isGone) next.add(key);
      else next.delete(key);
      return next;
    });
  }, []);
  const left = keys.filter((key) => !gone.has(key)).length;
  const done = left === 0;
  const close = () => {
    setUnsaved(false);
    onClose().catch(() => setUnsaved(true));
  };
  return (
    <ConfirmShell label={FORGET_CARD.label} testId="bot-forget-card" eyebrow={done ? FORGET_CARD.doneEyebrow : FORGET_CARD.eyebrow} {...(done ? { closeLabel: FORGET_CARD.close } : {})} onClose={close}>
      {done ? (
        <p className="text-[15px] text-muted" data-testid="bot-forget-done">
          {FORGET_CARD.gone}
        </p>
      ) : (
        <p className="text-[15px] text-ink-2">{left === 1 ? FORGET_CARD.one : FORGET_CARD.several}</p>
      )}
      {/* The reads stay mounted once all are gone, so the card follows the store. */}
      <ul className="flex flex-col gap-2" hidden={done}>
        {keys.map((key) => (
          <Choice key={key} memoryKey={key} onGone={onGone} />
        ))}
      </ul>
      {more > 0 && !done && (
        <p className="flex flex-wrap items-center gap-x-2 text-meta text-ink-2" data-testid="bot-forget-more">
          {FORGET_CARD.more(more)}
          <button type="button" className="font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" onClick={openMemories}>
            {FORGET_CARD.open}
          </button>
        </p>
      )}
      {unsaved && (
        <p className="text-meta text-ink-2" role="alert" data-testid="bot-forget-unsaved">
          {FORGET_CARD.unsaved}
        </p>
      )}
      {!done && (
        <div className="flex items-center gap-2">
          <button type="button" className="inline-flex h-7 items-center rounded-lg bg-accent-fill px-2.5 text-meta font-medium text-white outline-none focus-visible:ring-2 focus-visible:ring-accent/60" onClick={close} data-testid="bot-forget-keep">
            {left > 1 ? FORGET_CARD.keepAll : FORGET_CARD.keep}
          </button>
        </div>
      )}
    </ConfirmShell>
  );
}
