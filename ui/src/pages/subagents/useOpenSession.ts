/**
 * A session's own page from its row in a tree, by its own ids; one this
 * computer's list of conversations doesn't hold yet says so.
 */
import { useCallback } from "react";
import { useActionHost } from "../../components/ItemMenu";
import { showToast } from "../../components/Toast";
import { useConversations } from "../../lib/conversations";
import type { StartedSessionInfo } from "../../types/generated/StartedSessionInfo";

export function useOpenSession(): (session: StartedSessionInfo) => void {
  const host = useActionHost();
  const { all } = useConversations();
  return useCallback(
    (session: StartedSessionInfo) => {
      const found = all.find((c) => c.tool === session.tool && c.id === session.conversation_id && (session.account_id === null || c.account_id === session.account_id));
      if (found && host.openConversation) host.openConversation(found);
      else if (session.account_id !== null && host.openConversationById) host.openConversationById(session.account_id, session.conversation_id, null);
      else showToast({ id: "open-session", message: `${session.title || "This session"} isn't in this computer's list of conversations yet` });
    },
    [all, host],
  );
}
