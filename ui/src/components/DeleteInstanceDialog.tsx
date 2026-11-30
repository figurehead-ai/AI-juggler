/**
 * AJ-E1007 — deleting an Instance is separate from archiving, and there
 * is no single-click path to it: the dialog first reads exactly what
 * would be removed and what stays, and Delete permanently is a second,
 * deliberate step there: the backend refuses without the preview's
 * one-time token.
 *
 * AJ-E3619 rank 25 (D-126 batch 4): the rich-compact confirm (DLG-2,
 * PAT-DES-2): the session's own tile and name in the header, a "What
 * happens" panel (what is deleted, what stays), the least destructive way
 * offered first as an info Alert ("Archive instead", PAT-DES-4), Cancel
 * the ghost and focused first, and the kit's red-tint danger button last.
 * One session needs no typed word (the ruling on R25; bulk delete keeps
 * it, PAT-DES-5): Return never confirms, only a click or Space on Delete
 * permanently does. A refusal is an Alert.
 */
import { useEffect, useRef, useState, type JSX } from "react";
import { errorText } from "../lib/bridge";
import { instanceDelete, instanceDeletePreview } from "../lib/ipc/session-history";
import type { DeletePreviewInfo } from "../types/generated/DeletePreviewInfo";
import { DialogFrame, DialogOverlay } from "./DialogFrame";
import { Button } from "./primitives";
import { Alert } from "./Alert";
import { Fact, FactPanel } from "./FactPanel";
import { LogoTile } from "./ToolLogo";
import { IconTrash } from "./icons-actions";
import { IconShield } from "./icons";

/** A fact's value as short lines, one item each. */
function Lines({ items, testId }: { items: readonly string[]; testId: string }): JSX.Element {
  return (
    <ul className="flex flex-col gap-0.5" data-testid={testId}>
      {items.map((line) => (
        <li key={line}>{line}</li>
      ))}
    </ul>
  );
}

export function DeleteInstanceDialog({
  sessionId,
  name,
  onArchive,
  onClose,
}: {
  sessionId: string;
  /** its project and App, as the row says them. */
  name?: string;
  /** archive it instead (absent once it is archived). */
  onArchive?: () => void;
  onClose: (deleted: boolean) => void;
}): JSX.Element {
  const [preview, setPreview] = useState<DeletePreviewInfo | null>(null);
  const [error, setError] = useState<string | null>(null);
  const dialogRef = useRef<HTMLDivElement | null>(null);
  useEffect(() => {
    instanceDeletePreview(sessionId)
      .then(setPreview)
      .catch((cause) => setError(errorText(cause)));
  }, [sessionId]);
  useEffect(() => {
    // Cancel first: the safe way is the one Return takes.
    dialogRef.current?.querySelector<HTMLElement>("[data-testid='delete-cancel']")?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [preview, onClose]);
  const armed = preview !== null && preview.token !== null;
  const run = async () => {
    if (!preview?.token) return;
    try {
      await instanceDelete(sessionId, preview.token);
      onClose(true);
    } catch (cause) {
      setError(errorText(cause));
    }
  };
  return (
    <DialogOverlay className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm">
      <DialogFrame
        frameRef={dialogRef}
        size="M"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="delete-title"
        aria-describedby="delete-what"
        data-testid="delete-dialog"
        className="rounded-card border border-hairline bg-surface shadow-dialog"
        headerClassName="px-5 pt-5 pb-1"
        bodyClassName="flex flex-col gap-3 px-5 pt-3 pb-4"
        footerClassName="flex justify-end gap-2 px-5 py-3"
        header={
          <div className="flex items-start gap-3">
            <LogoTile icon={IconTrash} size={40} />
            <div className="flex min-w-0 flex-col">
              <h3 id="delete-title" className="type-section">
                Delete this session?
              </h3>
              <p className="type-help mt-0.5">
                {name ?? preview?.account_label ?? ""} · Can't be undone
              </p>
            </div>
          </div>
        }
        footer={
          <>
            <Button variant="ghost" onClick={() => onClose(false)} data-testid="delete-cancel">
              Cancel
            </Button>
            {!preview?.refused && (
              <Button
                variant="danger"
                disabled={!armed}
                onClick={() => void run()}
                // Return never confirms a delete; a click or Space does.
                onKeyDown={(event) => event.key === "Enter" && event.preventDefault()}
                data-testid="delete-go"
              >
                Delete permanently
              </Button>
            )}
          </>
        }
      >
        {preview?.refused ? (
          <Alert level="needs-you" testId="delete-refused">
            {preview.refused}
          </Alert>
        ) : (
          preview && (
            <>
              <div id="delete-what">
                <FactPanel label="What happens">
                  <Fact icon={IconTrash} label="Deletes">
                    <Lines items={preview.removes} testId="delete-removes" />
                  </Fact>
                  <Fact icon={IconShield} label="Keeps" tone="done">
                    <Lines items={preview.keeps} testId="delete-keeps" />
                  </Fact>
                </FactPanel>
              </div>
              {onArchive && (
                <Alert
                  level="info"
                  testId="delete-archive-instead"
                  actions={
                    <Button size="sm" variant="secondary" onClick={onArchive} data-testid="delete-archive">
                      Archive instead
                    </Button>
                  }
                >
                  Only want it out of the way? Archived, it leaves this list and can come back.
                </Alert>
              )}
            </>
          )
        )}
        {error && (
          <Alert level="broken" live="alert">
            {error}
          </Alert>
        )}
      </DialogFrame>
    </DialogOverlay>
  );
}
