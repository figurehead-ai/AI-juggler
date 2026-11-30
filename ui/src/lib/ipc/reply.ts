/**
 * AJ-E3403 — the composer's calls (ENGINEERING-GUIDE U3): how a session
 * can be answered here now, the user's message to it (sent only by their
 * own Send), and the project's files for `@`.
 *
 * The preview serves caps seeded by `__AIJ_REPLY__` (session id →
 * {@link ReplyCapsInfo}); a driven session seeded by `__AIJ_RUNTIME__`
 * gets a driven route's; sends are recorded in `__AIJ_REPLY_CALLS__`.
 */
import { call } from "./transport";
import { hasLiveBackend } from "../bridge";
import type { FileHitInfo } from "../../types/generated/FileHitInfo";
import type { ReplyCapsInfo } from "../../types/generated/ReplyCapsInfo";
import type { ReplyImageInput } from "../../types/generated/ReplyImageInput";
import type { ReplySentInfo } from "../../types/generated/ReplySentInfo";
import type { SlashCommandInfo } from "../../types/generated/SlashCommandInfo";

export type { FileHitInfo, ReplyCapsInfo, ReplyImageInput, ReplySentInfo, SlashCommandInfo };

declare global {
  interface Window {
    __AIJ_REPLY__?: Record<string, ReplyCapsInfo>;
    __AIJ_REPLY_CALLS__?: Array<{ sessionId: string; text: string; images: number }>;
    __AIJ_REPLY_FILES__?: string[];
  }
}
const seams = (): Window => window;

/** No route: AI Juggler can't send to it here. */
export const NO_ROUTE: ReplyCapsInfo = { route: null, waiting: null, images: null, images_why: null, steer: false, commands: [], files: false, voice: "" };

const PREVIEW_DRIVEN: ReplyCapsInfo = {
  route: "driven",
  waiting: null,
  images: { max_bytes: 5_000_000, max_count: 8, media_types: ["image/png", "image/jpeg", "image/gif", "image/webp"] },
  images_why: null,
  steer: false,
  commands: [],
  files: true,
  voice: "Sends as your message",
};

/** A driven session the preview seeded (`__AIJ_RUNTIME__`). */
function previewDriven(sessionId: string): boolean {
  const seeded: unknown = Reflect.get(window, "__AIJ_RUNTIME__");
  return typeof seeded === "object" && seeded !== null && sessionId in seeded;
}

/** How `sessionId` can be answered here now. */
export async function replyCaps(sessionId: string): Promise<ReplyCapsInfo> {
  if (!hasLiveBackend()) return seams().__AIJ_REPLY__?.[sessionId] ?? (previewDriven(sessionId) ? PREVIEW_DRIVEN : NO_ROUTE);
  return call("reply_caps", { sessionId });
}

/** The user's message (and pictures) to `sessionId`: their Send only. */
export async function replySend(sessionId: string, text: string, images: ReplyImageInput[]): Promise<ReplySentInfo> {
  if (!hasLiveBackend()) {
    (seams().__AIJ_REPLY_CALLS__ ??= []).push({ sessionId, text, images: images.length });
    return { session_id: sessionId, how: "sent" };
  }
  return call("reply_send", { sessionId, text, images });
}

/** The project's files for `@`, narrowed by `query`. */
export async function replyFiles(sessionId: string, query: string): Promise<FileHitInfo[]> {
  if (!hasLiveBackend()) {
    const q = query.toLowerCase();
    return (seams().__AIJ_REPLY_FILES__ ?? []).filter((path) => path.toLowerCase().includes(q)).map((path, n) => ({ path, suggested: n < 2 }));
  }
  return call("reply_files", { sessionId, query });
}
