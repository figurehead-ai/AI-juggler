/**
 * AJ-E3401 R2 — a picture in a conversation: your pasted screenshot, a
 * tool's screenshot. The turn holds only a reference; the picture's space
 * is held at a fixed height before it loads (its width from the size its
 * header gave), so nothing moves when it arrives and the scroll that
 * sticks to the bottom stays put. It is asked for only once it scrolls
 * into view (at most four at a time), checked by the backend (PNG, JPEG,
 * GIF, WebP, at most 20 MB, never a web address) and drawn from the bytes
 * it sent (a `data:` URL: no file, no network). A click opens the viewer:
 * Fit or 100 %, Copy, Save…, Close (Esc).
 *
 * A picture on the web is a link ("Image on example.com"), confirmed
 * before it opens, never loaded.
 */
import { useCallback, useEffect, useRef, useState, type JSX } from "react";
import { DialogFrame, DialogOverlay } from "../../components/DialogFrame";
import { keepTabInside, useFocusReturn } from "../../components/form";
import { Button } from "../../components/primitives";
import { showToast } from "../../components/Toast";
import { errorText } from "../../lib/bridge";
import { useEscapeCloses } from "../../lib/use-escape-closes";
import { conversationsImage, conversationsImageSave, type FeedRef, type TurnImageInfo } from "../../lib/ipc/conversations";
import { useFeedRef } from "./feed-ref";
import { hostOf, LinkText } from "./LinkConfirm";

/** A thumbnail's height: fixed, so a picture loading moves nothing. */
export const THUMB_HEIGHT = 160;
const THUMB_MIN = 48;
const THUMB_MAX = 360;
const THUMB_UNKNOWN = 240;

/** Pictures decoded at once. */
const AT_ONCE = 4;
/** Pictures kept drawn in memory (the latest shown). */
const KEPT = 24;

/** Why a picture isn't shown, in words. */
const REFUSED: Record<string, string> = {
  gone: "This picture is no longer in its transcript.",
  too_large: "Too large to show here (over 20 MB).",
  not_a_picture: "Not a picture format AI Juggler opens.",
  outside: "It's a file outside the session's folder, so it isn't read.",
  off: "Last messages are off.",
  unreadable: "Couldn't read it just now.",
  web: "A picture on the web isn't loaded here.",
};

/** A thumbnail's width for a picture of `width` × `height`. */
function thumbWidth(width: number | null | undefined, height: number | null | undefined): number {
  if (!width || !height) return THUMB_UNKNOWN;
  return Math.max(THUMB_MIN, Math.min(THUMB_MAX, Math.round((THUMB_HEIGHT * width) / height)));
}

type Loaded = { src: string } | { why: string };

const kept = new Map<string, string>();
let running = 0;
const waiting: Array<() => void> = [];

function keyOf(ref: FeedRef, image: TurnImageInfo): string {
  return `${ref.generation}:${image.line}:${image.nth}`;
}

/** The picture's `data:` URL, from memory or asked for (four at a time). */
async function loadImage(ref: FeedRef, image: TurnImageInfo): Promise<Loaded> {
  const key = keyOf(ref, image);
  const known = kept.get(key);
  if (known) {
    kept.delete(key);
    kept.set(key, known);
    return { src: known };
  }
  if (running >= AT_ONCE) await new Promise<void>((resolve) => waiting.push(resolve));
  running += 1;
  try {
    const got = await conversationsImage(ref, image);
    if (got.state !== "shown" || !got.data || !got.media_type) return { why: got.state };
    // The backend told the type from the bytes: only the four formats.
    if (!/^image\/(png|jpeg|gif|webp)$/.test(got.media_type)) return { why: "not_a_picture" };
    const src = `data:${got.media_type};base64,${got.data}`;
    kept.set(key, src);
    while (kept.size > KEPT) kept.delete(kept.keys().next().value!);
    return { src };
  } catch {
    return { why: "unreadable" };
  } finally {
    running -= 1;
    waiting.shift()?.();
  }
}

/** Forgets the pictures kept in memory (tests). */
export function forgetImages(): void {
  kept.clear();
}

/** Calls `onSeen` once `node` comes near the view (or at once where the
 * browser can't tell). */
function useSeen(node: HTMLElement | null, onSeen: () => void, active: boolean): void {
  useEffect(() => {
    if (!node || !active) return undefined;
    if (typeof IntersectionObserver === "undefined") {
      onSeen();
      return undefined;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          observer.disconnect();
          onSeen();
        }
      },
      { rootMargin: "200px" },
    );
    observer.observe(node);
    return () => observer.disconnect();
  }, [node, onSeen, active]);
}

export function ConversationImage({ image }: { image: TurnImageInfo }): JSX.Element {
  const ref = useFeedRef();
  if (image.kind === "web") {
    const url = image.url ?? "";
    return (
      <span className="inline-flex w-fit items-center gap-1.5 text-meta text-ink-2" data-testid="conversation-image-web">
        <span aria-hidden="true">▧</span>
        <LinkText href={url} testId="conversation-image-link">
          Image on {hostOf(url)}
        </LinkText>
      </span>
    );
  }
  return <Thumb image={image} feed={ref} />;
}

function Thumb({ image, feed }: { image: TurnImageInfo; feed: FeedRef | null }): JSX.Element {
  const [node, setNode] = useState<HTMLElement | null>(null);
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [round, setRound] = useState(0);
  const [viewing, setViewing] = useState(false);
  const live = useRef(true);
  useEffect(() => {
    live.current = true;
    return () => {
      live.current = false;
    };
  }, []);
  const load = useCallback(() => {
    if (!feed) return;
    void loadImage(feed, image).then((got) => {
      if (live.current) setLoaded(got);
    });
    // `round` asks again after Try again.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [feed, image.line, image.nth, round]);
  useSeen(node, load, loaded === null && feed !== null);
  const width = thumbWidth(image.width, image.height);
  // 0.5.7 (item 1e): a definite width, capped by the column. `min(100%,
  // W)` inside your turn (sized by what it holds) gave WebKit, the app's
  // engine, nothing to size it from: a 2 px line 160 px tall.
  const box = { width, maxWidth: "100%", height: THUMB_HEIGHT };
  const frame = "relative block shrink-0 overflow-hidden rounded-xl border border-frame bg-surface-2";
  if (loaded && "why" in loaded) {
    return (
      <span ref={setNode} style={{ width: Math.max(width, THUMB_UNKNOWN), maxWidth: "100%" }} className="flex flex-col items-start gap-1 rounded-xl border border-hairline bg-surface-2 px-3 py-2.5 text-meta text-ink-2" data-testid="conversation-image" data-state={loaded.why} role="note">
        {REFUSED[loaded.why] ?? REFUSED.unreadable}
        {loaded.why === "unreadable" && (
          <button type="button" className="font-medium text-ink underline decoration-hairline underline-offset-2 hover:decoration-ink" onClick={() => (setLoaded(null), setRound((n) => n + 1))}>
            Try again
          </button>
        )}
      </span>
    );
  }
  if (!loaded) {
    return <output ref={setNode} style={box} className={frame + " skeleton-bone"} data-bone="" aria-busy="true" data-testid="conversation-image" data-state="waiting" aria-label="A picture, loading" />;
  }
  return (
    <>
      <button type="button" ref={setNode} style={box} onClick={() => setViewing(true)} className={frame + " cursor-zoom-in outline-none focus-visible:ring-2 focus-visible:ring-accent/60"} data-testid="conversation-image" data-state="shown" aria-label="Open the picture">
        <img src={loaded.src} alt="" className="h-full w-full object-cover" draggable={false} />
      </button>
      {viewing && feed && <Viewer src={loaded.src} image={image} feed={feed} onClose={() => setViewing(false)} />}
    </>
  );
}

/** The picture as PNG bytes (the clipboard takes PNG): as it is, or drawn
 * once on a canvas. */
async function pngOf(src: string): Promise<Blob> {
  const blob = await (await fetch(src)).blob();
  if (blob.type === "image/png") return blob;
  const picture = new Image();
  picture.src = src;
  await picture.decode();
  const canvas = document.createElement("canvas");
  canvas.width = picture.naturalWidth;
  canvas.height = picture.naturalHeight;
  canvas.getContext("2d")?.drawImage(picture, 0, 0);
  return new Promise((resolve, reject) => canvas.toBlob((png) => (png ? resolve(png) : reject(new Error("no PNG"))), "image/png"));
}

function Viewer({ src, image, feed, onClose }: { src: string; image: TurnImageInfo; feed: FeedRef; onClose: () => void }): JSX.Element {
  const boxRef = useRef<HTMLDivElement | null>(null);
  const closeRef = useRef<HTMLButtonElement | null>(null);
  const [actual, setActual] = useState(false);
  useFocusReturn();
  useEscapeCloses(onClose);
  useEffect(() => closeRef.current?.focus(), []);
  const copy = () => {
    void (async () => {
      try {
        const png = await pngOf(src);
        await navigator.clipboard.write([new ClipboardItem({ "image/png": png })]);
        showToast({ id: "copied", message: "Picture copied" });
      } catch (cause) {
        showToast({ id: "copied", message: `Couldn't copy: ${errorText(cause)}` });
      }
    })();
  };
  const save = () => {
    conversationsImageSave(feed, image).then(
      (saved) => saved && showToast({ id: "saved", message: "Picture saved" }),
      (cause: unknown) => showToast({ id: "saved", message: `Couldn't save: ${errorText(cause)}` }),
    );
  };
  const size = image.width && image.height ? `${image.width} × ${image.height}` : null;
  return (
    <DialogOverlay ref={boxRef}>
      <DialogFrame
        size="XL"
        sheet
        className="rounded-card border border-hairline bg-surface shadow-dialog"
        onKeyDown={(event) => keepTabInside(boxRef.current, event)}
        // eslint-disable-next-line jsx-a11y/prefer-tag-over-role -- the one dialog frame (DLG-1) is a div inside its overlay; a native <dialog> would leave the frame's sticky parts and focus trap
        role="dialog"
        aria-modal="true"
        aria-label="Picture"
        data-testid="image-viewer"
        headerClassName="flex flex-wrap items-center gap-2 border-b border-hairline px-4 py-2.5"
        header={
          <>
            <p className="text-section font-semibold text-ink">Picture</p>
            {size && <span className="text-label text-muted">{size}</span>}
            <span className="ml-auto flex items-center gap-1.5">
              <Button size="sm" variant="ghost" aria-pressed={actual} onClick={() => setActual((now) => !now)} data-testid="image-viewer-zoom">
                {actual ? "Fit" : "100 %"}
              </Button>
              <Button size="sm" variant="secondary" onClick={copy} data-testid="image-viewer-copy">
                Copy
              </Button>
              <Button size="sm" variant="secondary" onClick={save} data-testid="image-viewer-save">
                Save…
              </Button>
              <Button ref={closeRef} size="sm" variant="secondary" onClick={onClose} data-testid="image-viewer-close">
                Close
              </Button>
            </span>
          </>
        }
        bodyClassName={"flex min-h-[50vh] bg-surface-2 p-4 " + (actual ? "items-start justify-start overflow-auto" : "items-center justify-center")}
      >
        <img src={src} alt="Shown at full size" className={actual ? "max-w-none" : "max-h-[78vh] max-w-full object-contain"} draggable={false} data-testid="image-viewer-picture" />
      </DialogFrame>
    </DialogOverlay>
  );
}
