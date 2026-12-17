/**
 * AJ-E3872 R4 — an answer's words with the places they name as links
 * (`lib/bot-places`): a Settings path opens that pane at that section, a
 * guide page or section opens that page of the guide in the browser. Each
 * link carries its target's id to the shell (`BotNav.openPlace`), never
 * an address. Anything not found stays words: never a dead link.
 *
 * Usability (PAT-USE):
 * (1) Anyone asking Bot how AI Juggler works, most often a newcomer: Bot
 * says where a thing is changed ("Settings › Accounts › Usage readings")
 * or which guide page explains it.
 * (2) The named place reads as a link in the answer's own words, in the
 * accent like the app's other inline links; nothing else is added.
 * (3) The place is one click away instead of found by hand; the words and
 * the routes are the app's own (Settings' links, the guide route).
 * (4) A name the app doesn't have (an old path, a page the guide doesn't
 * have, System Settings) stays plain words; a guide name is linked only
 * in an answer that speaks of the guide.
 * (5) Settings opens in the window; a guide page opens in the browser,
 * as the setup walk's guide links do; its hint says so (PAT-OSP: no
 * prompt).
 * (6) A Settings path the app has only in part links the part it has
 * ("Settings › Accounts" of "… › Add an app"), so the click lands on
 * the pane, one step short at worst.
 */
import { Fragment, useMemo, type JSX } from "react";
import { placeKey, placePieces } from "../../lib/bot-places";
import { useBotNav } from "./bot-nav";

const LINK = "rounded-sm font-medium text-accent-hi underline decoration-accent-hi/40 underline-offset-2 outline-none hover:decoration-accent-hi focus-visible:ring-2 focus-visible:ring-accent/60";

export function BotPlaceText({ text, whole }: { text: string; /** The whole answer, when `text` is one sentence of it. */ whole?: string }): JSX.Element {
  const nav = useBotNav();
  const pieces = useMemo(() => placePieces(text, whole ?? text), [text, whole]);
  return (
    <>
      {pieces.map((piece, i) => {
        const target = piece.target;
        if (!target) return <Fragment key={i}>{piece.text}</Fragment>;
        return (
          <button key={i} type="button" className={LINK} title={target.kind === "guide" ? "Opens this page of the guide in your browser" : "Opens it in Settings"} onClick={() => nav.openPlace(target)} data-testid="bot-place-link" data-place={placeKey(target)}>
            {piece.text}
          </button>
        );
      })}
    </>
  );
}
