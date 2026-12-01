/**
 * AJ-E3402 — find in a conversation, on the page: the words a turn shows
 * (its `data-find` parts: your words, the agent's markdown, a step's
 * line, a thought; never a button's or a label's words, `data-find-skip`),
 * matched as the backend matches them
 * (`juggler_adapters::conversation_find`): the case folded a character at
 * a time, runs of whitespace as one space (a new block or line is a
 * space), within one part, never across two. A match is a DOM `Range`,
 * marked with the CSS Custom Highlight API where the webview has it
 * (nothing in the turn's elements changes), so React's tree is never
 * touched.
 */

/** Elements that start a new line of words. */
const BLOCKS = new Set(["P", "LI", "PRE", "DIV", "H1", "H2", "H3", "H4", "H5", "H6", "TD", "TH", "BLOCKQUOTE", "FIGURE", "UL", "OL", "TABLE", "TR", "SECTION"]);

/** The highlight names (styles.css draws them). */
const FIND_ALL = "aij-find";
const FIND_CURRENT = "aij-find-current";

/** One character, folded as the backend folds it (its first lower-case
 * character: one for one). */
function foldChar(ch: string): string {
  const lower = ch.toLowerCase();
  return lower.length === 0 ? ch : String.fromCodePoint(lower.codePointAt(0) ?? 0);
}

/** `query` folded: its characters, or null when it has no words. */
export function needleOf(query: string): string[] | null {
  const out: string[] = [];
  let space = false;
  for (const ch of query) {
    if (/\s/u.test(ch)) {
      space = out.length > 0;
      continue;
    }
    if (space) out.push(" ");
    space = false;
    out.push(foldChar(ch));
  }
  return out.length === 0 || out.length > 200 ? null : out;
}

type Mark = { node: Text; at: number; size: number };

function blockOf(node: Node, root: Element): Element {
  let element = node.parentElement;
  while (element && element !== root && !BLOCKS.has(element.tagName)) element = element.parentElement;
  return element ?? root;
}

/** A part's words, folded, each character with where it is. */
function partWords(part: Element): { chars: string[]; marks: Mark[] } {
  const chars: string[] = [];
  const marks: Mark[] = [];
  const doc = part.ownerDocument;
  const walker = doc.createTreeWalker(part, 0x1 | 0x4 /* elements, text */);
  let space = false;
  let block: Element | null = null;
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    if (node instanceof Element) {
      if (node.tagName === "BR") space = chars.length > 0;
      continue;
    }
    const parent = node.parentElement;
    if (!(node instanceof Text) || !parent || parent.closest("[data-find-skip]")) continue;
    const here = blockOf(node, part);
    if (block && here !== block) space = chars.length > 0;
    block = here;
    const text = node;
    let at = 0;
    for (const ch of text.data) {
      if (/\s/u.test(ch)) space = chars.length > 0;
      else {
        if (space) {
          chars.push(" ");
          marks.push({ node: text, at, size: 0 });
          space = false;
        }
        chars.push(foldChar(ch));
        marks.push({ node: text, at, size: ch.length });
      }
      at += ch.length;
    }
  }
  return { chars, marks };
}

/** Every match of `needle` in `turn`'s shown words, in reading order. */
export function matchesIn(turn: Element, needle: string[]): Range[] {
  const ranges: Range[] = [];
  const inner = [...turn.querySelectorAll("[data-find]")];
  const parts = turn.hasAttribute("data-find") ? [turn] : inner.filter((part) => !part.parentElement?.closest("[data-find]"));
  for (const part of parts) {
    const { chars, marks } = partWords(part);
    let at = 0;
    while (at + needle.length <= chars.length) {
      let same = true;
      for (let n = 0; n < needle.length && same; n += 1) same = chars[at + n] === needle[n];
      if (!same) {
        at += 1;
        continue;
      }
      const first = marks[at]!;
      const last = marks[at + needle.length - 1]!;
      const range = turn.ownerDocument.createRange();
      range.setStart(first.node, first.at);
      range.setEnd(last.node, last.at + last.size);
      ranges.push(range);
      at += needle.length;
    }
  }
  return ranges;
}

/** Opens the turn's closed folds (a run of work, thinking) so what they
 * hold is on screen; whether any was opened. */
export function revealIn(turn: Element): boolean {
  const closed = [...turn.querySelectorAll<HTMLElement>('[data-find-reveal][aria-expanded="false"]')];
  for (const button of closed) button.click();
  return closed.length > 0;
}

/** The webview's highlight registry, when it has one (WebKit does; a
 * test's DOM doesn't). */
function registry(): HighlightRegistry | null {
  return typeof CSS !== "undefined" && "highlights" in CSS && typeof Highlight !== "undefined" ? CSS.highlights : null;
}

/** Marks `all` and the current one (where the webview can). */
export function paint(all: Range[], current: Range | null): void {
  const marks = registry();
  if (!marks) return;
  marks.set(FIND_ALL, new Highlight(...all.filter((range) => range !== current)));
  if (current) marks.set(FIND_CURRENT, new Highlight(current));
  else marks.delete(FIND_CURRENT);
}

/** Takes every mark away. */
export function unpaint(): void {
  const marks = registry();
  marks?.delete(FIND_ALL);
  marks?.delete(FIND_CURRENT);
}

/** Scrolls `scroller` so `target` (a match, else its turn) sits in the
 * middle of it. */
export function scrollToMatch(scroller: HTMLElement, target: Range | Element): void {
  if (typeof target.getBoundingClientRect !== "function") return;
  const box = target.getBoundingClientRect();
  const view = scroller.getBoundingClientRect();
  if (box.height === 0 && box.width === 0 && "scrollIntoView" in target) {
    target.scrollIntoView?.({ block: "center" });
    return;
  }
  const middle = box.top - view.top + box.height / 2;
  scroller.scrollTop += middle - scroller.clientHeight / 2;
}
