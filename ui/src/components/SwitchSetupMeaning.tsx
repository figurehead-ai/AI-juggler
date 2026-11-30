/**
 * AJ-E3619 (D-126 batch 1, rank 6; the coordinator's ruling on R6): one
 * "What does this mean?" per list of set-up offers, not one per row.
 * Opened, it says for each row where it's from, what happens to it and
 * whether the switch waits (its consequence), what that means and an
 * example; then the switching guide once. Moved out of SwitchSetupList
 * (its size budget). The notes row (D-51) keeps its own, with its own
 * guide section.
 */
import type { JSX } from "react";
import type { OfferInfo, SetupCheckInfo } from "../lib/ipc/switchSetup";
import { Disclosure } from "./controls";
import { NOTES_KIND } from "./switch/NotesRow";
import { CONNECTOR_OFFER, SWITCHING_GUIDE_URL, switchSetupOpen } from "../lib/ipc/switchSetup";

/** A backend note as the end of a sentence: with its full stop. */
function sentence(note: string | null): string {
  const text = note ?? "";
  return /[.!?]$/.test(text) ? text : `${text}.`;
}

/** What happens to it, and whether the switch waits for it, in a line. */
function consequence(offer: OfferInfo, check: SetupCheckInfo): string {
  switch (offer.verdict) {
    case "copy":
      return "Set up as it is when you switch. You can undo it after.";
    case "translate":
      return `Set up ${offer.note ?? "in this tool's form"} when you switch.`;
    case "needs-you":
      return `You can switch now, then finish it: ${sentence(offer.note)}`;
    case "turn-on":
      return `You can switch now. ${check.to} won't have ${offer.name} until you turn it on.`;
    default:
      return `You can switch now. ${check.to} won't have it: ${sentence(offer.note)}`;
  }
}

/** Where it came from, when that's why it can't simply be copied. */
function origin(offer: OfferInfo, check: SetupCheckInfo): string | null {
  switch (offer.origin) {
    case "provided":
      return `From ${offer.provided_by ?? "the tool's maker"}, with ${check.from}'s account`;
    case "account":
      return `From ${check.from}'s account: yours, your organization's or shared with you`;
    case "unknown":
      return `From ${check.from}'s account`;
    default:
      return null;
  }
}

/** "What does this mean?" for each verdict: a sentence and an example. */
function meaning(offer: OfferInfo, check: SetupCheckInfo): { text: string; example: string } {
  switch (offer.verdict) {
    case "copy":
      return {
        text: `AI Juggler copies it into ${check.to}'s own folder before the switch. Undo removes the copy while it's unchanged.`,
        example: "a skill folder is copied file by file; the original stays as it is.",
      };
    case "translate":
      return {
        text: "It's rewritten in the other tool's form, then set up there. Undo removes it.",
        example: "a Codex prompt becomes a Claude Code command.",
      };
    case "needs-you":
      return {
        text: "It can be set up, but one step is yours. Tick it to set it up; the switch doesn't wait for your step.",
        example: "a server that needs a token reads it from a variable you set yourself; secrets are never copied.",
      };
    case "turn-on":
      return offer.can_copy
        ? {
            text: `It came with ${check.from}'s account. It may be yours, your organization's or shared with you, and AI Juggler can't tell which. Turn it on for ${check.to}, or, if you made it, copy it.`,
            example: "a skill you wrote and uploaded can be copied; your organization's is turned on in the account's settings.",
          }
        : {
            text: `It comes with the account, so ${check.to} turns it on itself, and it arrives with ${check.to}'s next session. AI Juggler doesn't copy it: a copy wouldn't update, and the account decides who may have it.`,
            example: "a skill your plan includes is switched on in the account's settings; one your plan doesn't include can't be.",
          };
    default:
      return {
        text: `${check.to}'s tool has no way to use it, so it stays behind. The switch goes ahead without it.`,
        example: "a subagent from another tool that this one has no place for.",
      };
  }
}

/** The list's one fold; nothing for a list of only the notes or the
 * connector row (each says its own). */
export function ListMeaning({ offers, check }: { offers: readonly OfferInfo[]; check: SetupCheckInfo }): JSX.Element | null {
  const rows = offers.filter((offer) => offer.kind !== NOTES_KIND && offer.verdict !== CONNECTOR_OFFER);
  if (rows.length === 0) return null;
  return (
    <Disclosure className="text-meta" testId="setup-meaning" summary="What does this mean?">
      <div className="mt-1.5 flex flex-col gap-3 text-ink">
        {rows.map((offer) => {
          const from = origin(offer, check);
          const { text, example } = meaning(offer, check);
          const name = offer.name.charAt(0).toUpperCase() + offer.name.slice(1);
          return (
            <div key={offer.id} className="flex flex-col gap-1" data-testid="setup-meaning-row">
              <p className="font-medium">{name}</p>
              {offer.about && <p>{offer.about}</p>}
              {from && <p className="text-muted">{from}</p>}
              <p data-testid="switch-setup-consequence">{consequence(offer, check)}</p>
              <p className="text-ink-2">{text}</p>
              <p className="text-ink-2">For example: {example}</p>
            </div>
          );
        })}
        <p>
          <button type="button" className="text-accent underline underline-offset-2 hover:no-underline" onClick={() => void switchSetupOpen(SWITCHING_GUIDE_URL)}>
            Read more in the switching guide ↗
          </button>
        </p>
      </div>
    </Disclosure>
  );
}
