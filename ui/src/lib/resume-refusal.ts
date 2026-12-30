/**
 * rc21: a conversation its tool won't resume by its id (a copy an older
 * AI Juggler made) carries its tool's words for why, from the backend's
 * one check (`features::launch::resume_gate`). Every door that resumes it
 * (Resume, Continue as CLI, Copy the resume command, a menu's or
 * ⌘K's) says those words in place, and none acts.
 */
import type { ResumeRefusalInfo } from "../types/generated/ResumeRefusalInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import { toolSpec } from "./tools";

export type { ResumeRefusalInfo };

/** Why it can't be resumed, with how to find the original when AI
 * Juggler doesn't know it; `null` when it can. */
export function resumeRefusalWords(refusal: ResumeRefusalInfo | null | undefined): string | null {
  if (!refusal) return null;
  return refusal.find ? `${refusal.why}. ${refusal.find}` : refusal.why;
}

/** The backend's own words when a conversation is open in another
 * session (the Claude app, a terminal): Continue as CLI refuses it. */
export const OPEN_ELSEWHERE = "It's open in another session now: close it there first, then continue here";

/** Why "Continue as CLI" can't run now, said at the button (the
 * rc31 walk: with the conversation open in the Claude app the reason was
 * only in app.log): open in another session, or its tool's refusal;
 * `null` when it can. */
export function continueWhy(conversation: { live: boolean; resume_refusal?: ResumeRefusalInfo | null }): string | null {
  return conversation.live ? OPEN_ELSEWHERE : resumeRefusalWords(conversation.resume_refusal);
}

/** AJ-E2326 R3: a move holds the conversation (it runs, or it was refused
 * or undone a moment ago and the conversation is opening again where it
 * was): Continue as CLI isn't offered, the move's next steps are. */
export function heldByMove(conversation: { resume_refusal?: ResumeRefusalInfo | null }): boolean {
  return conversation.resume_refusal?.moving === true;
}

/** AJ-E2326 R3: what Continue as CLI does, said on it when the
 * conversation's own app is the page's primary. */
export const CONTINUE_IN_TERMINAL = "Starts it in a terminal here, on this account";

/** A session that has ended (its page offers Relaunch, and Resume where
 * its tool resumes). */
export const ENDED_STATUSES: readonly string[] = ["finished", "stopped", "failed", "handed_over"];

/** Whether an ended session's page offers a Resume that carries on its
 * conversation: its tool resumes by id, it has a conversation, and its
 * tool doesn't refuse it. A signed-out or out-of-room account still
 * offers it, with the line under it that says what to do first. */
export function resumeOffered(session: Pick<InstanceInfo, "status" | "provider" | "conversation_id" | "resume_refusal">): boolean {
  return ENDED_STATUSES.includes(session.status) && toolSpec(session.provider).supports.resume && session.conversation_id !== null && resumeRefusalWords(session.resume_refusal) === null;
}
