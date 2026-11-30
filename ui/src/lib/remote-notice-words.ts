/**
 * AJ-E2023 R2 — how a remote notice reads in the band. The title, the
 * body and the link's words come from the signed file (plain text the app
 * has checked: no markup, no control or direction characters, bounded
 * lengths); the window's own words are here: the link's words when the
 * file gives none, and the close's name. D-117: a notice's level is the
 * Banner's tone, never louder than the app capped it to.
 */
import type { RemoteNoticeInfo } from "./ipc/remote";

/** D-117's levels as the Banner's tones: a note, needs you, broken. */
export const NOTICE_TONE: Record<RemoteNoticeInfo["level"], "neutral" | "warning" | "danger"> = {
  info: "neutral",
  needs_you: "warning",
  broken: "danger",
};

/** The link's words: the file's, else the window's own. */
export function noticeLinkLabel(notice: RemoteNoticeInfo): string {
  return notice.link_label ?? "Read more";
}

/** The close's name for screen readers: what it closes. */
export function noticeCloseLabel(notice: RemoteNoticeInfo): string {
  return `Hide the notice: ${notice.title}`;
}
