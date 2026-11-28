/**
 * D-157 — "This is wrong" about a digest line the model wrote
 * (`digest_line_wrong`, kept on this Mac only, for the next accuracy
 * round): the digest's feed item and the line's session name it.
 *
 * The preview and tests read `window.__AIJ_DIGEST_LINE_WRONG__`, the
 * marked lines as "<item>:<session>".
 */
import { call } from "./transport";
import { hasLiveBackend } from "../bridge";

declare global {
  interface Window {
    __AIJ_DIGEST_LINE_WRONG__?: string[];
  }
}

/** Marks `line` of digest `digest`'s session `session` wrong (`wrong`
 * false: its Undo). */
export async function digestLineWrong(digest: string, session: string, line: string, wrong = true): Promise<void> {
  if (!hasLiveBackend()) {
    const key = `${digest}:${session}`;
    window.__AIJ_DIGEST_LINE_WRONG__ = [...(window.__AIJ_DIGEST_LINE_WRONG__ ?? []).filter((one) => one !== key), ...(wrong ? [key] : [])];
    return;
  }
  return call("digest_line_wrong", { digest, session, line, wrong });
}
