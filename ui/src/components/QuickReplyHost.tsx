import type { JSX } from "react";

import type { InstanceInfo } from "../types/generated/InstanceInfo";
import { lazyNamed } from "../lib/lazy";
import { useQuickReply } from "../lib/quick-reply";

// The sheet (and the composer in it) loads the first time it opens (lib/lazy).
const QuickReplySheet = lazyNamed(() => import("./QuickReplySheet"), "QuickReplySheet");

/** AJ-E3405: where the quick-reply sheet opens, over any screen
 * (`openQuickReply`): from a Needs you item's primary or a notification
 * for a session waiting on the user. */
export function QuickReplyHost({ sessions, onOpenSession }: { sessions: readonly InstanceInfo[]; onOpenSession: (id: string) => void }): JSX.Element | null {
  const target = useQuickReply();
  if (!target) return null;
  return <QuickReplySheet key={`${target.kind}:${target.id}`} target={target} sessions={sessions} onOpenSession={onOpenSession} />;
}
