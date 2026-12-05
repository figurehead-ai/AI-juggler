/**
 * 0.5.5 J20 — a preview's (and a test seam's) page of a list it holds
 * whole, paged as the backend pages it: from the request's cursor (the
 * next row's place, `<prefix><index>`), `size` rows unless asked, at
 * most 200.
 */
import type { Page } from "../types/generated/Page";
import type { PageRequest } from "../types/generated/PageRequest";

export function previewPage<T>(rows: readonly T[], page: PageRequest | null, prefix: string, size = 50): Page<T> {
  const from = page?.cursor ? Number(page.cursor.slice(prefix.length)) : 0;
  const limit = Math.min(Math.max(page?.limit ?? size, 1), 200);
  return { items: rows.slice(from, from + limit), next_cursor: rows.length > from + limit ? `${prefix}${from + limit}` : null, total: rows.length };
}
