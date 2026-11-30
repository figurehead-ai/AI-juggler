/**
 * A dialog the bridge raises with a window event and waits on (the
 * wrong-account pause, the busy-project offer): one request at a time,
 * claimed so the bridge knows a dialog is up (else it cancels), answered
 * once. While it is up, focus starts on the chosen radio or the first
 * button, Tab stays inside (`TABBABLE`) and Esc answers `cancel`.
 */
import { useCallback, useEffect, useLayoutEffect, useRef, useState, type RefObject } from "react";
import { TABBABLE, wrapTab } from "./DialogFrame";

export function useRaisedDialog<R extends { resolve: (decision: D) => void }, D>(
  eventName: string,
  /** The field every request carries ("check", "offer"). */
  key: string,
  cancel: D,
  /** Called with each new request before it shows (to reset its choices). */
  onRaise?: (request: R) => void,
): { request: R | null; decide: (decision: D) => void; dialogRef: RefObject<HTMLDivElement | null> } {
  const [request, setRequest] = useState<R | null>(null);
  const dialogRef = useRef<HTMLDivElement | null>(null);
  // The latest onRaise and cancel (the caller passes new ones each render).
  const latest = useRef({ onRaise, cancel });
  useLayoutEffect(() => {
    latest.current = { onRaise, cancel };
  });

  useEffect(() => {
    // A request as the bridge sends it: an object with its `key` field and
    // the `resolve` that answers it.
    const isRaised = (detail: unknown): detail is R & { claimed?: boolean } =>
      typeof detail === "object" && detail !== null && key in detail && "resolve" in detail && typeof detail.resolve === "function";
    const onRequest = (event: Event) => {
      const detail: unknown = event instanceof CustomEvent ? event.detail : null;
      if (!isRaised(detail)) return;
      detail.claimed = true;
      latest.current.onRaise?.(detail);
      setRequest(detail);
    };
    window.addEventListener(eventName, onRequest);
    return () => window.removeEventListener(eventName, onRequest);
  }, [eventName, key]);

  const decide = useCallback(
    (decision: D) => {
      request?.resolve(decision);
      setRequest(null);
    },
    [request],
  );

  useEffect(() => {
    if (!request) return undefined;
    const node = dialogRef.current;
    node?.querySelector<HTMLElement>("input:checked, button")?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        decide(latest.current.cancel);
      }
      if (event.key === "Tab" && node) wrapTab(event, node, TABBABLE);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [request, decide]);

  return { request, decide, dialogRef };
}
