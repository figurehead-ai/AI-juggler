/**
 * ADR-0041 §6 (amended 2026-11-30): a model's answer that lands after
 * the window stopped waiting for it. A feed summary or a turn review's
 * lines not written within their wait come back as "still coming"; the
 * request stays in its lane and finishes, and its answer arrives as an
 * event (`feed://line`, `review://lines`) for whoever still shows it.
 *
 * One listener per event however many posts wait (none while nothing
 * waits, and none while the window is hidden: `listenWhileShown`); when
 * the window shows again each waiter hears `null`, to ask again (the
 * backend has kept the answer, or joins the writing still under way).
 * The preview and tests send the same event on `window` as a
 * `CustomEvent` whose `detail` is the answer.
 */
import { hasLiveBackend } from "./bridge";
import { listenWhileShown } from "./shown-window";

/** Whether `detail` reads as a late answer about a turn (both answers
 * carry their turn's key and their state). */
export function namesTurn(detail: unknown): detail is { turn: string; state: string } {
  return typeof detail === "object" && detail !== null && "turn" in detail && "state" in detail;
}

/** Who waits on one kind of late answer: `on` adds a waiter and returns
 * its stop. `read` checks an event's payload (`null`: not one). */
export function lateAnswers<T>(event: string, read: (detail: unknown) => T | null): (heard: (answer: T | null) => void) => () => void {
  const waiters = new Set<(answer: T | null) => void>();
  let stop: (() => void) | null = null;
  const tell = (answer: T | null) => {
    for (const heard of [...waiters]) heard(answer);
  };
  const told = (detail: unknown) => {
    const answer = read(detail);
    if (answer !== null) tell(answer);
  };
  const onWindow = (sent: Event) => {
    if (sent instanceof CustomEvent) told(sent.detail);
  };
  return (heard) => {
    waiters.add(heard);
    if (waiters.size === 1) {
      window.addEventListener(event, onWindow);
      stop = hasLiveBackend() ? listenWhileShown<unknown>(event, told, () => tell(null)) : null;
    }
    return () => {
      if (!waiters.delete(heard) || waiters.size > 0) return;
      window.removeEventListener(event, onWindow);
      stop?.();
      stop = null;
    };
  };
}
