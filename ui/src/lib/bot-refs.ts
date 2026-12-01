import type { BotRef } from "../types/generated/BotRef";
import type { BotScope } from "../types/generated/BotScope";

/** ADR-0040 §7: the scope chip rides as a reference too (by kind and id,
 * never its words in the question); the backend reads either for one
 * release. */
export function scopeRefs(scope: BotScope | null): BotRef[] {
  return scope ? [{ kind: scope.kind, id: scope.id, name: scope.name, at: 0 }] : [];
}
