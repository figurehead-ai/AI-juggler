/**
 * AJ-E1204 — the recovery code, shown when Cloud backup is first turned
 * on. It is the only way a new Mac can open the backups, so the sheet
 * shows it as selectable text with Copy and Save, says plainly what
 * losing it means, and asks for "I've saved my recovery code" before
 * any backup is uploaded. Once confirmed, it is never shown again.
 */
import { useEffect, useRef, useState, type JSX } from "react";
import { errorText } from "../lib/bridge";
import { useEscapeCloses } from "../lib/use-escape-closes";
import { vaultConfirmSaved, vaultSaveCode, vaultSetup } from "../lib/ipc/vault";
import { CheckRow } from "./controls";
import { Alert } from "./Alert";
import { LogoTile } from "./ToolLogo";
import { IconShield } from "./icons";
import { IconCopy, IconFolderOpen, IconKey } from "./icons-actions";
import { DialogFrame, DialogOverlay } from "./DialogFrame";
import { Button } from "./primitives";

export function RecoveryCodeSheet({ onClose }: { onClose: (saved: boolean) => void }): JSX.Element {
  const [code, setCode] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const [note, setNote] = useState("");
  const [error, setError] = useState<string | null>(null);
  const codeRef = useRef<HTMLParagraphElement | null>(null);
  useEffect(() => {
    vaultSetup()
      .then((info) => setCode(info.code))
      .catch((cause) => setError(errorText(cause)));
  }, []);
  // Focus starts on the code once, when the sheet opens. Refocusing on
  // every change (the code arriving, the parent's new `onClose`) pulled a
  // keyboard user back from Copy or Save (0.5.6, PR #278's a11y run).
  useEffect(() => {
    codeRef.current?.focus();
  }, []);
  useEscapeCloses(() => onClose(false));
  const copy = async () => {
    if (!code) return;
    try {
      await navigator.clipboard.writeText(code);
      setNote("Copied. Paste it somewhere safe, then clear your clipboard.");
    } catch {
      setNote("Couldn't copy — select the code and copy it by hand.");
    }
  };
  const save = async () => {
    try {
      if (await vaultSaveCode()) setNote("Saved to the file you chose.");
    } catch (cause) {
      setError(errorText(cause));
    }
  };
  const done = async () => {
    try {
      await vaultConfirmSaved();
      onClose(true);
    } catch (cause) {
      setError(errorText(cause));
    }
  };
  // AJ-E3619 rank 20 (D-126 batch 3): the dialog anatomy (icon tile,
  // title, what it is); the warning a needs-you Alert at the top of the
  // body (ALR-1, ALR-2), not an amber ⚠ in a grey box; the code on the
  // inset tone with Copy and Save beside it; "I've saved it" a CheckRow
  // whose line says Start backups waits for it (TGL-2, BTN-5); one primary.
  return (
    <DialogOverlay className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm">
      <DialogFrame
        role="dialog"
        aria-modal="true"
        aria-labelledby="recovery-title"
        aria-describedby="recovery-warning"
        data-testid="recovery-sheet"
        size="M"
        className="w-full rounded-card border border-hairline bg-surface shadow-dialog"
        headerClassName="px-5 pt-5 pb-1"
        bodyClassName="flex flex-col gap-4 px-5 pt-3 pb-4"
        footerClassName="flex flex-wrap items-center justify-end gap-2 px-5 py-3"
        header={
          <div className="flex items-start gap-3">
            <LogoTile icon={IconKey} size={40} on />
            <div className="flex min-w-0 flex-col">
              <h3 id="recovery-title" className="type-section">
                Save your recovery code
              </h3>
              <p className="type-help mt-0.5">The key to your Cloud backups. Only you have it; Figurehead can't read them.</p>
            </div>
          </div>
        }
        footer={
          <>
            <Button variant="ghost" onClick={() => onClose(false)}>
              Later, no backups until then
            </Button>
            <Button variant="primary" disabled={!saved || !code} onClick={() => void done()} data-testid="recovery-done">
              Start backups
            </Button>
          </>
        }
      >
        <Alert level="needs-you" title="Keep it somewhere safe." testId="recovery-warning" id="recovery-warning">
          Without this code, a new Mac can't open your backups. We can't recover it for you.
        </Alert>
        <div className="flex flex-col gap-2">
          <p
            ref={codeRef}
            tabIndex={0}
            aria-label="Recovery code"
            className="select-all break-all rounded-xl bg-surface-2 px-4 py-3.5 text-center font-mono text-body leading-relaxed tracking-wide text-ink outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
            data-testid="recovery-code"
          >
            {code
              ? code.split("-").map((group, index, all) => (
                  // Each group (and its dash) stays on one line.
                  <span key={index} className="inline-block whitespace-nowrap">
                    {group}
                    {index < all.length - 1 ? "-" : ""}
                  </span>
                ))
              : "…"}
          </p>
          <div className="flex flex-wrap items-center gap-2">
            <Button size="sm" variant="secondary" onClick={() => void copy()} disabled={!code} data-testid="recovery-copy">
              <IconCopy width={14} height={14} />
              Copy
            </Button>
            <Button size="sm" variant="secondary" onClick={() => void save()} disabled={!code} data-testid="recovery-save">
              <IconFolderOpen width={14} height={14} />
              Save to a file…
            </Button>
            <span className="text-meta text-muted" aria-live="polite">
              {note || "A password manager or a printed copy works."}
            </span>
          </div>
        </div>
        <div className="-mx-3">
          <CheckRow icon={IconShield} title="I've saved my recovery code" help="Start backups waits for this." checked={saved} onChange={setSaved} testId="recovery-confirm" />
        </div>
        {error && <Alert level="broken">{error}</Alert>}
      </DialogFrame>
    </DialogOverlay>
  );
}
