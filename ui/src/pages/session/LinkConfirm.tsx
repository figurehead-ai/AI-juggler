/**
 * AJ-E3401 R3 — a link in an agent's words opens only after the reader
 * confirms it, seeing its whole address: a web address (http, https)
 * opens in the browser; anything else (a file, a script, an app's own
 * scheme) stays words with its address on hover, never followed. The
 * address is shown as text (never a live link), so a look-alike's real
 * host is what the reader reads.
 */
import { useEffect, useRef, useState, type JSX, type ReactNode } from "react";
import { DialogFrame, DialogOverlay } from "../../components/DialogFrame";
import { keepTabInside, useFocusReturn } from "../../components/form";
import { Button } from "../../components/primitives";
import { errorText } from "../../lib/bridge";
import { useEscapeCloses } from "../../lib/use-escape-closes";
import { conversationsOpenLink } from "../../lib/ipc/conversations";

/** Whether `href` is a web address that may open in the browser. */
function isWebAddress(href: string): boolean {
  try {
    const url = new URL(href);
    return (url.protocol === "http:" || url.protocol === "https:") && url.hostname !== "";
  } catch {
    return false;
  }
}

/** A web address's host ("example.com"), or the address itself. */
export function hostOf(href: string): string {
  try {
    return new URL(href).hostname || href;
  } catch {
    return href;
  }
}

/** The confirmation: the whole address, Cancel (focused) and Open link. */
function ConfirmLink({ url, onClose }: { url: string; onClose: () => void }): JSX.Element {
  const cancelRef = useRef<HTMLButtonElement | null>(null);
  const boxRef = useRef<HTMLDivElement | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  useFocusReturn();
  useEscapeCloses(onClose);
  // Cancel has focus: the choice that opens nothing.
  useEffect(() => cancelRef.current?.focus(), []);
  const open = () => {
    setBusy(true);
    setError(null);
    conversationsOpenLink(url).then(onClose, (cause: unknown) => {
      setBusy(false);
      setError(errorText(cause));
    });
  };
  return (
    <DialogOverlay ref={boxRef} className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4">
      <DialogFrame
        size="S"
        className="rounded-card border border-hairline bg-surface shadow-dialog"
        onKeyDown={(event) => keepTabInside(boxRef.current, event)}
        // eslint-disable-next-line jsx-a11y/prefer-tag-over-role -- the one dialog frame (DLG-1) is a div inside its overlay; a native <dialog> would leave the frame's sticky parts and focus trap
        role="dialog"
        aria-modal="true"
        aria-labelledby="open-link-title"
        aria-describedby="open-link-address"
        data-testid="open-link"
        headerClassName="px-5 pt-5"
        header={
          <p id="open-link-title" className="text-section font-semibold text-ink">
            Open this link in your browser?
          </p>
        }
        bodyClassName="px-5 pb-1.5"
        footerClassName="px-5 pt-2.5 pb-5"
        footer={
          <div className="flex flex-col gap-2">
            {error && (
              <p role="alert" className="text-label text-danger">
                {error}
              </p>
            )}
            <div className="flex justify-end gap-2">
              <Button ref={cancelRef} size="sm" variant="secondary" onClick={onClose}>
                Cancel
              </Button>
              <Button size="sm" variant="primary" disabled={busy} onClick={open} data-testid="open-link-go">
                Open link
              </Button>
            </div>
          </div>
        }
      >
        <p className="mt-1.5 text-meta text-ink-2">It came from the agent's words. Check where it goes before you open it.</p>
        <p id="open-link-address" className="mt-2 rounded-lg bg-surface-2 px-3 py-2 font-mono text-meta leading-[1.5] text-ink [overflow-wrap:anywhere]" data-testid="open-link-address">
          {url}
        </p>
      </DialogFrame>
    </DialogOverlay>
  );
}

/** A link's words: a web address opens after the confirmation; any other
 * stays words with its address on hover. */
export function LinkText({ href, children, testId = "md-link" }: { href: string; children: ReactNode; testId?: string }): JSX.Element {
  const [asking, setAsking] = useState(false);
  const words = "text-accent-hi underline decoration-accent/40 underline-offset-2";
  if (!isWebAddress(href)) {
    return (
      <span title={href} className={words} data-testid={testId} data-inert="true">
        {children}
      </span>
    );
  }
  return (
    <>
      <button type="button" title={href} onClick={() => setAsking(true)} className={`${words} cursor-pointer rounded-sm text-left outline-none hover:decoration-accent focus-visible:ring-1 focus-visible:ring-accent/60`} data-testid={testId}>
        {children}
      </button>
      {asking && <ConfirmLink url={href} onClose={() => setAsking(false)} />}
    </>
  );
}
