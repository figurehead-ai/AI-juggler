/**
 * D-175: what Home's Bot reports says while no report is there yet: when
 * the next one comes and what it waits for, or why none comes and where
 * that is changed. The maintainer saw "No report yet" for a day with no
 * why (0.5.6); each reason here is one the backend can be in.
 */
import { useEffect, useState } from "react";
import { reportsNext, type ReportsNextInfo } from "./ipc/reports-next";
import type { JobAnswer } from "./bot-reports";
import { whenWords } from "./time-words";

/** Where a reason is changed: Settings' section, or none. */
export type ReportsFix = { label: string; section: "notifications" | "ai-models" } | null;

/** The line under Bot reports with none yet, and its fix, if any. */
export function nextReportWords(info: ReportsNextInfo | null, job: JobAnswer | null | undefined, now: number = Date.now()): { line: string; fix: ReportsFix } {
  if (info?.state === "off") return { line: "Reports are turned off.", fix: { label: "Turn on", section: "notifications" } };
  if (job?.state === "beta_off") return { line: "Bot's reports are turned off in AI settings; AI Juggler's summary shows under All.", fix: { label: "AI settings", section: "ai-models" } };
  if (job?.state === "waiting") return { line: `Reports start once ${job.model_name ?? "the model"} is ready.`, fix: { label: "AI settings", section: "ai-models" } };
  if (!info) return { line: "", fix: null };
  const at = info.next_ms === null ? null : whenWords(info.next_ms, now);
  switch (info.state) {
    case "battery":
      return { line: "Reports wait while the battery is low.", fix: null };
    case "away":
      return { line: "The next one comes when you're back at your Mac, covering the time away.", fix: null };
    case "quiet":
      return { line: at ? `Reports wait for quiet hours to end at ${at}.` : "Reports wait for quiet hours to end.", fix: null };
    default:
      break;
  }
  if (at === null) return { line: "The next one comes when something breaks or a lot gets done.", fix: null };
  if (info.waits === "due") return { line: `The next one comes at ${at}.`, fix: null };
  if (info.waits === "slot") {
    const sessions = info.changed === 1 ? "1 session" : `${info.changed} sessions`;
    return { line: `The next one comes at ${at}, covering ${sessions} that changed.`, fix: null };
  }
  return { line: `The next one comes at ${at}, once something changes.`, fix: null };
}

/** How often the line is read again while it shows. */
const REREAD_MS = 60_000;

/** Where the next report stands, read now and each minute while shown
 * (`null` until read). */
export function useReportsNext(): ReportsNextInfo | null {
  const [info, setInfo] = useState<ReportsNextInfo | null>(null);
  useEffect(() => {
    let live = true;
    const read = () => void reportsNext().then((next) => live && setInfo(next), () => undefined);
    read();
    const timer = window.setInterval(read, REREAD_MS);
    return () => {
      live = false;
      window.clearInterval(timer);
    };
  }, []);
  return info;
}
