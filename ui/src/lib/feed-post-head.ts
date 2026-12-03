/**
 * 0.5.5 (D-169, the approved mock `feed-x-reports-055/1-home-feed`) — an
 * X-style post's head: "name · app · project · time", the session's name
 * first (bold, it opens the session), the App and project muted, the time
 * faint. The name is the session's (or conversation's) when the post is
 * one session's and its story leads with it:
 *
 * - a turn's lead said the title (the stand-up's meta title, AJ-E3705
 *   Part B), or
 * - its words start with the session's name ("<name>: rewrote the
 *   parser…", "<name> stopped: hit its limit…", "<name> was busy until
 *   9:40"): the name moves to the head and the words start at what was
 *   done ("Rewrote the parser…"), so no title is said twice.
 *
 * Every other post keeps its words whole and its author (the App, or AI
 * Juggler) as the name: a rollup, a pull request, commits, a switch, a
 * story whose name sits mid-sentence ("This morning, 3 turns on
 * <name>…"). The words themselves are the stories' (`feed-story`,
 * `feed-standup`); this only moves a session's leading name.
 */
import type { StoryPart } from "./feed-story";

/** A post's head name and the words left under it. */
export interface PostHead {
  /** The thing's name for the head; `null`: the author's. */
  name: string | null;
  parts: StoryPart[];
}

const upperFirst = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

/** The head of a post whose story is `parts`; `session`, whether the post
 * is one session's or conversation's; `meta`, the title a turn's lead
 * already said. */
export function postHead(parts: readonly StoryPart[], meta: string | null, session: boolean): PostHead {
  if (!session) return { name: null, parts: [...parts] };
  if (meta) return { name: meta, parts: [...parts] };
  const [first, next, ...rest] = parts;
  if (!first || first.chip !== "subject" || first.text === "" || !next || next.chip) return { name: null, parts: [...parts] };
  // "<name>: rewrote …" or "<name> stopped: …": the words after it, as a sentence.
  const after = next.text.startsWith(": ") ? next.text.slice(2) : next.text.startsWith(" ") ? next.text.slice(1) : null;
  if (after === null || after.trim() === "") return { name: null, parts: [...parts] };
  return { name: first.text, parts: [{ ...next, text: upperFirst(after) }, ...rest] };
}
