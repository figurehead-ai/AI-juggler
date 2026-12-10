/**
 * Settings › Desktop apps: "Bring the exact window to the front", the
 * Accessibility and System Events access Go to it uses, asked for here.
 * Once macOS needs AI Juggler to reopen to see a grant, it says so and
 * offers Reopen, as first run does (0.5.4 H32).
 */
import { useEffect, useState, type JSX } from "react";
import { Button, Chip } from "../../components/primitives";
import { IconWindow } from "../../components/icons-places";
import { errorText } from "../../lib/bridge";
import { osAccessList, osAccessOpenSettings, osAccessRequest } from "../../lib/ipc/settings";
import { accessCard, reopenApp, watchAccess } from "../../lib/osAccess";
import type { OsAccessInfo } from "../../types/generated/OsAccessInfo";
import type { ReopenBlockInfo } from "../../types/generated/ReopenBlockInfo";
import { THIS_MACHINE_IN_TEXT } from "../../lib/machine-words";
import { SettingRow } from "./parts";

/** The exact window: Accessibility (and System Events), asked for here. */
export function ExactWindowRow(): JSX.Element {
  const [entry, setEntry] = useState<OsAccessInfo | null>(null);
  // 0.5.8: "Not on this Mac" only once the list says so; "Checking…" while
  // it loads, and no chip (the error instead) when it can't be read.
  const [read, setRead] = useState<"loading" | "done" | "failed">("loading");
  const [error, setError] = useState<string | null>(null);
  // 0.5.4 H32: macOS sees a new grant only after AI Juggler reopens; first
  // run says so and offers Reopen, and so does this row now.
  const [reopenBlock, setReopenBlock] = useState<ReopenBlockInfo | null>(null);
  const reopen = (anyway: boolean) => {
    setError(null);
    void reopenApp(anyway).then(setReopenBlock, (cause) => setError(errorText(cause)));
  };
  useEffect(() => {
    const load = () =>
      void osAccessList().then(
        (list) => {
          setEntry(list.find((item) => item.id === "focus") ?? null);
          setRead("done");
        },
        (cause: unknown) => {
          setRead((now) => (now === "done" ? now : "failed"));
          setError(errorText(cause));
        },
      );
    load();
    return watchAccess(load);
  }, []);
  const card = entry ? accessCard(entry) : null;
  const act = () => {
    if (!entry || !card?.primary) return;
    setError(null);
    const step = card.primary.action === "request" ? osAccessRequest(entry.id) : osAccessOpenSettings(entry.id).then(() => osAccessList());
    void step.then((list) => setEntry(list.find((item) => item.id === "focus") ?? null), (cause) => setError(errorText(cause)));
  };
  return (
    <SettingRow icon={IconWindow}
      title="Bring the exact window to the front"
      // 0.5.1 F23: setup asks for these two on two cards; this row is On
      // when both are, from the same reads.
      description="Go to it brings the session's own window forward, not just its app. The system asks you to allow Accessibility and control of System Events; without them, you pick the window."
      testId="desktop-exact-window"
      control={
        entry === null ? (
          read === "loading" ? (
            <Chip tone="neutral">Checking…</Chip>
          ) : read === "done" ? (
            <Chip tone="neutral">{`Not on ${THIS_MACHINE_IN_TEXT}`}</Chip>
          ) : null
        ) : card?.state === "allowed" ? (
          <Chip tone="neutral"><span aria-hidden="true" className="text-success">✓</span>On</Chip>
        ) : card?.state === "reopen" ? (
          <Button size="sm" variant="secondary" onClick={() => reopen(false)} data-testid="desktop-exact-window-reopen">
            Reopen AI Juggler
          </Button>
        ) : (
          <Button size="sm" variant="secondary" onClick={act} data-testid="desktop-exact-window-setup">
            {card?.primary?.action === "request" ? "Set up…" : "Open System Settings"}
          </Button>
        )
      }
    >
      {card?.state === "reopen" && card.note && (
        <span className="text-meta text-ink-2" data-testid="desktop-exact-window-reopen-note">
          {card.note}
        </span>
      )}
      {card?.state === "reopen" && reopenBlock && (
        <span className="flex flex-wrap items-center gap-3 text-meta" role="alert" data-testid="desktop-exact-window-reopen-block">
          <span className="text-ink">{reopenBlock.reason}</span>
          {reopenBlock.can_reopen_anyway && (
            <Button size="sm" variant="secondary" onClick={() => reopen(true)}>
              Reopen anyway
            </Button>
          )}
        </span>
      )}
      {error && (
        <span className="text-xs text-danger" role="alert">
          {error}
        </span>
      )}
    </SettingRow>
  );
}
