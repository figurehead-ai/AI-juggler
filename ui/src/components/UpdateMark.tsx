/**
 * The app's own update, beside the version at the foot of the rail (0.5.4;
 * replaces the banner across the page). A 10 px ↓ in the live hue when one
 * is on offer, a ↻ once installed (L1, the calm table's "update available
 * or restart ready"); amber when the release is a security fix (L2,
 * D-161). Hover or keyboard focus shows the version, its channel, a line
 * of what's new, Install and Review; nothing installs until you choose.
 * With no update there is no mark, only the version.
 */
import { useEffect, useId, useRef, useState, type JSX } from "react";
import { createPortal } from "react-dom";
import { updateInstall, updateRestart } from "../lib/ipc/updates";
import { statsEvent } from "../lib/ipc/usage-stats";
import { useUpdate } from "../lib/use-update";
import { ChannelChip } from "./ChannelChip";
import { Button } from "./primitives";
import { updateErrorText } from "./UpdatesCard";

/** Hover waits this long before it opens (a pointer passing by doesn't). */
export const OPEN_DELAY_MS = 150;
/** And this long after the pointer leaves the mark and the popover. */
export const CLOSE_DELAY_MS = 300;
const PANEL_WIDTH = 288;

/** The same counter the update banner fed (ui.notification, kind update). */
function counted(action: "shown" | "clicked"): void {
  statsEvent("ui.notification", { kind: "update", action });
}

function openUpdates(): void {
  window.dispatchEvent(new CustomEvent("aij:open-settings", { detail: { section: "updates" } }));
}

function inside(element: HTMLElement | null, target: EventTarget | null): boolean {
  return target instanceof Node && element !== null && element.contains(target);
}

export function UpdateMark(): JSX.Element | null {
  const { available, ready, progress } = useUpdate();
  const [open, setOpen] = useState(false);
  const [place, setPlace] = useState<{ left: number; bottom: number } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const buttonRef = useRef<HTMLButtonElement | null>(null);
  const panelRef = useRef<HTMLDialogElement | null>(null);
  const timer = useRef<number | null>(null);
  // Focus handed back to the mark (Esc, Tab off the popover) must not
  // open it again.
  const returning = useRef(false);
  const panelId = `update-mark-${useId().replace(/:/g, "")}`;

  const clear = (): void => {
    if (timer.current !== null) window.clearTimeout(timer.current);
    timer.current = null;
  };
  const later = (run: () => void, ms: number): void => {
    clear();
    timer.current = window.setTimeout(run, ms);
  };
  const show = (): void => {
    clear();
    const rect = buttonRef.current?.getBoundingClientRect();
    if (rect) setPlace({ left: Math.max(8, Math.min(rect.left - 8, window.innerWidth - PANEL_WIDTH - 8)), bottom: window.innerHeight - rect.top + 8 });
    if (!open) counted("shown");
    setOpen(true);
  };
  const hide = (): void => {
    // Focus inside the popover keeps it open (a keyboard user mid-way).
    if (!inside(panelRef.current, document.activeElement)) setOpen(false);
  };
  const backToMark = (): void => {
    returning.current = true;
    buttonRef.current?.focus();
    returning.current = false;
  };

  useEffect(() => {
    const pending = timer;
    return () => {
      if (pending.current !== null) window.clearTimeout(pending.current);
    };
  }, []);

  // While open: Esc, a press outside, and the popover's own pointer, Tab
  // and focus handling (native listeners on the panel).
  useEffect(() => {
    const panel = panelRef.current;
    if (!open || !panel) return undefined;
    const onKey = (event: KeyboardEvent): void => {
      if (event.key !== "Escape") return;
      setOpen(false);
      backToMark();
    };
    const onDown = (event: MouseEvent): void => {
      if (!inside(panelRef.current, event.target) && !inside(buttonRef.current, event.target)) setOpen(false);
    };
    const onEnter = (): void => clear();
    const onLeave = (): void => later(hide, CLOSE_DELAY_MS);
    const onTab = (event: KeyboardEvent): void => {
      if (event.key !== "Tab") return;
      const buttons = [...panel.querySelectorAll<HTMLElement>("button:not([disabled])")];
      const edge = event.shiftKey ? buttons[0] : buttons[buttons.length - 1];
      if (document.activeElement !== edge) return;
      // Off either end: back to the mark (past the last, closed), so the
      // next Tab carries on from where the mark is on the page.
      event.preventDefault();
      if (!event.shiftKey) setOpen(false);
      backToMark();
    };
    const onFocusOut = (event: FocusEvent): void => {
      if (inside(panel, event.relatedTarget) || inside(buttonRef.current, event.relatedTarget)) return;
      setOpen(false);
    };
    window.addEventListener("keydown", onKey);
    window.addEventListener("mousedown", onDown);
    panel.addEventListener("pointerenter", onEnter);
    panel.addEventListener("pointerleave", onLeave);
    panel.addEventListener("keydown", onTab);
    panel.addEventListener("focusout", onFocusOut);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("mousedown", onDown);
      panel.removeEventListener("pointerenter", onEnter);
      panel.removeEventListener("pointerleave", onLeave);
      panel.removeEventListener("keydown", onTab);
      panel.removeEventListener("focusout", onFocusOut);
    };
    // The handlers read refs and stable setters only; re-wired per opening.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, place]);

  const offer = available ?? ready;
  if (!offer) return null;
  const { version, channel } = offer;
  const security = available?.security ?? false;
  const label = ready
    ? `AI Juggler ${version} is installed: restart to update`
    : security
      ? `AI Juggler ${version} is a security fix: review the update`
      : `AI Juggler ${version} is available: review the update`;

  return (
    <>
      <button
        ref={buttonRef}
        type="button"
        aria-label={label}
        aria-expanded={open}
        aria-haspopup="dialog"
        aria-controls={open ? panelId : undefined}
        data-testid="update-mark"
        data-level={security ? "2" : "1"}
        onPointerEnter={() => later(show, OPEN_DELAY_MS)}
        onPointerLeave={() => later(hide, CLOSE_DELAY_MS)}
        onFocus={(event) => {
          if (!returning.current && event.currentTarget.matches(":focus-visible")) show();
        }}
        onBlur={(event) => {
          if (!inside(panelRef.current, event.relatedTarget)) later(hide, CLOSE_DELAY_MS);
        }}
        onClick={() => {
          if (open) setOpen(false);
          else show();
        }}
        onKeyDown={(event) => {
          // The popover sits at the end of the page: Tab steps into it.
          if (event.key !== "Tab" || event.shiftKey || !open) return;
          const first = panelRef.current?.querySelector<HTMLElement>("button:not([disabled])");
          if (!first) return;
          event.preventDefault();
          first.focus();
        }}
        // A 24 px target around the 10 px glyph (WCAG 2.5.8).
        className={`-my-1 -ml-1 flex size-6 shrink-0 items-center justify-center rounded-md outline-none hover:bg-surface focus-visible:ring-1 focus-visible:ring-accent/60 ${security ? "text-warning" : "text-live"}`}
      >
        {ready ? (
          <svg aria-hidden="true" viewBox="0 0 10 10" className="size-2.5" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
            <path d="M8.2 5a3.2 3.2 0 1 1-1-2.3" />
            <path d="M7.6 1.2v1.8H5.8" />
          </svg>
        ) : (
          <svg aria-hidden="true" viewBox="0 0 10 10" className="size-2.5" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round">
            <path d="M5 1.5v6M2.2 5 5 7.8 7.8 5" />
          </svg>
        )}
      </button>
      {open && place && createPortal(
        // A non-modal dialog: the page stays usable around it.
        <dialog
          open
          ref={panelRef}
          id={panelId}
          aria-label={ready ? "Update installed" : "Update available"}
          data-testid="update-popover"
          style={{ left: place.left, bottom: place.bottom, right: "auto", top: "auto" }}
          className="fixed z-50 m-0 w-72 rounded-xl border border-hairline bg-overlay p-3 text-ink shadow-popover outline-none"
        >
          <div className="flex items-center gap-2">
            <p className="min-w-0 flex-1 truncate text-sm font-semibold text-ink">
              {ready ? `AI Juggler ${version} is installed` : `AI Juggler ${version}`}
            </p>
            <ChannelChip channel={channel} testId="update-popover-channel" />
          </div>
          {security && <p className="mt-1 text-meta font-medium text-warning" data-testid="update-popover-security">Security fix: install soon.</p>}
          {available?.whatsNew && <p className="mt-1.5 line-clamp-2 text-meta text-ink-2" data-testid="update-popover-whats-new">{available.whatsNew}</p>}
          <p className="mt-1.5 text-label text-muted">
            {ready ? "Restart when you're ready: nothing restarts by itself." : progress !== null ? `Downloading… ${Math.round(progress)} %` : "Nothing is installed until you choose."}
          </p>
          {error && <p role="alert" className="mt-1 text-meta text-danger" data-testid="update-popover-error">{error}</p>}
          <div className="mt-3 flex items-center gap-2">
            {ready ? (
              <Button size="sm" variant="primary" data-testid="update-popover-restart" onClick={() => {
                setError(null);
                updateRestart().catch((cause: unknown) => setError(updateErrorText(cause)));
              }}>
                Restart to update
              </Button>
            ) : (
              <Button size="sm" variant="primary" disabled={progress !== null} data-testid="update-popover-install" onClick={() => {
                counted("clicked");
                setError(null);
                updateInstall().catch((cause: unknown) => setError(updateErrorText(cause)));
              }}>
                {progress !== null ? "Installing…" : "Install"}
              </Button>
            )}
            <Button size="sm" variant="secondary" data-testid="update-popover-review" onClick={() => {
              counted("clicked");
              setOpen(false);
              openUpdates();
            }}>
              Review
            </Button>
          </div>
        </dialog>,
        document.body,
      )}
    </>
  );
}
