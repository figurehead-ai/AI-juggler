/**
 * AJ-E3404 — where the input would be, for a session AI Juggler can't
 * send to (its reply caps have no route): one line on why, then the one
 * click to answer it: Go to it (the page's own Go to, by the session's
 * id, anything typed copied first). Going on in another App is Switch
 * account…, on the same page: never a second button for it here (0.5.15:
 * "Continue here…" read as a way to answer, and switched accounts).
 *
 * D-127: Go to only when the page has one (it runs there, or the App it's
 * in is known). Calm (D-117): the page's one filled button stays the
 * header's; "What does this mean?" holds the consequence, an example and
 * the guide's section (PAT-SER).
 *
 * While the page's question card shows (it says where to answer it and
 * has Go to it), nothing shows here: one place says where. Something
 * typed keeps the whole choice: its Go to copies it first.
 */
import { useState, type JSX } from "react";
import { Button } from "../../components/primitives";
import { IconGoTo } from "../../components/icons-actions";
import { Explain } from "../../components/switch/Explain";
import { useKnownPlaces } from "../../lib/places";
import { recordPlaceOf, useSessionApp } from "./AccountMenu";
import { heldOf, HELD_GUIDE } from "./reply-held";
import { isDesktopApp, type SessionModel } from "./model";
import type { KnownPlaceInfo } from "../../types/generated/KnownPlaceInfo";

/** The App record of the desktop app it's in: the profile it's that
 * profile's by, else (open now) any profile of the app its window is in;
 * its `reach` is the app's (one per app, from its adapter's data). */
function appPlaceOf(model: SessionModel, places: readonly KnownPlaceInfo[] | null): KnownPlaceInfo | undefined {
  const recorded = recordPlaceOf(model, places);
  if (recorded) return recorded;
  const open = model.places.find((place) => place.kind === "desktop" || isDesktopApp(place, model.tool))?.app_id;
  return open ? places?.find((place) => place.app_id === open) : undefined;
}

export function ReplyHeld({
  model,
  draft = "",
  onGoTo,
  answeredAbove = false,
}: {
  model: SessionModel;
  /** What was typed before the route went away: Go to copies it. */
  draft?: string;
  /** The page's own Go to (by the session's id); none: hidden. */
  onGoTo?: () => void;
  /** The question card above says where to answer it, with Go to it. */
  answeredAbove?: boolean;
}): JSX.Element | null {
  const places = useKnownPlaces();
  const app = useSessionApp(model);
  const place = appPlaceOf(model, places);
  const held = heldOf(model, app.words.app, place);
  const [copied, setCopied] = useState(false);
  // Go to only while it runs there, or the App it's in is known (D-127).
  const goTo = onGoTo && (model.live || place !== undefined) ? onGoTo : undefined;
  const words = draft.trim();
  const go = () => {
    if (!goTo) return;
    if (words === "") return goTo();
    // The user's own click writes the clipboard (no permission asked).
    void navigator.clipboard?.writeText(words).then(
      () => setCopied(true),
      () => setCopied(false),
    );
    goTo();
  };
  if (answeredAbove && words === "") return null;
  return (
    // J32 (0.5.5): compact, so the turns above keep their room: why and
    // the button on one line where they fit, "What does this mean?" under.
    <div className="flex flex-col gap-1.5 rounded-xl bg-surface-2 px-4 py-2.5" data-testid="reply-held" data-held={held.kind}>
      <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
        <p className="min-w-0 flex-1 basis-64 text-meta leading-snug text-ink-2" data-testid="reply-held-why">
          {held.why}
        </p>
        {goTo && (
          // The header's own words for the same action (J32).
          <Button size="sm" variant="secondary" onClick={go} data-testid="reply-held-go-to">
            <IconGoTo width={14} height={14} aria-hidden="true" />
            Go to it
          </Button>
        )}
      </div>
      {words !== "" && goTo && (
        <output className="block text-label text-muted" data-testid="reply-held-copied">
          {copied ? "What you typed is copied: paste it there with ⌘V." : "Go to it copies what you typed, to paste there."}
        </output>
      )}
      <Explain tips={held.tips} guide={HELD_GUIDE} testId="reply-held-explain" />
    </div>
  );
}
