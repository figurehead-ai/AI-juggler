/**
 * 0.5.11: Home's posts and Needs you now above them, so that a post never
 * moves under the pointer as the needs arrive (CI a11y 6/6: a press on a
 * post's Remind me released over another element as the needs settled,
 * and the browser sent no click).
 *
 * - The feed holds its posts until the needs are known, but never longer
 *   than `FEED_HOLD_MS`: posts already read show at once after that,
 *   however slow the needs read is (on the fixtures the needs came 30 ms
 *   after the feed, up to 190 ms on a CPU slowed four times).
 * - Needs that arrive after the posts are shown take their place only
 *   when no press is under way, and not while the pointer rests on the
 *   posts (for at most `HOVER_WAIT_MS`: what needs you never waits long
 *   on a resting pointer). Until then Needs you now keeps its skeleton.
 */
import { useEffect, useState } from "react";
import { hasLiveBackend } from "./bridge";

/** The longest the feed holds its posts for the needs. */
export const FEED_HOLD_MS = 300;
/** The longest late needs wait for a pointer resting on the posts. */
export const HOVER_WAIT_MS = 1500;
/** What a late swap would move: the parts under Needs you now. */
const BELOW = "[data-testid=home-feed]:hover, [data-testid=home-parked]:hover";

/** Whether the hold's time runs out: always with a live backend. In the
 * design preview a spec may stop its clock (`__AIJ_FEED_HOLD_CLOCK__:
 * "stopped"`), so that the needs come within the hold however slow the
 * runner (Home's layout-shift specs: on a loaded CI runner the needs came
 * after 300 ms, and the posts shown meanwhile moved, as designed for a
 * slow read). */
function holdRunsOut(): boolean {
  return hasLiveBackend() || Reflect.get(window, "__AIJ_FEED_HOLD_CLOCK__") !== "stopped";
}

/** Whether a press is under way (pointer down, not up yet). */
let pressed = false;
let listening = false;
function listen(): void {
  if (listening || typeof document === "undefined") return;
  listening = true;
  document.addEventListener("pointerdown", () => (pressed = true), true);
  for (const type of ["pointerup", "pointercancel"]) document.addEventListener(type, () => (pressed = false), true);
  // A release away from the window never comes back as a pointerup.
  window.addEventListener("blur", () => (pressed = false));
}

/** The feed's hold (`held`) and whether Needs you now draws the needs
 * (`placed`), from whether they are known. */
export function useNeedsHold(known: boolean): { held: boolean; placed: boolean } {
  // The posts were shown before the needs were known.
  const [early, setEarly] = useState(false);
  // Late needs found a moment to take their place.
  const [calm, setCalm] = useState(false);
  useEffect(listen, []);
  useEffect(() => {
    if (known || early || !holdRunsOut()) return undefined;
    const timer = setTimeout(() => setEarly(true), FEED_HOLD_MS);
    return () => clearTimeout(timer);
  }, [known, early]);
  const waiting = known && early && !calm;
  useEffect(() => {
    if (!waiting) return undefined;
    const since = performance.now();
    const timer = setInterval(() => {
      if (pressed) return;
      if (performance.now() - since < HOVER_WAIT_MS && document.querySelector(BELOW)) return;
      setCalm(true);
    }, 50);
    return () => clearInterval(timer);
  }, [waiting]);
  return { held: !known && !early, placed: known && (!early || calm) };
}
