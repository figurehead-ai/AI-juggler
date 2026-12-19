/**
 * D-38 — an app's own icon, as installed on this Mac: the Claude app,
 * ChatGPT, Terminal, an editor, AI Juggler itself. One component wherever
 * an app or a place is named (the rail's rows and place headers, Home,
 * History, a project's sessions, the palette).
 *
 * - The icon is read by the backend from the app's bundle, once it is on
 *   screen, and kept in memory for every row that shows the same app.
 * - Until it arrives, a quiet square holds its place; on screen, never
 *   past the read's deadline (AJ-E1552, AJ-E1559), then the letters.
 * - When the app isn't installed or its icon can't be read, a clean one-
 *   letter mark stands in at every size, centred and never cut off, at
 *   12 px or more.
 * - The profile is never drawn on it (`ProfileBadge`, beside it).
 *
 * Decorative (`alt=""`): the app's name is always beside it in words.
 *
 * Usability (PAT-USE, AJ-E1559): everyone sees app icons on Home, the rail
 * and Your apps and expects the app's own; a newcomer sees it or its
 * letters, never a lasting grey square; every icon goes through
 * `AppIconTile`; with no icon to be had, the letters; no system prompt;
 * an icon off screen is still read only once it comes on screen
 * (AJ-E805), but one on screen never waits past the read's deadline.
 */
import { memo, useEffect, useState, type JSX, type ReactNode } from "react";
import { useLoadDeadline } from "../lib/loading";
import { appIconRead, type AppIconAsk, type AppIconPixels } from "../lib/ipc/appIcons";
import { IconJuggler } from "./icons";
import { OWN_PLACE } from "../lib/rail-items";

/** The sizes an app's icon is drawn at. */
export type AppIconSize = 16 | 20 | 24 | 32;

/** The id AI Juggler's own place asks with (its own bundle). */
export const OWN_APP_ID = OWN_PLACE;

/** Icons read, by app and pixel size (`null`: none to be had). */
const icons = new Map<string, string | null>();
/** Reads under way, so twenty rows of one app ask once. */
const reading = new Map<string, Promise<string | null>>();

/** Test seam: forget every icon read. */
export function forgetAppIconsForTests(): void {
  icons.clear();
  reading.clear();
}

function keyOf(ask: AppIconAsk, px: AppIconPixels): string | null {
  if (ask.appId) return `${ask.appId}@${px}`;
  return ask.appPid !== null ? `pid:${ask.appPid}@${px}` : null;
}

/** The pixels a `size` px icon needs on this screen. */
export function pixelsFor(size: number): AppIconPixels {
  const ratio = typeof window !== "undefined" && window.devicePixelRatio > 0 ? window.devicePixelRatio : 1;
  const need = size * Math.max(1, ratio);
  return need <= 32 ? 32 : need <= 64 ? 64 : 128;
}

/** The fallback's letter: the name's first, at every size and in every
 * place (the review of 0.1.4: "C" in the rail and "Ch" on Home read as
 * two different marks). `_size` stays for callers that pass it. */
export function appLetters(name: string, _size?: number): string {
  const words = name.replace(/[^\p{L}\p{N}\s]/gu, " ").trim().split(/\s+/).filter(Boolean);
  const first = [...(words[0] ?? "?")];
  return (first[0] ?? "?").toUpperCase();
}

/** The fallback's type size: 12 px or more, small enough that its
 * letters fit inside the square with room to spare. */
export function letterSize(size: number): number {
  return Math.max(12, Math.round(size * 0.44));
}

type Read = { url: string | null; done: boolean };

/** The icon for `ask` at `px`, read once `visible`. */
export function useAppIcon(ask: AppIconAsk, px: AppIconPixels, visible: boolean): Read {
  const key = keyOf(ask, px);
  const [read, setRead] = useState<Read>(() => (key === null ? { url: null, done: true } : icons.has(key) ? { url: icons.get(key) ?? null, done: true } : { url: null, done: false }));
  const { appId, appPid } = ask;
  useEffect(() => {
    // J29: the same answer sets nothing (a new object each mount made
    // every icon drawn render again; a windowed list mounting rows as it
    // scrolls chained those renders into React's update-depth error).
    const show = (url: string | null, done: boolean) => setRead((now) => (now.url === url && now.done === done ? now : { url, done }));
    if (key === null) return show(null, true);
    if (icons.has(key)) return show(icons.get(key) ?? null, true);
    show(null, false);
    if (!visible) return;
    let alive = true;
    let pending = reading.get(key);
    if (!pending) {
      pending = appIconRead({ appId, appPid }, px).then(
        (url) => url,
        () => null,
      );
      reading.set(key, pending);
      void pending.then((url) => {
        icons.set(key, url);
        reading.delete(key);
      });
    }
    void pending.then((url) => alive && show(url, true));
    return () => {
      alive = false;
    };
  }, [key, appId, appPid, px, visible]);
  return read;
}

/** AJ-E1559: how long an icon waits for the observer before it checks
 * its own place on screen. */
export const PLACE_CHECK_MS = 500;

/** Whether `node` is drawn where it can be seen: it has a size, and some of
 * it is inside the window and inside every box around it that clips. */
export function inView(node: HTMLElement): boolean {
  const box = node.getBoundingClientRect();
  if (box.width === 0 || box.height === 0) return false;
  let top = Math.max(box.top, 0);
  let left = Math.max(box.left, 0);
  let bottom = Math.min(box.bottom, window.innerHeight);
  let right = Math.min(box.right, window.innerWidth);
  for (let up = node.parentElement; up && bottom > top && right > left; up = up.parentElement) {
    const style = getComputedStyle(up);
    if (style.overflowX === "visible" && style.overflowY === "visible") continue;
    const clip = up.getBoundingClientRect();
    top = Math.max(top, clip.top);
    left = Math.max(left, clip.left);
    bottom = Math.min(bottom, clip.bottom);
    right = Math.min(right, clip.right);
  }
  return bottom > top && right > left;
}

/** The icons still waiting to be seen, checked again (once a frame at
 * most) whenever anything scrolls or the window resizes: one listener for
 * all of them. */
const waiting = new Set<() => void>();
let checkQueued = false;
function checkWaiting(): void {
  if (checkQueued) return;
  checkQueued = true;
  requestAnimationFrame(() => {
    checkQueued = false;
    for (const check of [...waiting]) check();
  });
}
function watchPlace(check: () => void): () => void {
  if (waiting.size === 0) {
    window.addEventListener("scroll", checkWaiting, { capture: true, passive: true });
    window.addEventListener("resize", checkWaiting, { passive: true });
  }
  waiting.add(check);
  return () => {
    waiting.delete(check);
    if (waiting.size === 0) {
      window.removeEventListener("scroll", checkWaiting, { capture: true });
      window.removeEventListener("resize", checkWaiting);
    }
  };
}

/** Whether the element the returned ref holds is on screen yet (always,
 * without an observer). AJ-E1559: it watches the element the ref holds
 * now (a new node is watched afresh, never a stale one), and an observer
 * that never reports can't keep an icon in view waiting: its own place
 * is checked a moment after it is drawn and whenever the page scrolls. */
export function useOnScreen(skip: boolean): [boolean, (node: HTMLElement | null) => void] {
  const [node, setNode] = useState<HTMLElement | null>(null);
  const [seen, setSeen] = useState(skip || typeof IntersectionObserver === "undefined");
  useEffect(() => {
    if (seen || !node) return;
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) setSeen(true);
    }, { rootMargin: "120px" });
    observer.observe(node);
    const check = () => {
      if (inView(node)) setSeen(true);
    };
    const later = setTimeout(check, PLACE_CHECK_MS);
    const unwatch = watchPlace(check);
    return () => {
      observer.disconnect();
      clearTimeout(later);
      unwatch();
    };
  }, [node, seen]);
  return [seen, setNode];
}

/** macOS rounds an app's square at about 22.5 % of its side. */
export function macRadius(size: number): number {
  return Math.round(size * 0.225 * 10) / 10;
}

/** Its tooltip: its name, then (AJ-E2327) what its tone means. */
function titleOf(name: string, tip: string | null | undefined): string {
  return tip ? `${name}. ${tip}` : name;
}

export interface AppIconProps {
  /** The host registry's id (`PlaceInfo.app_id`, a tool's `host_app`),
   * or `OWN_APP_ID`. */
  appId: string | null;
  /** The app's process, when a place knows it (an app the registry
   * doesn't list). */
  appPid?: number | null;
  /** The app's name, for the fallback's letters and the tooltip. */
  name: string;
  size?: AppIconSize;
  /** Words for the image, only where no name is beside it. */
  alt?: string;
  className?: string;
  /** AJ-E2327: what its tone means (D-117's calm grey, or why an App's
   * sessions can't be shown), after its name in its tooltip. */
  tip?: string | null;
}

/** Any size: `AppIcon` keeps callers to the four sizes; a page header
 * that predates them (the session page's) draws larger through
 * `PlaceMark`. AJ-E812: an icon draws again only when its own props or
 * its read change, never because the row, tile or page around it did
 * (Home's tiles and the rail's rows drew every icon on each list read,
 * about 60 a minute with ten sessions at work). */
/** AJ-E1552: an icon's read, given up at its deadline (its letters show
 * instead: an icon's slot has no room for words or a Retry). */
function useIconRead(app: AppIconAsk, px: AppIconPixels, visible: boolean, name: string): { url: string | null; done: boolean } {
  const { url, done } = useAppIcon(app, px, visible);
  const { timedOut } = useLoadDeadline(!done && visible, `${name}'s icon`);
  return { url, done: done || timedOut };
}

export const AppIconTile = memo(function AppIconTile({
  appId,
  appPid = null,
  name,
  size,
  alt = "",
  className = "",
  fallback,
  tip,
}: Omit<AppIconProps, "size"> & {
  size: number;
  /** D-126 (ToolLogo): drawn in place of the letters when there is no
   * icon to be had (a tool's allowed mark, its filled letter mark). */
  fallback?: ReactNode;
}): JSX.Element {
  const px = pixelsFor(size);
  const cached = keyOf({ appId, appPid }, px);
  const [visible, box] = useOnScreen(cached !== null && icons.has(cached));
  const { url, done } = useIconRead({ appId, appPid }, px, visible, name);
  const [broken, setBroken] = useState(false);
  useEffect(() => setBroken(false), [url]);
  const radius = macRadius(size);
  const title = titleOf(name, tip);
  const decorative = alt === "";
  const frame = { width: size, height: size };
  if (url && !broken) {
    return (
      <span ref={box} className={`inline-flex shrink-0 ${className}`} style={frame} title={title} data-testid="app-icon" data-app={appId ?? undefined} data-state="icon" aria-hidden={decorative ? "true" : undefined}>
        <img src={url} alt={alt} width={size} height={size} draggable={false} decoding="async" className="block select-none" style={frame} onError={() => setBroken(true)} />
      </span>
    );
  }
  if (!done) {
    // A bone (the skeleton kit's shimmer) while its read runs; one out of
    // view isn't read yet and waits still (0.4.5, AJ-E805: off screen, it
    // pulsed for ever).
    const tone = visible ? "skeleton-bone" : "bg-skeleton";
    return <span ref={box} aria-hidden="true" data-bone="" className={`inline-flex shrink-0 ${tone} ${className}`} style={{ ...frame, borderRadius: radius }} title={tip ? title : undefined} data-testid="app-icon" data-app={appId ?? undefined} data-state="loading" />;
  }
  if (fallback) {
    return (
      <span ref={box} role={decorative ? undefined : "img"} aria-label={decorative ? undefined : alt} aria-hidden={decorative ? "true" : undefined} title={title} className={`inline-flex shrink-0 ${className}`} style={frame} data-testid="app-icon" data-app={appId ?? undefined} data-state="fallback">
        {fallback}
      </span>
    );
  }
  const own = appId === OWN_APP_ID;
  const glyph = Math.round(size * 0.7);
  // The letters are drawn from `data-letters` by CSS, not written as
  // text: a picture beside the name, never part of a control's label
  // (WCAG 2.5.3).
  return (
    <span
      ref={box}
      role={decorative ? undefined : "img"}
      aria-label={decorative ? undefined : alt}
      aria-hidden={decorative ? "true" : undefined}
      title={title}
      data-testid="app-icon"
      data-app={appId ?? undefined}
      data-state="letters"
      data-letters={own ? undefined : appLetters(name, size)}
      className={
        "inline-flex shrink-0 select-none items-center justify-center overflow-visible whitespace-nowrap border border-hairline bg-surface-3 font-semibold leading-none tracking-tight text-ink " +
        (own ? "" : "before:content-[attr(data-letters)] ") +
        className
      }
      style={{ ...frame, borderRadius: radius, fontSize: letterSize(size) }}
    >
      {own && <IconJuggler width={glyph} height={glyph} className="text-accent-hi" />}
    </span>
  );
});

export const AppIcon = memo(function AppIcon({ size = 20, ...props }: AppIconProps): JSX.Element {
  return <AppIconTile {...props} size={size} />;
});
