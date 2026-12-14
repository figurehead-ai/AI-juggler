/**
 * A Bot row with only what names it: every fact about it unknown. For a
 * row built on the screen's side (a memory's subject, a preview's rows),
 * so each fills in only what it knows.
 */
import type { BotRowInfo } from "../types/generated/BotRowInfo";

export function blankRow({ kind, id, title }: Pick<BotRowInfo, "kind" | "id" | "title">): BotRowInfo {
  return {
    kind,
    id,
    title,
    name_hidden: false,
    state: null,
    at_ms: null,
    started_ms: null,
    provider: null,
    app_id: null,
    app_label: null,
    desktop: false,
    project: null,
    project_id: null,
    pool: null,
    pool_id: null,
    holder: null,
    files_changed: null,
    branch: null,
    used_percent: null,
    window: null,
    resets_at_ms: null,
    blocked_by: null,
    quote: null,
    then_state: null,
    gone: false,
  };
}
