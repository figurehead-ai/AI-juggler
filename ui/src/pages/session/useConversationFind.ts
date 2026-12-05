/**
 * AJ-E3402 — find in a conversation (⌘F): the whole conversation is
 * searched on the backend (`conversations_find`, newest first, a bounded
 * read at a time, asked again from where it stopped), not only the turns
 * loaded; going to a match reads the turns around it through the
 * conversation store (0.5.5 J20: a page at a time, the pages furthest
 * from it let go, never every page read), draws its turn, opens a fold
 * that holds it, marks it and scrolls it to the middle. Matches are numbered newest
 * first: Enter goes to the next older one, Shift+Enter back.
 *
 * ⌘F reaches the conversation whose card holds the focus, else the only
 * one on screen; never a terminal's (its own find), never under a sheet.
 */
import { useCallback, useEffect, useMemo, useRef, useState, type RefObject } from "react";
import { conversationsFind, type FindHitInfo } from "../../lib/ipc/conversations";
import { reach, stateOf } from "../../lib/conversation-store";
import { outsideKept, type FeedState } from "../../lib/conversation-feed-state";
import { matchesIn, needleOf, paint, revealIn, scrollToMatch, unpaint } from "./find-text";

/** How much of the transcript is read before "Search further back". */
const AUTO_BYTES = 256 * 1024 * 1024;
/** Typing settles this long before a find starts. */
const SETTLE_MS = 150;

type Phase = "idle" | "finding" | "done" | "more" | "failed";
type Occurrence = { offset: number; k: number };

/** Matches, newest first: a line's later mentions before its earlier. */
export function occurrencesOf(hits: FindHitInfo[]): Occurrence[] {
  return hits.flatMap((hit) => Array.from({ length: hit.count }, (_, n) => ({ offset: hit.offset, k: hit.count - 1 - n })));
}

/** The words beside the field: "3 of 12", "No matches", "Finding…". */
export function findWords(query: string, phase: Phase, index: number, total: number): string {
  if (!query.trim()) return "";
  if (phase === "failed") return "Couldn't search just now.";
  if (total === 0) return phase === "finding" ? "Finding…" : "No matches";
  const more = phase === "finding" || phase === "more" ? " so far" : "";
  return `${Math.max(index, 0) + 1} of ${total}${more}`;
}

/** A turn's row by its id. */
const turnSelector = (id: string) => `[data-turn-id="${id.replace(/["\\]/g, "\\$&")}"]`;

const nextFrame = () => new Promise<void>((resolve) => (typeof requestAnimationFrame === "function" ? requestAnimationFrame(() => resolve()) : setTimeout(resolve, 0)));

type Finder = { card: () => HTMLElement | null; open: () => void };
const finders = new Set<Finder>();

function onKey(event: KeyboardEvent): void {
  if (event.defaultPrevented || !(event.metaKey || event.ctrlKey) || event.shiftKey || event.altKey || event.key.toLowerCase() !== "f") return;
  const active = document.activeElement;
  if (active?.closest('[data-testid="terminal"], .xterm') || document.querySelector('[aria-modal="true"]')) return;
  const all = [...finders];
  const shown = all.filter((finder) => (finder.card()?.getClientRects().length ?? 0) > 0);
  const target = all.find((finder) => active && finder.card()?.contains(active)) ?? (all.length === 1 ? all[0] : shown.length === 1 ? shown[0] : undefined);
  if (!target) return;
  event.preventDefault();
  target.open();
}

export type ConversationFind = {
  open: boolean;
  openBar: () => void;
  close: () => void;
  query: string;
  setQuery: (query: string) => void;
  words: string;
  /** Reading earlier turns to reach a match. */
  paging: boolean;
  /** Past what one find reads: "Search further back". */
  more: boolean;
  searchFurther: () => void;
  older: () => void;
  newer: () => void;
};

export function useConversationFind({
  feedKey,
  chat,
  card,
  scroller,
  enabled,
  reveal,
}: {
  /** The conversation store's key for these turns. */
  feedKey: string | null;
  chat: FeedState;
  /** The card ⌘F belongs to, and where the turns are. */
  card: RefObject<HTMLElement | null>;
  /** What scrolls the turns. */
  scroller: RefObject<HTMLElement | null>;
  /** Something to search (shown turns of a followed read). */
  enabled: boolean;
  /** J20: draws a turn by its id (the list mounts only the turns in view). */
  reveal?: RefObject<((id: string) => void) | null>;
}): ConversationFind {
  const [open, setOpen] = useState(false);
  const [query, setQueryState] = useState("");
  const [hits, setHits] = useState<FindHitInfo[]>([]);
  const [phase, setPhase] = useState<Phase>("idle");
  const [further, setFurther] = useState<number | null>(null);
  const [index, setIndex] = useState(-1);
  const [paging, setPaging] = useState(false);
  const shown = open && enabled;
  const run = useRef(0);
  const going = useRef(0);
  const shownAt = useRef<string | null>(null);
  const chatRef = useRef(chat);
  useEffect(() => {
    chatRef.current = chat;
  });
  const occurrences = useMemo(() => occurrencesOf(hits), [hits]);

  const search = useCallback(async (text: string, from: number | null, kept: FindHitInfo[]) => {
    const mine = ++run.current;
    if (!needleOf(text)) {
      setHits([]);
      setPhase("idle");
      setIndex(-1);
      unpaint();
      return;
    }
    setPhase("finding");
    let found = kept;
    let before = from;
    let read = 0;
    for (;;) {
      const now = chatRef.current;
      if (now.subscription === null) return setPhase("failed");
      let page;
      try {
        page = await conversationsFind({ subscription: now.subscription, generation: now.generation }, text, before);
      } catch {
        if (mine === run.current) setPhase("failed");
        return;
      }
      if (mine !== run.current) return;
      if (page.state !== "shown") return setPhase(page.state === "off" ? "idle" : "failed");
      const known = new Set(found.map((hit) => hit.offset));
      const fresh = page.hits.filter((hit) => !known.has(hit.offset));
      if (fresh.length > 0) {
        const first = found.length === 0;
        found = [...found, ...fresh].sort((a, b) => b.offset - a.offset);
        setHits(found);
        if (first) setIndex(0);
      }
      read += page.read;
      before = page.further;
      setFurther(before);
      if (before === null) return setPhase("done");
      if (read >= AUTO_BYTES) return setPhase("more");
    }
  }, []);

  // A find starts once typing settles.
  useEffect(() => {
    if (!shown) return undefined;
    const timer = setTimeout(() => {
      setHits([]);
      setIndex(-1);
      shownAt.current = null;
      void search(query, null, []);
    }, SETTLE_MS);
    return () => clearTimeout(timer);
  }, [shown, query, search]);

  // Going to the current match: its turn paged in, a fold that holds it
  // opened, every match in the turns with hits marked, it in the middle.
  useEffect(() => {
    const target = occurrences[index];
    const needle = needleOf(query);
    if (!shown || !target || !needle || !feedKey) return;
    const mine = ++going.current;
    void (async () => {
      if (outsideKept(stateOf(feedKey), target.offset)) {
        setPaging(true);
        await reach(feedKey, target.offset, () => mine === going.current);
        if (mine !== going.current) return;
      }
      setPaging(false);
      await nextFrame();
      if (mine !== going.current) return;
      const now = stateOf(feedKey);
      const turns = [...now.turns, ...now.tail];
      let at = -1;
      turns.forEach((one, n) => {
        if (one.offset <= target.offset) at = n;
      });
      const turn = turns[at];
      const root = card.current;
      if (!turn || !root) return;
      const nextStart = turns[at + 1]?.offset ?? Number.POSITIVE_INFINITY;
      // J20: its turn drawn first (only the turns in view are mounted).
      if (!root.querySelector(turnSelector(turn.id)) && reveal?.current) {
        reveal.current(turn.id);
        await nextFrame();
        await nextFrame();
        if (mine !== going.current) return;
      }
      const element = root.querySelector(turnSelector(turn.id));
      if (!element) return;
      const inTurn = hits.filter((hit) => hit.offset >= turn.offset && hit.offset < nextStart);
      const nth = inTurn.filter((hit) => hit.offset < target.offset).reduce((sum, hit) => sum + hit.count, 0) + target.k;
      // Fewer on screen than the turn holds: a closed fold holds some
      // (before this one, perhaps), so it is opened and they line up.
      const held = inTurn.reduce((sum, hit) => sum + hit.count, 0);
      let ranges = matchesIn(element, needle);
      if (ranges.length < held && revealIn(element)) {
        await nextFrame();
        await nextFrame();
        if (mine !== going.current) return;
        ranges = matchesIn(element, needle);
      }
      const current = ranges[Math.min(nth, ranges.length - 1)] ?? null;
      const holds = (n: number) => hits.some((hit) => hit.offset >= turns[n]!.offset && hit.offset < (turns[n + 1]?.offset ?? Number.POSITIVE_INFINITY));
      const all = turns
        .filter((_, n) => n !== at && holds(n))
        .flatMap((one) => {
          const other = root.querySelector(turnSelector(one.id));
          return other ? matchesIn(other, needle) : [];
        });
      paint([...all, ...ranges], current);
      for (const marked of root.querySelectorAll("[data-find-current]")) marked.removeAttribute("data-find-current");
      element.setAttribute("data-find-current", "true");
      // Scrolled to once: more hits read behind it only repaint.
      const where = `${target.offset}:${target.k}`;
      if (scroller.current && shownAt.current !== where) scrollToMatch(scroller.current, current ?? element);
      shownAt.current = where;
    })();
  }, [shown, index, occurrences, hits, query, feedKey, card, scroller, reveal]);

  // Said at once as it's typed: what is shown is no longer this query's.
  const setQuery = (next: string) => {
    run.current += 1;
    setQueryState(next);
    setPhase(needleOf(next) ? "finding" : "idle");
  };

  const close = () => {
    run.current += 1;
    going.current += 1;
    setOpen(false);
    setQueryState("");
    setHits([]);
    setIndex(-1);
    setPhase("idle");
    setPaging(false);
    unpaint();
    for (const marked of card.current?.querySelectorAll("[data-find-current]") ?? []) marked.removeAttribute("data-find-current");
    scroller.current?.focus({ preventScroll: true });
  };

  const openBar = () => {
    if (enabled) setOpen(true);
  };

  // ⌘F: registered while there is something to search.
  useEffect(() => {
    if (!enabled) return undefined;
    const finder: Finder = { card: () => card.current, open: () => setOpen(true) };
    if (finders.size === 0) window.addEventListener("keydown", onKey);
    finders.add(finder);
    return () => {
      finders.delete(finder);
      if (finders.size === 0) window.removeEventListener("keydown", onKey);
    };
  }, [enabled, card]);

  // Nothing to search any more (Last messages off, the read gone): the
  // bar is gone, and so are its marks.
  useEffect(() => (shown ? () => unpaint() : undefined), [shown]);

  const total = occurrences.length;
  const step = (by: number) => {
    if (total === 0) return;
    setIndex((now) => (now + by + total) % total);
  };
  return {
    open: shown,
    openBar,
    close,
    query,
    setQuery,
    words: findWords(query, phase, index, total),
    paging,
    more: phase === "more",
    searchFurther: () => void search(query, further, hits),
    older: () => step(1),
    newer: () => step(-1),
  };
}
