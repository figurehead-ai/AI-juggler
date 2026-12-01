/**
 * AJ-E3405 — the quick-reply sheet: a decision without opening the
 * session. Opened by its id (`openQuickReply`) from a Needs you item's
 * own primary or a clicked notification for a session waiting on the
 * user, over whatever page shows. It holds the session page's reply area
 * (`ReplyArea`): AJ-E3403's composer when its caps have a route (⌘↩
 * sends; a stray Return makes a line), AJ-E3404's choice when not. No
 * second composer, no second answer path; an open ask keeps its AskCard.
 *
 * The frame is the app's (DialogFrame, size M): the session's name and
 * App in the header, what it asked when its tool said, the reply area;
 * Open its page and Close (Esc) in the footer. A sent message closes it.
 * Esc, Close or a click outside give the keyboard back to what opened it.
 */
import { useCallback, useEffect, useState, type JSX } from "react";
import { Button } from "./primitives";
import { DialogFrame, DialogOverlay } from "./DialogFrame";
import { useActionHost } from "./ItemMenu";
import { useEscapeCloses } from "../lib/use-escape-closes";
import { useConversations } from "../lib/conversations";
import { focusHandoverSoon } from "../lib/handover-focus";
import { openQuickReply, type QuickReplyTarget } from "../lib/quick-reply";
import { ReplyArea } from "../pages/session/ReplyArea";
import { useSessionApp } from "../pages/session/AccountMenu";
import { fromConversation, fromInstance, speakerName, type SessionModel } from "../pages/session/model";
import type { ConversationInfo } from "../lib/ipc/conversations";
import type { InstanceInfo } from "../types/generated/InstanceInfo";

/** The session the sheet is for, as its page reads it. */
function useTargetModel(target: QuickReplyTarget, sessions: readonly InstanceInfo[]): { model: SessionModel; session: InstanceInfo | null; conversation: ConversationInfo | null } | null {
  const { all } = useConversations();
  if (target.kind === "session") {
    const session = sessions.find((one) => one.id === target.id);
    if (!session) return null;
    const seen = all.find((c) => c.session_id === session.id) ?? all.find((c) => c.account_id === session.account_id && c.id === session.conversation_id);
    return { model: fromInstance(session, seen), session, conversation: null };
  }
  const conversation = all.find((c) => c.account_id === target.accountId && c.id === target.id);
  return conversation ? { model: fromConversation(conversation), session: null, conversation } : null;
}

export function QuickReplySheet({ target, sessions, onOpenSession }: { target: QuickReplyTarget; sessions: readonly InstanceInfo[]; onOpenSession: (id: string) => void }): JSX.Element | null {
  const host = useActionHost();
  const found = useTargetModel(target, sessions);
  // What opened it gets the keyboard back (WCAG 2.4.3).
  const [opener] = useState(() => (document.activeElement instanceof HTMLElement ? document.activeElement : null));
  const close = useCallback(() => {
    openQuickReply(null);
    requestAnimationFrame(() => opener?.isConnected && opener.focus());
  }, [opener]);
  useEscapeCloses(close);
  // A session gone from the lists meanwhile: nothing to answer.
  useEffect(() => {
    if (!found) openQuickReply(null);
  }, [found]);
  const app = useSessionApp(found?.model ?? EMPTY);
  if (!found) return null;
  const { model, session, conversation } = found;
  const openPage = () => {
    openQuickReply(null);
    if (session) onOpenSession(session.id);
    else if (conversation) host.openConversation?.(conversation);
  };
  // The page's own Go to, by its id: its desktop app's window, or the
  // window another app runs it in.
  const goTo = session ? (session.kind === "desktop" && host.focusSession ? () => void host.focusSession?.(session) : undefined) : conversation?.live && host.goToConversation ? () => void host.goToConversation?.(conversation) : undefined;
  // Continue here…: its page's own Switch account…, CLI Apps first.
  const continueHere = () => {
    openPage();
    focusHandoverSoon(model.switchSource, { cliFirst: true });
  };
  return (
    <DialogOverlay onMouseDown={(event) => event.target === event.currentTarget && close()} data-testid="quick-reply-backdrop">
      <DialogFrame
        // eslint-disable-next-line jsx-a11y/prefer-tag-over-role -- the one dialog frame (DLG-1) is a div inside its overlay; a native <dialog> would leave the frame's sticky parts and focus trap
        role="dialog"
        aria-modal="true"
        aria-labelledby="quick-reply-title"
        size="M"
        className="rounded-xl border border-hairline bg-surface shadow-card outline-none"
        headerClassName="flex items-start gap-3 px-5 py-4"
        data-testid="quick-reply"
        data-session={target.id}
        header={
          <>
            <div className="min-w-0 flex-1">
              <h2 id="quick-reply-title" className="truncate text-section font-semibold text-ink">
                {target.title}
              </h2>
              <p className="mt-0.5 truncate text-meta text-ink-2" data-testid="quick-reply-app">
                {app.name}
              </p>
            </div>
            <button type="button" onClick={close} aria-label="Close" title="Close (Esc)" className="-mr-1 rounded-lg px-2 py-1 text-section leading-none text-muted hover:bg-surface-2 hover:text-ink">
              ×
            </button>
          </>
        }
        bodyClassName="flex flex-col gap-3 px-5 pt-1 pb-4"
        footerClassName="flex flex-wrap items-center justify-end gap-2 px-5 py-3"
        footer={
          <>
            <Button variant="ghost" onClick={close} aria-keyshortcuts="Escape" data-testid="quick-reply-close">
              Close
            </Button>
            <Button variant="secondary" onClick={openPage} data-testid="quick-reply-open">
              Open its page
            </Button>
          </>
        }
      >
        {target.asks && (
          <p className="text-body text-ink" data-testid="quick-reply-asks">
            It asks: “{target.asks}”
          </p>
        )}
        <ReplyArea sessionId={model.sessionId} model={model} speaker={speakerName(model.tool)} stateKey={`${model.live}:${model.state.working}:${model.state.asks}:${model.state.words}`} onGoTo={goTo} onContinue={continueHere} onSent={close} focusOnOpen />
      </DialogFrame>
    </DialogOverlay>
  );
}

const EMPTY: SessionModel = {
  tool: "",
  profileId: "",
  profileLabel: "",
  conversationId: null,
  sessionId: null,
  switchSource: "",
  live: false,
  state: { words: "", tone: "neutral", asks: false, working: false, since: null },
  places: [],
  viewedMs: null,
  cwd: null,
  model: null,
};
