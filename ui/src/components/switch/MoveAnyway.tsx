/**
 * D-179 / 1h: the alert before "Move anyway", over a Move disabled only
 * because the app keeps its conversations in a way AI Juggler doesn't
 * know yet. It says what isn't checked, that a backup is taken first and
 * Undo puts it back exactly, that the conversation may not open there
 * until an update, and that anything running in the Apps stops. Offered
 * only when that is all that stands in the way (never for an unreadable
 * or damaged source, never without room for the backup).
 */
import type { JSX } from "react";
import type { MoveOfferInfo } from "../../lib/ipc/switch-move";
import { ConfirmSheet } from "../ConfirmSheet";
import { Fact, FactPanel } from "../FactPanel";
import { IconHistory } from "../icons-places";
import { IconMove, IconReplay } from "../icons-actions";
import { IconMessage } from "../icons-canvas";
import { sentence } from "./MoveScreen";

export function MoveAnywaySheet({
  offer,
  target,
  onCancel,
  onConfirm,
}: {
  offer: MoveOfferInfo;
  target: string;
  onCancel: () => void;
  onConfirm: () => void;
}): JSX.Element {
  const restarts = offer.app ? offer.restarts.join(" and ") : "";
  return (
    <ConfirmSheet
      idPrefix="move-anyway"
      testId="move-anyway-sheet"
      icon={IconMove}
      title={`Move to ${target} anyway?`}
      subtitle="AI Juggler hasn't checked how the app keeps this conversation now."
      action="Move anyway"
      actionTestId="move-anyway-confirm"
      busy={false}
      onCancel={onCancel}
      onConfirm={onConfirm}
      facts={
        <FactPanel label="What happens">
          <Fact icon={IconMessage} label="Not checked" testId="move-anyway-unverified">
            <span className="flex min-w-0 flex-col gap-1">
              {(offer.unverified.length > 0 ? offer.unverified : ["the way the app now keeps its conversations"]).map((line) => (
                <span key={line}>{sentence(line)}</span>
              ))}
            </span>
          </Fact>
          <Fact icon={IconHistory} label="Backup" testId="move-anyway-backup">
            A backup of every file it changes is taken first. Undo puts them all back exactly, even after the app has written to them.
          </Fact>
          <Fact icon={IconMove} label="After" testId="move-anyway-after">
            The conversation may not open on {target} until AI Juggler is updated for this app.
          </Fact>
          {restarts && (
            <Fact icon={IconReplay} label="Restarts" testId="move-anyway-restarts">
              {restarts} quit and start again: anything running in them stops.
            </Fact>
          )}
        </FactPanel>
      }
    >
      Copy is the safe way: it leaves the original untouched.
    </ConfirmSheet>
  );
}
