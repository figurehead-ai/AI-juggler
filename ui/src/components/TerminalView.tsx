import { useCallback, useEffect, useId, useRef, useState } from "react";
import { FitAddon } from "@xterm/addon-fit";
import { loadGlyphRenderer, TERMINAL_FONTS } from "../lib/terminal-render";
import { TERMINAL_STYLE } from "../lib/terminal-theme";
import { SearchAddon } from "@xterm/addon-search";
import { WebLinksAddon } from "@xterm/addon-web-links";
import { Terminal } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { errorText, hasLiveBackend } from "../lib/bridge";
import { onTerminalExit, terminalResize, terminalWrite } from "../lib/ipc/terminal-io";
import { attachTerminal } from "../lib/terminal-attach";
import { sessionPrefsGet, sessionPrefsSet, SESSION_PREFS_DEFAULT, SESSION_PREFS_EVENT, SESSION_PREFS_RANGE, type SessionPrefsInfo } from "../lib/ipc/session-prefs";
import { followTerminalWindows, terminalOpenLink, terminalPopIn, terminalPopOut } from "../lib/ipc/terminal";
import { copyText, pathLinkProvider, terminalKey, type TerminalKey } from "../lib/terminalTools";
import { TerminalSearch } from "./TerminalSearch";
import { TerminalToolbar, type TerminalConnection } from "./TerminalToolbar";
import { TerminalFoot } from "./TerminalFoot";
import { Button } from "./primitives";
import { processGone } from "../lib/session-process";
import { blinkWhileUsed, followCaret, holdInput } from "../lib/terminal-caret";
import { usePageKeys } from "../lib/terminal-page-keys";
import { fitSize } from "../lib/terminal-fit";
import { Bone } from "./skeleton";

const SCROLLBACK_LINES = SESSION_PREFS_DEFAULT.terminal_scrollback_lines;

/** AJ-E1505: Settings › Sessions' font size and scrollback, applied to a
 * live terminal (xterm takes both without a restart); refits after. */
export function applyTerminalPrefs(
  term: { options: { fontSize?: number; scrollback?: number } },
  prefs: Pick<SessionPrefsInfo, "terminal_font_size" | "terminal_scrollback_lines">,
  refit?: () => void,
): void {
  if (term.options.fontSize !== prefs.terminal_font_size) term.options.fontSize = prefs.terminal_font_size;
  // 0.5.5 J20: never past the setting's maximum (10,000 lines), whatever
  // reached here (a value saved when the range went higher).
  const [fewest, most] = SESSION_PREFS_RANGE.terminal_scrollback_lines;
  const scrollback = Math.min(Math.max(prefs.terminal_scrollback_lines, fewest), most);
  if (term.options.scrollback !== scrollback) term.options.scrollback = scrollback;
  try {
    refit?.();
  } catch {
    /* a hidden panel refits when it shows */
  }
}

const TABBABLE =
  'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

/**
 * AJ-E804 (WCAG 2.1.2, no keyboard trap): Tab and Shift+Tab belong to the
 * shell — completion, and the agent's own mode cycling — so Ctrl+Tab /
 * Ctrl+Shift+Tab leave the terminal instead. Terminals send no sequence
 * for Ctrl+Tab, so no CLI loses a key. Moves focus to the next (or
 * previous) focusable element outside `host`.
 */
function leaveTerminal(host: HTMLElement, backwards: boolean) {
  const all = Array.from(document.querySelectorAll<HTMLElement>(TABBABLE)).filter(
    (el) => el.offsetParent !== null || el === document.activeElement,
  );
  const outside = all.filter((el) => !host.contains(el));
  const firstInside = all.findIndex((el) => host.contains(el));
  const before = all.slice(0, Math.max(0, firstInside)).filter((el) => !host.contains(el));
  const after = all.slice(firstInside).filter((el) => !host.contains(el));
  const target = backwards ? (before.at(-1) ?? outside.at(-1)) : (after[0] ?? outside[0]);
  target?.focus();
}

/**
 * One xterm instance bound to a backend PTY (M1-4), embedded in the panel
 * of whatever session/login selected it: replays the retained tail on
 * (re)mount, streams live output, sends keystrokes, resizes with its
 * container. Closing and reopening a panel loses nothing.
 *
 * SK-23 (the 0.4.7 persona runs): a running session's page opened on a
 * blank terminal under "Live": what was printed between reading the kept
 * output and listening was lost, and "Live" showed before the replay was
 * drawn. lib/terminal-attach joins them by place; until the replay is
 * drawn, its rows say it's being read.
 *
 * AJ-E1506: with the tools a terminal user expects — find, links and file
 * paths, copy, text size, jump to the bottom, a Live / Reconnecting /
 * Ended word, maximize, and its own window (`ownWindow` is that window's
 * view; the main window then says where it went).
 */

export function TerminalView({
  id,
  title,
  status,
  rule = null,
  ended = false,
  ownWindow = false,
}: {
  id: string;
  title: string;
  /** The session's status, when it is one: says whether the process ended. */
  status?: string;
  /** Its attention rule: a session at its limit may still be open. */
  rule?: string | null;
  /** A login terminal's own word that it ended. */
  ended?: boolean;
  ownWindow?: boolean;
}) {
  const hostRef = useRef<HTMLDivElement | null>(null);
  const termRef = useRef<Terminal | null>(null);
  /** Fits the rows to the host and tells the PTY the new size. */
  const refitRef = useRef<() => void>(() => {});
  const prefsRef = useRef<SessionPrefsInfo>(SESSION_PREFS_DEFAULT);
  const toolRef = useRef<(key: TerminalKey) => void>(() => {});
  const hintId = useId();
  const [search, setSearch] = useState<SearchAddon | null>(null);
  const [searchOpen, setSearchOpen] = useState(false);
  const [maximized, setMaximized] = useState(false);
  const [scrolledUp, setScrolledUp] = useState(false);
  const [attached, setAttached] = useState(!hasLiveBackend());
  // What it printed is being read: its rows say so, never a black pane.
  const [reading, setReading] = useState(hasLiveBackend());
  const [exited, setExited] = useState(false);
  const [poppedOut, setPoppedOut] = useState(false);
  const [note, setNote] = useState<string | null>(null);
  const [linkHint, setLinkHint] = useState<string | null>(null);
  const away = poppedOut && !ownWindow;
  const gone = ended || exited || processGone(status, rule);
  const connection: TerminalConnection = gone ? "ended" : attached ? "live" : "reconnecting";
  const goneRef = useRef(gone);

  const say = useCallback((words: string) => {
    setNote(words);
    window.setTimeout(() => setNote((current) => (current === words ? null : current)), 3000);
  }, []);

  useEffect(() => {
    const host = hostRef.current;
    if (!host || termRef.current) return;

    const term = new Terminal({
      scrollback: SCROLLBACK_LINES,
      cursorBlink: true,
      fontSize: SESSION_PREFS_DEFAULT.terminal_font_size,
      fontFamily: TERMINAL_FONTS,
      allowProposedApi: true,
      ...TERMINAL_STYLE,
    });
    const fit = new FitAddon();
    const finder = new SearchAddon();
    const openLink = (target: string) => void terminalOpenLink(id, target).catch((cause) => say(errorText(cause)));
    term.loadAddon(fit);
    term.loadAddon(finder);
    // Web addresses open on ⌘-click (Ctrl-click), as file paths do.
    term.loadAddon(new WebLinksAddon((event, uri) => (event.metaKey || event.ctrlKey) && openLink(uri), { hover: (_event, uri) => setLinkHint(uri), leave: () => setLinkHint(null) }));
    term.registerLinkProvider(pathLinkProvider(term, openLink, setLinkHint));
    term.open(host);
    loadGlyphRenderer(term, () => termRef.current === term);
    term.attachCustomKeyEventHandler((event) => {
      if (event.key === "Tab" && event.ctrlKey) {
        if (event.type === "keydown") {
          event.preventDefault();
          leaveTerminal(host, event.shiftKey);
        }
        return false;
      }
      const tool = terminalKey(event);
      if (tool) {
        if (event.type === "keydown") {
          event.preventDefault();
          event.stopPropagation();
          toolRef.current(tool);
        }
        return false;
      }
      return true;
    });
    const follow = () => setScrolledUp(term.buffer.active.viewportY < term.buffer.active.baseY);
    const scrolled = term.onScroll(follow);
    const written = term.onWriteParsed(follow);
    blinkWhileUsed(term); // its listeners and timer go with the terminal
    term.textarea?.setAttribute("aria-describedby", hintId);
    holdInput(term, goneRef.current);
    const caret = term.textarea ? followCaret(term.textarea, term, () => !goneRef.current && !document.querySelector('[aria-modal="true"]')) : null;
    termRef.current = term;
    setSearch(finder);
    // The design preview only (no backend, never the app): the tests
    // write output and time the search.
    if (!hasLiveBackend()) {
      const seams = window as unknown as { __AIJ_TERMINALS__?: Record<string, { term: Terminal; search: SearchAddon }> };
      seams.__AIJ_TERMINALS__ = { ...seams.__AIJ_TERMINALS__, [id]: { term, search: finder } };
    }

    let detach = () => {};
    if (hasLiveBackend()) {
      setAttached(false);
      setReading(true);
      // Reconnecting until what it printed is back and drawn, then Live;
      // one it can't reach yet is Reconnecting over its own rows.
      detach = attachTerminal(id, term, { replayed: () => (setReading(false), setAttached(true)), missed: () => setReading(false) });
      term.onData((data) => {
        void terminalWrite(id, data);
      });
    } else {
      term.write(
        [
          "\u001b[1;38;5;140m" + title + "\u001b[0m",
          "",
          "  ? Ask anything — this terminal is isolated to its app",
          "  and project.",
          "",
          "\u001b[38;5;245m(preview — run the app for a live terminal)\u001b[0m",
          "",
        ].join("\r\n"),
      );
    }

    // rc31: only a host shown with its real size is measured (terminal-fit.ts).
    const refit = () => {
      try {
        const dims = fitSize(host, () => fit.proposeDimensions());
        if (dims) {
          term.resize(dims.cols, dims.rows);
          if (hasLiveBackend()) void terminalResize(id, dims.cols, dims.rows);
        }
      } catch {
        /* mid-teardown resizes are harmless */
      }
    };
    refitRef.current = refit;
    const containerObserver = new ResizeObserver(() => (refit(), caret?.moved()));
    containerObserver.observe(host);
    // The 7b walk: a page that opened on another tab laid the terminal out
    // hidden, and Overview then showed it 14 columns wide until something
    // resized it. Coming into view refits it, on the next frame.
    const shownObserver =
      typeof IntersectionObserver === "undefined"
        ? null
        : new IntersectionObserver((entries) => {
            if (entries.some((entry) => entry.isIntersecting)) requestAnimationFrame(refit);
          });
    shownObserver?.observe(host);
    // Initial fit once the host is laid out; focus, unless the user has
    // moved on within this page (the terminal's code can arrive a moment
    // after the page opened).
    requestAnimationFrame(() => {
      try {
        refit();
        if (!goneRef.current && mayTakeFocus(host)) termRef.current?.focus();
      } catch {
        /* panel mid-animation */
      }
    });

    return () => {
      detach();
      caret?.dispose();
      containerObserver.disconnect();
      shownObserver?.disconnect();
      scrolled.dispose();
      written.dispose();
      term.dispose();
      termRef.current = null;
      setSearch(null);
    };
  }, [id, title, hintId, away, say]);

  // The session ended while its page is open: the field lets focus go.
  useEffect(() => { goneRef.current = gone; if (termRef.current) holdInput(termRef.current, gone); }, [gone]);

  // AJ-E1505: the saved prefs on open, and every change while open.
  useEffect(() => {
    let alive = true;
    const apply = (prefs: SessionPrefsInfo) => {
      prefsRef.current = prefs;
      // A− / A+ change the rows and columns: the PTY hears it, as on a resize.
      if (termRef.current) applyTerminalPrefs(termRef.current, prefs, () => refitRef.current());
    };
    void sessionPrefsGet().then((prefs) => alive && apply(prefs), () => null);
    const follow = (event: Event) => apply((event as CustomEvent<SessionPrefsInfo>).detail);
    window.addEventListener(SESSION_PREFS_EVENT, follow);
    return () => {
      alive = false;
      window.removeEventListener(SESSION_PREFS_EVENT, follow);
    };
  }, [id, away]);

  useEffect(() => {
    if (!hasLiveBackend()) return;
    return onTerminalExit((which) => which === id && setExited(true));
  }, [id]);

  useEffect(() => (ownWindow ? undefined : followTerminalWindows((ids) => setPoppedOut(ids.includes(id)))), [id, ownWindow]);

  // Esc restores a maximized terminal from anywhere but the terminal
  // itself, where Esc is the agent's (it interrupts Claude Code).
  useEffect(() => {
    if (!maximized) return;
    const restore = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !hostRef.current?.contains(event.target as Node)) setMaximized(false);
    };
    window.addEventListener("keydown", restore);
    return () => window.removeEventListener("keydown", restore);
  }, [maximized]);

  const zoom = (step: -1 | 0 | 1) => {
    const [low, high] = SESSION_PREFS_RANGE.terminal_font_size;
    const current = prefsRef.current.terminal_font_size;
    // Whole sizes from Settings' 12.5: up to 13, down to 12.
    const size = step === 0 ? SESSION_PREFS_DEFAULT.terminal_font_size : Math.min(high, Math.max(low, step > 0 ? Math.floor(current) + 1 : Math.ceil(current) - 1));
    if (size !== current) void sessionPrefsSet({ ...prefsRef.current, terminal_font_size: size }).then(() => say(`Text size ${size}`), (cause) => say(errorText(cause)));
  };
  const closeSearch = () => {
    setSearchOpen(false);
    termRef.current?.focus();
  };
  toolRef.current = (tool) => {
    if (tool === "find") setSearchOpen(true);
    else if (tool === "maximize") setMaximized((on) => !on && !ownWindow);
    else zoom(tool === "larger" ? 1 : tool === "smaller" ? -1 : 0);
  };
  const copy = () => {
    const text = termRef.current ? copyText(termRef.current) : "";
    if (!text) return say("Nothing to copy");
    void navigator.clipboard.writeText(text).then(() => say(termRef.current?.hasSelection() ? "Copied the selection" : "Copied what's on screen"), () => say("Couldn't copy"));
  };
  const toWindow = () => void (ownWindow ? terminalPopIn(id) : terminalPopOut(id, title)).catch((cause) => say(errorText(cause)));
  usePageKeys(id, hostRef, gone && !away, toolRef, copy); // an ended terminal's ⌘F, ⌘C

  if (away) {
    return (
      <div className="flex h-full w-full flex-col items-center justify-center gap-3 bg-surface p-6 text-center" data-testid="terminal-away">
        <p className="text-sm text-ink">This terminal is in its own window.</p>
        <p className="max-w-sm text-xs leading-relaxed text-ink-2">The session keeps running and AI Juggler keeps watching it here.</p>
        <div className="flex gap-2">
          <Button size="sm" variant="secondary" onClick={() => void terminalPopOut(id, title)}>
            Show its window
          </Button>
          <Button size="sm" variant="ghost" onClick={() => void terminalPopIn(id)}>
            Bring it back here
          </Button>
        </div>
      </div>
    );
  }

  return (
    <div className={maximized ? "fixed inset-0 z-50 flex flex-col bg-[#05070b]" : "flex h-full w-full flex-col"} data-testid="terminal" data-maximized={maximized ? "true" : "false"}>
      {/* Maximized, the window's own buttons sit over this strip. */}
      {maximized && <div data-tauri-drag-region className="h-7 shrink-0 bg-surface" />}
      <TerminalToolbar
        connection={connection}
        note={note}
        searchOpen={searchOpen}
        maximized={maximized}
        ownWindow={ownWindow}
        onFind={() => (searchOpen ? closeSearch() : setSearchOpen(true))}
        onCopy={copy}
        onZoom={zoom}
        onMaximize={() => setMaximized((on) => !on)}
        onWindow={toWindow}
      />
      {searchOpen && search && <TerminalSearch search={search} onClose={closeSearch} />}
      {/* No control is ever drawn over the text: see TerminalFoot. */}
      <div className="group/term flex min-h-0 flex-1 flex-col bg-[#05070b]">
        {/* The margin is outside the host: xterm's fit measures the host
            whole, so padding on it made the rows overrun it (A− at
            1024×680: 22 rows of 14 px in 303 px). */}
        <div className="relative min-h-0 flex-1 px-3 pt-2">
          <div ref={hostRef} className="h-full w-full" data-terminal-host={id} />
          {/* SK-23: what it printed is on its way: its rows say so. */}
          {reading && (
            <output aria-label="Reading what it printed" aria-busy="true" className="pointer-events-none absolute inset-x-3 top-2 flex flex-col gap-2 pt-1" data-testid="terminal-replaying">
              {/* The terminal is dark in both themes: its bones are its own tone. */}
              {["w-1/3", "w-2/3", "w-1/2"].map((width) => (
                <Bone key={width} className={`h-3 rounded ${width}`} style={{ backgroundColor: "#2f3645" }} />
              ))}
            </output>
          )}
        </div>
        <TerminalFoot
          hintId={hintId}
          linkHint={linkHint}
          scrolledUp={scrolledUp}
          onJump={() => {
            termRef.current?.scrollToBottom();
            termRef.current?.focus();
          }}
        />
      </div>
    </div>
  );
}

/** Whether a terminal arriving now may take focus: yes from the rail, the
 * window or nothing; not from something the user has since focused in the
 * terminal's own page (Tab, a shortcut), which a late arrival would steal. */
export function mayTakeFocus(host: HTMLElement): boolean {
  // Never from a dialog over the page: it owns the keys (its focus trap).
  if (document.querySelector('[aria-modal="true"]')) return false;
  const active = document.activeElement;
  if (!active || active === document.body) return true;
  const page = host.closest("main");
  return !page || active === page || !page.contains(active) || host.contains(active);
}
