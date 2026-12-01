/**
 * AJ-E3706 — what agents shipped, in the feed's words, from the facts the
 * read model keeps (`features/feed/shipped.rs`, the adapters' one parser):
 *
 * - a turn's post: "Opened PR #142 “Add the export button” in web-app;
 *   committed a1b2c3d “Fix the login race”" (its own commands, so its own);
 * - a pull request's card: "Claude app opened PR #142 in web-app", then
 *   "PR #142 in web-app is merged" (a state the app's record or the
 *   user's own look-up showed, said as seen: never as a merge time);
 * - a folder's commits at a session's end: "3 new commits on feat/export
 *   while [api] ran" (the folder's git can't say who made them: never
 *   "it committed");
 * - a task's closing note, quoted.
 *
 * "PR" is the deploy list's word on screen; its accessible name and
 * tooltip spell it out ("pull request #142").
 */
import { gapSentence } from "./feed-gap-words";
import type { FeedItemInfo } from "./ipc/feed";
import type { FeedPrInfo } from "../types/generated/FeedPrInfo";
import type { FeedShippedInfo } from "../types/generated/FeedShippedInfo";

/** A part of a story (the shape `feed-story`'s parts have). */
interface Part {
  text: string;
  chip?: "subject";
  strong?: boolean;
}

/** A repository's short name: its last part ("acme/web-app" → "web-app"). */
function repoName(repo: string): string {
  return repo.split("/").filter(Boolean).pop() ?? repo;
}

/** A pull request on screen: "PR #142". */
function prWord(pr: Pick<FeedPrInfo, "number">): string {
  return `PR #${pr.number}`;
}

/** A pull request spoken (its accessible name, its tooltip). */
function prSpoken(pr: Pick<FeedPrInfo, "number" | "repo">): string {
  return `pull request #${pr.number} in ${repoName(pr.repo)}`;
}

function quoted(text: string | null | undefined): string {
  return text ? ` “${text}”` : "";
}

/** What a turn shipped, as one clause after its lead ("opened PR #142
 * “Add the export button” in web-app, and committed a1b2c3d “Fix the
 * login race”"); `null` when it shipped nothing that was read. */
export function shippedClause(shipped: FeedShippedInfo | null | undefined): string | null {
  if (!shipped) return null;
  const parts: string[] = [];
  for (const pr of shipped.prs) parts.push(`opened ${prWord(pr)}${quoted(pr.title)} in ${repoName(pr.repo)}`);
  const count = shipped.commits.length + shipped.commits_more;
  const last = shipped.commits[shipped.commits.length - 1];
  if (count === 1 && last) parts.push(`${last.amended ? "amended" : "committed"} ${last.sha}${quoted(last.subject)}`);
  else if (count > 1 && last) parts.push(`committed ${count} times${last.branch ? ` on ${last.branch}` : ""}, the last ${last.sha}${quoted(last.subject)}`);
  return parts.length > 0 ? parts.join(", and ") : null;
}

/** A pull request card's state words. */
function stateWords(pr: FeedPrInfo): string {
  switch (pr.state) {
    case "merged":
      return " is merged";
    case "closed":
      return " is closed without a merge";
    default:
      return " is open";
  }
}

/** Whether a later state on the card (its follow-ups) settled the pull
 * request: merged, or closed without a merge. */
function settledLater(later: readonly FeedItemInfo[]): boolean {
  return later.some((one) => one.kind === "pr" && (one.facts.pr?.state === "merged" || one.facts.pr?.state === "closed"));
}

/** A `pr` item's story: who opened it, or the state it was seen in. The
 * opening card's Auto-fix sentence reads in the past once a later state
 * on its card (`later`, its follow-ups) says it merged or closed: the
 * app no longer watches a settled pull request's checks. */
export function prStory(item: FeedItemInfo, who: string, later: readonly FeedItemInfo[] = []): Part[] {
  const pr = item.facts.pr;
  if (!pr) return [{ text: item.facts.line ?? "A pull request changed." }];
  const chip: Part = { text: item.subject || prWord(pr), chip: "subject" };
  const where = ` in ${repoName(pr.repo)}`;
  if (!pr.state) {
    const watched = !pr.auto_fix ? "" : settledLater(later) ? " The Claude app watched its checks (Auto-fix)." : " The Claude app is watching its checks (Auto-fix).";
    return [{ text: `${who} opened ` }, chip, { text: `${quoted(pr.title)}${where}.${watched}` }];
  }
  return [chip, { text: `${where}${stateWords(pr)}.` }];
}

/** A `commits` item's story: the folder's commits while the session ran,
 * never said to be the agent's. */
export function commitsStory(item: FeedItemInfo): Part[] {
  const commits = item.facts.commits;
  if (!commits) return [{ text: item.facts.line ?? "New commits." }];
  const what = `${commits.count === 1 ? "new commit" : "new commits"}${commits.branch ? ` on ${commits.branch}` : ""}`;
  const head: Part[] = [{ text: String(commits.count), strong: true }, { text: ` ${what}` }];
  if (!item.subject) return [...head, { text: `${item.facts.project ? ` in ${item.facts.project}` : ""} while it ran.` }];
  return [...head, { text: " while " }, { text: item.subject, chip: "subject" }, { text: " ran." }];
}

/** A shipped item's short sentence (a rollup's, the digest's list);
 * `null` for another kind. */
function shippedSentence(item: FeedItemInfo): { text: string; strong?: boolean }[] | null {
  const pr = item.facts.pr;
  if (item.kind === "pr" && pr) return pr.state ? [{ text: prWord(pr), strong: true }, { text: ` in ${repoName(pr.repo)}${stateWords(pr)}` }] : [{ text: "opened " }, { text: prWord(pr), strong: true }, { text: ` in ${repoName(pr.repo)}` }];
  const commits = item.facts.commits;
  if (item.kind === "commits" && commits) return [{ text: String(commits.count), strong: true }, { text: ` ${commits.count === 1 ? "new commit" : "new commits"}${commits.branch ? ` on ${commits.branch}` : ""}` }];
  return null;
}

/** A rollup of `commits` items: the folder's commits while its sessions
 * ran, summed ("12 new commits on feat/export while 3 sessions ran in
 * web-app"), never said to be an agent's; without every count, no sum
 * ("new commits while 3 sessions ran"). */
export function commitsRollup(sessions: string, where: string, heads: readonly FeedItemInfo[]): { text: string; strong?: boolean }[] {
  const counts = heads.map((one) => one.facts.commits?.count);
  const tail = [{ text: " while " }, { text: sessions, strong: true }, { text: ` ran${where}` }];
  if (counts.some((one) => one === undefined)) return [{ text: "new commits" }, ...tail];
  const total = counts.reduce<number>((sum, one) => sum + (one ?? 0), 0);
  const branches = new Set(heads.map((one) => one.facts.commits?.branch ?? null));
  const [branch] = branches;
  const on = branches.size === 1 && branch ? ` on ${branch}` : "";
  return [{ text: `${total} ${total === 1 ? "new commit" : "new commits"}`, strong: true }, { text: on }, ...tail];
}

/** The sentence of a kind told from its own facts (`feed-words`): the
 * journal gaps' (AJ-E3704) or what shipped; `null` for the rest. */
export function factSentence(item: FeedItemInfo): { text: string; strong?: boolean }[] | null {
  return gapSentence(item) ?? shippedSentence(item);
}

/** A `pr` card's link: its own `https` page, spelled out for the ear. */
export function prLink(item: FeedItemInfo): { url: string; label: string; spoken: string } | null {
  const pr = item.facts.pr;
  if (item.kind !== "pr" || !pr || !pr.url.startsWith("https://")) return null;
  return { url: pr.url, label: prWord(pr), spoken: `Open ${prSpoken(pr)} on ${pr.host}` };
}

/** A pull request's state as a look-up found it ("Merged", "Open"). */
export function lookedUpWords(pr: FeedPrInfo): string {
  switch (pr.state) {
    case "merged":
      return "Merged";
    case "closed":
      return "Closed without a merge";
    case "open":
      return "Still open";
    default:
      return "State unknown";
  }
}

/** A task's closing note, quoted beside its story (G5): its agent's own
 * words; none when it left none. */
export function noteOf(item: FeedItemInfo): { kind: "quote"; text: string; who: string } | null {
  const note = item.facts.note?.trim();
  if (!note || !item.kind.startsWith("task_")) return null;
  return { kind: "quote", text: note, who: `${item.author.name ?? "The agent"}'s note` };
}
