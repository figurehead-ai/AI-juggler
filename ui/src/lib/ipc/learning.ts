/**
 * ADR-0042 §7.4–§7.5 and §6 — What Bot noticed (the observed preferences,
 * their why, one item's Forget, Forget what Bot learned), the Learn from
 * what I do switch, and How Bot reports (the stated report preferences).
 *
 * Without a backend (the preview and tests) it keeps its own state.
 */
import { call } from "./transport";
import { hasLiveBackend } from "../bridge";
import type { LearningInfo } from "../../types/generated/LearningInfo";
import type { ReportPrefInfo } from "../../types/generated/ReportPrefInfo";

export type { LearningInfo, ReportPrefInfo };

let preview: LearningInfo = { on: true, items: [] };
let previewPrefs: ReportPrefInfo[] = [];

/** Seeds the preview's state (tests). */
export function seedLearning(info: LearningInfo, prefs: ReportPrefInfo[] = []): void {
  preview = info;
  previewPrefs = prefs;
}

export async function learningGet(): Promise<LearningInfo> {
  if (!hasLiveBackend()) return preview;
  return call("learning_get", {});
}

export async function learningForget(key: string): Promise<LearningInfo> {
  if (!hasLiveBackend()) {
    preview = { ...preview, items: preview.items.filter((item) => item.key !== key) };
    return preview;
  }
  return call("learning_forget", { key });
}

export async function learningForgetAll(): Promise<LearningInfo> {
  if (!hasLiveBackend()) {
    preview = { ...preview, items: [] };
    return preview;
  }
  return call("learning_forget_all", {});
}

export async function learningSet(on: boolean, forget: boolean): Promise<LearningInfo> {
  if (!hasLiveBackend()) {
    preview = { on, items: !on && forget ? [] : preview.items };
    return preview;
  }
  return call("learning_set", { on, forget });
}

export async function reportPrefsGet(): Promise<ReportPrefInfo[]> {
  if (!hasLiveBackend()) return previewPrefs;
  return call("reports_prefs_get", {});
}

export async function reportPrefsForget(key: string): Promise<ReportPrefInfo[]> {
  if (!hasLiveBackend()) {
    previewPrefs = previewPrefs.filter((one) => one.key !== key);
    return previewPrefs;
  }
  return call("reports_prefs_forget", { key });
}

/** A feed post's target opened (an observation; nothing while learning is off). */
export async function learningOpened(kind: string, project: string | null): Promise<boolean> {
  if (!hasLiveBackend()) return true;
  return call("learning_opened", { kind, project });
}

/** 0.5.7: a session or project opened from the rail, or a session gone to
 * in its app (Go to it): an observation about it and its project (ADR-0042
 * §7.1; nothing while learning is off). Never waited on, never fails the
 * open. */
export function learningOpenedRecord(kind: "session" | "project", id: string, project: string | null, surface: "rail" | "goto"): void {
  if (!hasLiveBackend()) return;
  void call("learning_opened_record", { kind, id, project, surface }).catch(() => undefined);
}
