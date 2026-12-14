/**
 * The feed's own posts, each drawn by its own component instead of the
 * card: AJ-E3712's agent digest (a line per session) and ADR-0042's Bot
 * report (J23's three rows, or its gap line). `null` for any other item.
 */
import type { JSX } from "react";
import { HomeFeedDigest } from "./HomeFeedDigest";
import { HomeFeedReport } from "./HomeFeedReport";
import { feedWhen } from "../lib/feed-words";
import { openApp } from "../lib/apps";
import { needWord } from "../lib/rail-items";
import type { CardActions } from "./HomeFeedCard";
import type { FeedItemInfo } from "../lib/ipc/feed";

export function ownPost(item: FeedItemInfo, actions: CardActions, now: number, pos?: number, rowKey?: string): JSX.Element | null {
  const opening = (sessionId: string): FeedItemInfo => ({ ...item, target: { ...item.target, session_id: sessionId } });
  if (item.kind === "bot_report" && item.report) {
    // A briefing's group heading opens its project's page, or its App's.
    const openCite = (cite: { kind: string; id: string }) => {
      if (cite.kind === "app") return openApp(cite.id);
      if (cite.kind === "project") return void actions.open({ ...item, target: { ...item.target, session_id: null, project_id: cite.id } });
      return void actions.open(cite.kind === "session" ? opening(cite.id) : item);
    };
    return <HomeFeedReport item={item} report={item.report} when={feedWhen(item.at_ms, now)} now={now} pos={pos} rowKey={rowKey} onOpen={openCite} onAll={() => actions.showAll?.()} />;
  }
  if (item.kind === "agent_digest" && item.digest) {
    const live = (sessionId: string) => {
      const row = actions.sessionOf?.(sessionId);
      return row ? { name: row.title, state: needWord(row) } : null;
    };
    return <HomeFeedDigest item={item} digest={item.digest} when={feedWhen(item.at_ms, now)} pos={pos} rowKey={rowKey} live={live} onOpen={(sessionId) => void actions.open(opening(sessionId))} />;
  }
  return null;
}
