/**
 * ADR-0042 §5.4 — a Bot report's reactions: Useful or Not useful (one per
 * report), Pin, seen on screen (once), and This is wrong on a sentence
 * (kept on this Mac only, for the next accuracy round).
 *
 * The preview and tests read `window.__AIJ_REPORT_ACTS__`, each act as
 * "<verb>:<id>[:<value>]".
 */
import { call } from "./transport";
import { hasLiveBackend } from "../bridge";

declare global {
  interface Window {
    __AIJ_REPORT_ACTS__?: string[];
  }
}

function kept(act: string): void {
  window.__AIJ_REPORT_ACTS__ = [...(window.__AIJ_REPORT_ACTS__ ?? []), act];
}

/** Useful, Not useful, or neither (`null`). */
export async function reportReact(id: string, reaction: "useful" | "not_useful" | null): Promise<boolean> {
  if (!hasLiveBackend()) {
    kept(`react:${id}:${reaction ?? "none"}`);
    return true;
  }
  return call("reports_react", { id, reaction });
}

/** Pinned or not. */
export async function reportPin(id: string, pinned: boolean): Promise<boolean> {
  if (!hasLiveBackend()) {
    kept(`pin:${id}:${pinned}`);
    return true;
  }
  return call("reports_pin", { id, pinned });
}

/** On screen 2 s or more. */
export async function reportSeen(id: string): Promise<boolean> {
  if (!hasLiveBackend()) {
    kept(`seen:${id}`);
    return true;
  }
  return call("reports_seen", { id });
}

/** This is wrong (`wrong` false: its Undo) about sentence `sentence`. */
export async function reportWrong(id: string, sentence: number, text: string, wrong = true): Promise<void> {
  if (!hasLiveBackend()) {
    kept(`wrong:${id}:${sentence}:${wrong}`);
    return;
  }
  return call("reports_wrong", { id, sentence, text, wrong });
}

/** A report's cite (or a need's session) opened. */
export async function reportsOpened(id: string, kind: string, record: string): Promise<boolean> {
  if (!hasLiveBackend()) {
    kept(`opened:${id}:${kind}:${record}`);
    return true;
  }
  return call("reports_opened", { id, kind, record });
}
