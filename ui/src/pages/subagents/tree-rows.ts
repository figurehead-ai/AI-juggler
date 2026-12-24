/**
 * The tree's rows as the keys walk them (`SubagentTree`): the backend's
 * rows with a depth and a parent each, the session itself put first.
 */
import type { SubagentRowInfo } from "../../lib/ipc/subagents";
import type { TreeRowLike } from "../../lib/tree-grid";
import type { StateLook } from "./words";

/** The session the tree is rooted at, as its page says it is. */
export type RootRow = { look: StateLook; works: boolean };

export type Row = Omit<SubagentRowInfo, "row"> & TreeRowLike & { row: string; root?: RootRow };

const ROOT: Omit<Row, "root" | "has_children"> = { key: "root", row: "root", section: null, agent: null, session: null, guides: [], last: false, context: false, open: null, by: null, depth: 0, parent_key: null };

/** The rows as a tree the keys walk: the root, its headings, a day under
 * Finished, a row under what started it (or its heading). */
export function treeRows(rows: readonly SubagentRowInfo[], folded: ReadonlySet<string>, root: RootRow | null = null): Row[] {
  const out: Row[] = [];
  if (root) out.push({ ...ROOT, root, has_children: false });
  const base = root ? 1 : 0;
  let heading: { key: string; depth: number } = { key: "root", depth: 0 };
  let finished: string | null = null;
  // The last row at each level: a row hangs from the one a level up.
  let above: string[] = [];
  let hideBelow: number | null = null;
  rows.forEach((row, index) => {
    if (row.section) {
      const day = row.section.what === "day";
      const depth = base + (day ? 1 : 0);
      if (row.section.what === "finished") finished = row.key;
      heading = { key: row.key, depth };
      above = [];
      hideBelow = null;
      // Only a day folds: what works now is never put away.
      out.push({ ...row, depth, parent_key: day ? finished : root ? "root" : null, has_children: day });
      return;
    }
    const depth = heading.depth + 1 + row.guides.length;
    if (hideBelow !== null) {
      if (depth > hideBelow) return;
      hideBelow = null;
    }
    const next = rows[index + 1];
    const nested = !!next && !next.section && next.guides.length > row.guides.length;
    const parent = row.guides.length === 0 ? heading.key : (above[row.guides.length - 1] ?? heading.key);
    above = [...above.slice(0, row.guides.length), row.key];
    out.push({ ...row, depth, parent_key: parent, has_children: nested || row.open === false });
    if (nested && folded.has(row.key)) hideBelow = depth;
  });
  return out;
}

/** What the query names a started session by, wherever its row is drawn. */
export function foldKey(row: Row): string {
  return row.session ? `s:${row.session.conversation_id}` : row.key;
}

/** Whether a row has rows under it in this list. */
export function hasNested(rows: readonly SubagentRowInfo[], key: string): boolean {
  const at = rows.findIndex((row) => row.key === key);
  const next = rows[at + 1];
  return at >= 0 && !!next && !next.section && next.guides.length > rows[at]!.guides.length;
}
