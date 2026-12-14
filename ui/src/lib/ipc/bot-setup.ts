/**
 * AJ-E3871 — setting AI Juggler up with Bot, its calls: the walk as
 * kept (`bot_setup_get`), the offer shown once (`bot_setup_offered`), a
 * card's click (`bot_setup_mark`: its topic done or skipped), Skip setup
 * (`bot_setup_skip`) and Set up again (`bot_setup_again`). Bot's own
 * turns in the walk are questions (`bot_ask`), answered through its loop.
 *
 * Without a backend (the preview and tests) `window.__AIJ_BOT_SETUP__`
 * holds the walk and notes the calls; its changes follow the backend's
 * rules in small.
 */
import { call } from "./transport";
import { hasLiveBackend } from "../bridge";
import type { BotSetupInfo } from "../../types/generated/BotSetupInfo";

export type { BotSetupInfo };

/** The walk's topics in order, as the backend's table has them. */
export const SETUP_ORDER = ["name", "apps", "add", "permissions", "keep_running", "pools", "reports", "tasks", "tour"] as const;

interface BotSetupSeam {
  info?: BotSetupInfo;
  calls?: [string, unknown][];
}

declare global {
  interface Window {
    __AIJ_BOT_SETUP__?: BotSetupSeam;
  }
}

const NONE: BotSetupInfo = { state: "none", next: "name", number: 0, of: 8, done: [], skipped: [] };

function seam(): BotSetupSeam {
  window.__AIJ_BOT_SETUP__ ??= {};
  return window.__AIJ_BOT_SETUP__;
}

function note(command: string, args: unknown): void {
  (seam().calls ??= []).push([command, args]);
}

/** The preview's walk after a change: the next topic neither done nor
 * skipped, and its place. */
function settled(info: BotSetupInfo): BotSetupInfo {
  const next = SETUP_ORDER.find((id) => !info.done.includes(id) && !info.skipped.includes(id)) ?? null;
  const state = info.state === "walking" && next === null ? "done" : info.state;
  return { ...info, state, next, number: next ? SETUP_ORDER.indexOf(next) : 0 };
}

function previewSet(info: BotSetupInfo): BotSetupInfo {
  seam().info = settled(info);
  return seam().info!;
}

/** The walk as kept. */
export async function botSetupGet(): Promise<BotSetupInfo> {
  if (!hasLiveBackend()) return seam().info ?? NONE;
  return call("bot_setup_get", {});
}

/** The offer was shown: kept, so it is offered once. */
export async function botSetupOffered(): Promise<BotSetupInfo> {
  if (!hasLiveBackend()) {
    note("bot_setup_offered", {});
    const info = seam().info ?? NONE;
    return info.state === "none" ? previewSet({ ...info, state: "offered" }) : info;
  }
  return call("bot_setup_offered", {});
}

/** A card's click: its topic done (its button opened the flow) or skipped. */
export async function botSetupMark(topic: string, act: "done" | "skip"): Promise<BotSetupInfo> {
  if (!hasLiveBackend()) {
    note("bot_setup_mark", { topic, act });
    const info = seam().info ?? NONE;
    const done = info.done.filter((id) => id !== topic);
    const skipped = info.skipped.filter((id) => id !== topic);
    if (act === "done") done.push(topic);
    else skipped.push(topic);
    return previewSet({ ...info, state: info.state === "none" || info.state === "offered" ? "walking" : info.state, done, skipped });
  }
  return call("bot_setup_mark", { topic, act });
}

/** Skip setup: the whole walk. */
export async function botSetupSkip(): Promise<BotSetupInfo> {
  if (!hasLiveBackend()) {
    note("bot_setup_skip", {});
    return previewSet({ ...(seam().info ?? NONE), state: "skipped" });
  }
  return call("bot_setup_skip", {});
}

/** Set up again: the walk forgotten, to start from the first topic. */
export async function botSetupAgain(): Promise<BotSetupInfo> {
  if (!hasLiveBackend()) {
    note("bot_setup_again", {});
    return previewSet(NONE);
  }
  return call("bot_setup_again", {});
}
