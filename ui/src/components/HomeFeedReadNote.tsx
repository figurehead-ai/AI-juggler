/**
 * AJ-E3705 Part B — with Last messages off, the feed says once, at its
 * top, why other apps' sessions say only how long they were busy, and how
 * to see more (the approved stand-up mock): Turn on (the same switch as
 * Settings › Desktop apps) · Not now (hidden on this Mac until the switch
 * changes). Never one note per post.
 */
import { useEffect, useState, type JSX } from "react";
import { LAST_MESSAGES_EVENT, setShowLastMessages, showLastMessages } from "../lib/last-messages";

/** Where Not now is kept (a viewer's convenience: browser storage). */
const DISMISSED = "aij.feed.last-messages-note";

function dismissed(): boolean {
  try {
    return localStorage.getItem(DISMISSED) === "1";
  } catch {
    return false;
  }
}

/** Whether Last messages is on (`null` until read), kept current. */
export function useLastMessagesOn(): boolean | null {
  const [on, setOn] = useState<boolean | null>(null);
  useEffect(() => {
    let live = true;
    void showLastMessages().then((value) => live && setOn(value), () => live && setOn(null));
    const changed = (event: Event) => setOn(event instanceof CustomEvent ? event.detail === true : null);
    window.addEventListener(LAST_MESSAGES_EVENT, changed);
    return () => {
      live = false;
      window.removeEventListener(LAST_MESSAGES_EVENT, changed);
    };
  }, []);
  return on;
}

const LINK = "rounded font-medium text-accent-hi outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60";

/** The note, when Last messages is off and some post is told without
 * its transcript (`needed`). */
export function HomeFeedReadNote({ needed }: { needed: boolean }): JSX.Element | null {
  const on = useLastMessagesOn();
  const [hidden, setHidden] = useState(dismissed);
  if (on !== false || !needed || hidden) return null;
  const notNow = () => {
    try {
      localStorage.setItem(DISMISSED, "1");
    } catch {
      // Storage refused: hidden for this visit only.
    }
    setHidden(true);
  };
  return (
    <p className="rounded-[10px] bg-surface-2 px-3 py-2 text-meta text-ink-2" data-testid="feed-read-note">
      Turn on <b className="font-semibold text-ink">Last messages</b> in Settings › Desktop apps to see what each session did. AI Juggler reads them on this Mac only.{" "}
      <button type="button" onClick={() => void setShowLastMessages(true)} className={LINK} data-testid="feed-read-note-on">Turn on</button>
      {" · "}
      <button type="button" onClick={notNow} className={LINK} data-testid="feed-read-note-later">Not now</button>
    </p>
  );
}
