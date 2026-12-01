/**
 * AJ-E1206 — Fleet › Your Macs on Figurehead. With Fleet discovery on,
 * your other linked Macs are listed by name. Pairing one needs no code,
 * but it does need you: compare the two fingerprints on both Macs and
 * confirm on each. A key from the directory is only a candidate, so this
 * Mac pins it only after you confirm here, and the two connect only after
 * the other Mac confirms this one too. Paired this way, a Mac starts at
 * View and is labelled "via your Figurehead account".
 */
import { useCallback, useEffect, useState, type JSX } from "react";
import { Card } from "./primitives";
import { errorText } from "../lib/bridge";
import { figureheadStatus } from "../lib/ipc/figurehead";
import { fleetAccountMacs, fleetAccountPin } from "../lib/ipc/cloud-backup";
import type { AccountMacInfo } from "../types/generated/AccountMacInfo";
import type { AccountMacsInfo } from "../types/generated/AccountMacsInfo";
import { CheckRow } from "./controls";
import { Button } from "./primitives";
import { Alert } from "./Alert";
import { LogoTile } from "./ToolLogo";
import { IconComputer } from "./icons-actions";
import { IconShield } from "./icons";
import { DialogFrame, DialogOverlay } from "./DialogFrame";
import { MACHINE_WORD, THIS_MACHINE } from "../lib/machine-words";

const STATE_WORDS: Record<string, string> = {
  not_paired: "Not paired",
  waiting: "Confirmed here — waiting for it to confirm this Mac",
  paired: "Paired via your Figurehead account",
  no_key: "Can't pair this way — use a pairing code",
};

export function AccountMacsCard({
  onPaired,
  onShown,
}: {
  onPaired?: () => void;
  onShown?: (shown: boolean) => void;
}): JSX.Element | null {
  const [on, setOn] = useState(false);
  const [info, setInfo] = useState<AccountMacsInfo | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [comparing, setComparing] = useState<AccountMacInfo | null>(null);
  const load = useCallback(() => {
    fleetAccountMacs()
      .then((next) => {
        setInfo(next);
        setError(null);
      })
      .catch((cause) => setError(errorText(cause)));
  }, []);
  useEffect(() => {
    void figureheadStatus()
      .then((status) => {
        const discovery = status.features.find((f) => f.key === "fleetDiscovery");
        const enabled = Boolean(discovery?.on && discovery.access === "included");
        setOn(enabled);
        onShown?.(enabled);
        if (enabled) load();
      })
      .catch(() => setOn(false));
  }, [load, onShown]);
  // Never faster than once a minute (the backend caches the same way).
  useEffect(() => {
    if (!on) return;
    const timer = window.setInterval(load, 60_000);
    return () => window.clearInterval(timer);
  }, [on, load]);
  if (!on) return null;
  return (
    <Card className="flex flex-col gap-2 p-4" data-testid="account-macs">
      <h3 className="text-sm font-semibold">Your Macs on Figurehead</h3>
      <p className="text-label text-muted">
        Linked to your account, found without a code. Figurehead only lists them — your Macs still connect directly to
        each other, and only after you compare fingerprints on both.
      </p>
      {error && (
        <p role="alert" className="text-label text-ink">
          {error}
        </p>
      )}
      {info && info.macs.length === 0 && <p className="text-label text-muted">No other Mac is linked to your account yet.</p>}
      <ul className="flex flex-col gap-1.5">
        {info?.macs.map((mac) => (
          <li key={mac.device_id} className="flex flex-wrap items-center gap-2 text-label" data-testid="account-mac">
            <span className="min-w-0 flex-1">
              <span className="font-medium text-ink">{mac.name || "A Mac"}</span>
              <span className="text-muted"> · {STATE_WORDS[mac.state] ?? mac.state}</span>
            </span>
            {mac.state === "not_paired" && (
              <Button size="sm" variant="secondary" onClick={() => setComparing(mac)} data-testid="account-mac-compare">
                Compare and pair…
              </Button>
            )}
          </li>
        ))}
      </ul>
      {comparing && info && (
        <CompareSheet
          mac={comparing}
          thisFingerprint={info.this_fingerprint}
          onClose={(paired) => {
            setComparing(null);
            if (paired) {
              load();
              onPaired?.();
            }
          }}
        />
      )}
    </Card>
  );
}

function CompareSheet({
  mac,
  thisFingerprint,
  onClose,
}: {
  mac: AccountMacInfo;
  thisFingerprint: string;
  onClose: (paired: boolean) => void;
}): JSX.Element {
  const [match, setMatch] = useState(false);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);
  const pair = async () => {
    if (!mac.fingerprint) return;
    try {
      await fleetAccountPin(mac.device_id, mac.fingerprint);
      onClose(true);
    } catch (cause) {
      setError(errorText(cause));
    }
  };
  return (
    <DialogOverlay className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm">
      <DialogFrame
        role="dialog"
        aria-modal="true"
        aria-labelledby="compare-title"
        data-testid="account-compare"
        // AJ-E3619 (D-126 batch 1, rank 9): the dialog anatomy (icon
        // tile, title, one line), the fingerprints on the inset tone, the
        // risk as one info Alert, the confirmation as a CheckRow, and the
        // kit's buttons: ghost Cancel, the one primary naming its outcome.
        className="w-full max-w-[560px] rounded-card border border-hairline bg-surface shadow-dialog"
        headerClassName="px-5 pt-5 pb-1"
        bodyClassName="flex flex-col gap-4 px-5 pt-3 pb-4"
        footerClassName="flex flex-wrap items-center justify-end gap-2 px-5 py-3"
        header={
          <div className="flex items-start gap-3">
            <LogoTile icon={IconComputer} size={40} on />
            <div className="flex min-w-0 flex-col">
              <h3 id="compare-title" className="type-section">
                Pair with {mac.name || `the other ${MACHINE_WORD}`}
              </h3>
              <p className="type-help mt-0.5">Found through your Figurehead account; your Macs still connect directly</p>
            </div>
          </div>
        }
        footer={
          <>
            <Button variant="ghost" onClick={() => onClose(false)}>
              Cancel
            </Button>
            <Button variant="primary" disabled={!match} onClick={() => void pair()} data-testid="compare-pair">
              Pair with {mac.name || `the other ${MACHINE_WORD}`}
            </Button>
          </>
        }
      >
        <p className="text-body text-ink-2">
          Open Fleet on {mac.name || `the other ${MACHINE_WORD}`} too. Both {MACHINE_WORD}s show these two fingerprints: check they match, then confirm on each.
        </p>
        <dl className="grid grid-cols-1 gap-2 sm:grid-cols-2">
          <div className="flex flex-col gap-1 rounded-xl bg-surface-2 px-4 py-3">
            <dt className="text-meta text-muted">{THIS_MACHINE}</dt>
            <dd className="select-all font-mono text-body text-ink" data-testid="compare-this">
              {thisFingerprint}
            </dd>
          </div>
          <div className="flex flex-col gap-1 rounded-xl bg-surface-2 px-4 py-3">
            <dt className="text-meta text-muted">{mac.name || `The other ${MACHINE_WORD}`}, from your account</dt>
            <dd className="select-all font-mono text-body text-ink" data-testid="compare-other">
              {mac.fingerprint}
            </dd>
          </div>
        </dl>
        <Alert level="info">If they don't match, don't pair: someone may have changed your account's list.</Alert>
        <div className="-mx-3">
          <CheckRow icon={IconShield} title="Both fingerprints match on both Macs" help="It starts at View only; you can allow more later in Fleet." checked={match} onChange={setMatch} testId="compare-match" />
        </div>
        {error && <Alert level="broken">{error}</Alert>}
      </DialogFrame>
    </DialogOverlay>
  );
}
