import type { BotRef } from "../types/generated/BotRef";
import type { BotScope } from "../types/generated/BotScope";
import type { RefKind } from "../types/generated/RefKind";

export type { BotRef, RefKind };

/** ADR-0040 §7: the scope chip rides as a reference too (by kind and id,
 * never its words in the question); the backend reads either for one
 * release. */
export function scopeRefs(scope: BotScope | null): BotRef[] {
  return scope ? [scopeRef(scope)] : [];
}

/** A door's scope ("Ask Bot about this" on a page) as a chip. */
export function scopeRef(scope: BotScope): BotRef {
  return { kind: scope.kind, id: scope.id, name: scope.name, at: 0 };
}

/** The most chips one question carries (the backend's `REFS_MAX`). */
export const REFS_MAX = 5;

/** What each kind of chip is called, before its name. */
export const REF_NOUN: Record<RefKind, string> = {
  feed_item: "Post",
  session: "Session",
  task: "Task",
  account: "Account",
  project: "Project",
  pool: "Pool",
  app: "App",
  memory: "Memory",
};

/** A chip's accessible name: "Post: Login refactor finished". */
export function refLabel(ref: Pick<BotRef, "kind" | "name">): string {
  return `${REF_NOUN[ref.kind]}: ${ref.name}`;
}

/** A chip's identity: its kind and id (never its words). */
export function refKey(ref: Pick<BotRef, "kind" | "id">): string {
  return `${ref.kind}:${ref.id}`;
}
