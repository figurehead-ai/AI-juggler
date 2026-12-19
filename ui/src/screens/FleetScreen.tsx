import { FleetPeersEmpty } from "../components/FleetPeersEmpty";
import { statusWords } from "../lib/status-words";
import { providerDisplayName } from "../lib/providers";
import { Page } from "../components/Page";
import { ClockSkewNote, ConnectionChip, SyncChip } from "../components/FleetChips";
import { AccountMacsCard } from "../components/AccountMacsCard";
import { useCallback, useEffect, useRef, useState, type JSX } from "react";
import { Button, Card, Chip } from "../components/primitives";
import { IconFleet, IconShield } from "../components/icons";
import { IconComputer, IconKey, IconReplay } from "../components/icons-actions";
import { IconLeave } from "../components/icons-menu";
import { Fact, FactPanel } from "../components/FactPanel";
import { MACHINE_WORD, THIS_MACHINE, THIS_MACHINE_IN_TEXT } from "../lib/machine-words";
import { PairingWizard, type PairingMode } from "./PairingWizard";
import { errorText } from "../lib/bridge";
import { fleetPeers } from "../lib/ipc/fleet";
import { fleetRemote, fleetSetPermission } from "../lib/ipc/fleet-remote";
import { fleetDivergences } from "../lib/ipc/fleet-switch";
import { linkSetEnabled, linkStatus } from "../lib/ipc/link";
import { fleetResetIdentity, fleetResetTrust, fleetSelf, fleetSetLabel, fleetUnpair } from "../lib/ipc/fleet";
import { refreshPairedMacs } from "../lib/paired-macs";
import type { DivergenceRecordInfo } from "../types/generated/DivergenceRecordInfo";
import type { RemoteMachineInfo } from "../types/generated/RemoteMachineInfo";
import type { LinkStatusInfo } from "../types/generated/LinkStatusInfo";
import type { FleetPeerInfo } from "../types/generated/FleetPeerInfo";
import type { FleetPermission } from "../lib/ipc/fleet-remote";
import type { FleetSelfInfo } from "../types/generated/FleetSelfInfo";
import { MachineUsageCard } from "../components/MachineUsage";
import { ThisMacCard } from "../components/FleetThisMac";
import { Disclosure, Radio, SwitchBox } from "../components/controls";
import { SELECTED_CARD } from "../components/controls/selected";
import { DialogFrame, DialogOverlay } from "../components/DialogFrame";
import { ConfirmSheet } from "../components/ConfirmSheet";
import { ButtonBone, TextBone, TextLines } from "../components/skeleton";

/**
 * Fleet (beta) — AJ-E702: this Mac's machine identity and the machines
 * paired with it (ADR-0013 architecture contract). The fingerprint is
 * what you compare when pairing; Unpair and Reset identity are
 * confirmed in a sheet that names what changes.
 *
 * AJ-E704: Link is off by default — while off this Mac is neither
 * visible to nor reachable from other machines. With Link on, "Add a
 * machine" shows a pairing code and "Join a machine" enters one
 * (`PairingWizard`).
 */
export function FleetScreen({
  onInspectRemote,
  onOpenHome,
}: {
  /** AJ-E1524: set while no account is in — the empty list points back to
   * the welcome on Home. */
  onOpenHome?: () => void;
  /** AJ-E705: open a paired machine (or an Instance on it) in the inspector. */
  onInspectRemote?: (machineId: string, instanceId: string | null) => void;
} = {}): JSX.Element {
  const [self, setSelf] = useState<FleetSelfInfo | null>(null);
  // 0.5.8 (#36/#37): no "Find your Macs through your Figurehead account"
  // chip: Find my Macs is unshipped, so Fleet never offers it.
  const [peers, setPeers] = useState<FleetPeerInfo[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [confirm, setConfirm] = useState<
    | { kind: "unpair"; peer: FleetPeerInfo }
    | { kind: "reset-identity" }
    | { kind: "reset-trust" }
    | null
  >(null);
  const [busy, setBusy] = useState(false);
  const [link, setLink] = useState<LinkStatusInfo | null>(null);
  const [linkBusy, setLinkBusy] = useState(false);
  const [wizard, setWizard] = useState<PairingMode | null>(null);
  const [remote, setRemote] = useState<RemoteMachineInfo[]>([]);
  const [divergences, setDivergences] = useState<DivergenceRecordInfo[]>([]);
  const [access, setAccess] = useState<FleetPeerInfo | null>(null);

  const refresh = useCallback(async () => {
    try {
      const [info, list, status] = await Promise.all([fleetSelf(), fleetPeers(), linkStatus()]);
      setSelf(info);
      setPeers(list);
      // AJ-E805 R3: what reads the paired Macs' reports counts them again.
      refreshPairedMacs();
      setLink(status);
      setError(null);
      // Last-known rows are shown even with Link off (AJ-E708: kept in
      // this Mac's replica, labelled as last known).
      setRemote(await fleetRemote().catch(() => []));
      setDivergences(await fleetDivergences().catch(() => []));
    } catch (cause) {
      setError(errorText(cause));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  // Connection chips stay honest while Link is on.
  useEffect(() => {
    if (!link?.enabled) return;
    const timer = window.setInterval(() => void refresh(), 3000);
    return () => window.clearInterval(timer);
  }, [link?.enabled, refresh]);

  const toggleLink = async () => {
    setLinkBusy(true);
    try {
      setLink(await linkSetEnabled(!link?.enabled));
      await refresh();
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setLinkBusy(false);
    }
  };
  const onPaired = useCallback(() => void refresh(), [refresh]);

  const run = async (action: () => Promise<unknown>) => {
    setBusy(true);
    try {
      await action();
      await refresh();
      setConfirm(null);
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  };

  // Nothing paired yet: one centred column (the review of 0.1.5: a wide
  // window was mostly empty), the picture of pairing first.
  const unpaired = peers.length === 0 && remote.length === 0 && self?.trust !== "broken";
  return (
    <Page
      title="Fleet"
      width={unpaired ? "reading" : "wide"}
      badge={<Chip tone="neutral">Beta</Chip>}
      subtitle="Your other Macs in one place, paired by a code and connected directly over your network. Your sign‑ins never leave a Mac."
      testId="fleet-screen"
      actions={
        <div className="flex flex-wrap items-center gap-2">
          {/* Off, they say why beside them (the review of 0.1.4: they
              looked broken). */}
          {!link?.enabled && link !== null && <span className="text-meta text-muted" data-testid="fleet-actions-why">Turn Link on to pair</span>}
          <Button
            size="sm"
            variant="secondary"
            disabled={!link?.enabled || self?.trust === "broken"}
            onClick={() => setWizard("join")}
            data-testid="fleet-join"
          >
            Join a machine…
          </Button>
          <Button
            size="sm"
            variant="primary"
            disabled={!link?.enabled || self?.trust === "broken"}
            onClick={() => setWizard("host")}
            data-testid="fleet-add"
          >
            Add a machine…
          </Button>
        </div>
      }
    >
      {error && (
        <Card className="border-danger/30 bg-danger-soft p-4 text-body text-danger" role="alert">
          {error}
        </Card>
      )}
      <div className={unpaired ? "flex flex-col gap-grid" : "grid items-start gap-grid xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]"} data-layout={unpaired ? "unpaired" : "paired"}>
      <div className="flex min-w-0 flex-col gap-grid">
      <Card className="flex flex-wrap items-center gap-3 p-card" data-testid="fleet-link">
        {/* The kit's one switch (TGL-1, AJ-E3610: was a button of its own). */}
        <SwitchBox
          checked={link?.enabled ?? false}
          aria-labelledby="fleet-link-label"
          aria-describedby="fleet-link-detail"
          disabled={link === null || linkBusy}
          onChange={() => void toggleLink()}
          data-testid="fleet-link-switch"
        />
        <div className="min-w-0 flex-1">
          <p id="fleet-link-label" className="text-section font-semibold text-ink">
            Link {link?.enabled ? "on" : "off"}
          </p>
          <p id="fleet-link-detail" className="text-meta text-ink-2" data-testid="fleet-link-detail">
            {link?.enabled
              ? `Paired machines can connect to this Mac (port ${link.port ?? "—"}); machines on this network see an unnamed entry until you pair.`
              : "This Mac isn't visible to, or reachable from, other machines. Turn Link on to pair or connect."}
          </p>
          {link?.error && (
            <p className="mt-1 text-label text-warning" role="status" data-testid="fleet-link-error">
              {link.error}
            </p>
          )}
        </div>
      </Card>


      {self?.trust === "broken" && (
        <Card
          className="flex flex-col gap-2 p-4"
          role="alert"
          data-testid="fleet-trust-broken"
        >
          <p className="text-sm font-medium">⚠ Trust broken — re-pair required</p>
          <p className="text-xs leading-relaxed text-ink-2">
            The list of paired machines failed its integrity check, so AI Juggler isn't
            trusting any of them. Nothing connects until you reset trust and pair again.
          </p>
          {self.trust_reason && (
            <Disclosure className="text-label text-muted" summary="Details">
              <p className="mt-1">{self.trust_reason}</p>
            </Disclosure>
          )}
          <Button
            size="sm"
            variant="secondary"
            className="self-start"
            onClick={() => setConfirm({ kind: "reset-trust" })}
            data-testid="fleet-reset-trust"
          >
            Reset trust…
          </Button>
        </Card>
      )}

      <Card className="flex flex-col gap-3 p-card" data-testid="fleet-peers">
        <div className="flex items-center gap-2">
          <IconFleet width={16} height={16} className="text-muted" />
          <h3 className="text-section font-semibold text-ink">Paired machines</h3>
        </div>
        {peers.length === 0 ? (
          <FleetPeersEmpty onOpenHome={onOpenHome} selfLabel={self?.label} linkOn={link?.enabled ?? false} />
        ) : (
          <>
          {peers
            .filter((peer) => peer.connection === "degraded" || peer.connection === "offline")
            .map((peer) => (
              <div
                key={`banner-${peer.machine_id}`}
                // D-117 (AJ-E3610): a note on the surface's tone, no edge,
                // its glyph quiet (a degraded link L1, offline plain).
                className="flex flex-wrap items-center gap-2 rounded-lg bg-surface-2 px-3 py-2 text-xs"
                role="status"
                data-testid="fleet-connection-banner"
                data-state={peer.connection}
                data-level={peer.connection === "degraded" ? 1 : 0}
              >
                <span aria-hidden="true" className="text-muted">{peer.connection === "degraded" ? "◐" : "○"}</span>
                <span className="min-w-0 flex-1">
                  <span className="font-medium">{peer.label}</span>
                  {" — "}
                  {peer.connection === "degraded"
                    ? (peer.connection_detail ?? "telemetry only until both Macs are updated")
                    : peer.last_seen_ms !== null
                      ? `offline, last seen ${new Date(peer.last_seen_ms).toLocaleString()}`
                      : "offline"}
                </span>
                <Button size="sm" variant="secondary" onClick={() => void refresh()}>
                  Retry
                </Button>
                <Button
                  size="sm"
                  variant="secondary"
                  onClick={() => setConfirm({ kind: "unpair", peer })}
                  aria-label={`Unpair ${peer.label}`}
                >
                  Unpair…
                </Button>
              </div>
            ))}
          {/* D-117 round 2 (AJ-E3610): the Macs apart by space, no rules;
              the name and fingerprint on a line of their own. */}
          <ul className="flex flex-col gap-3">
            {peers.map((peer) => (
              <li
                key={peer.machine_id}
                className="flex flex-wrap items-center gap-x-3 gap-y-2 py-2.5"
                data-testid="fleet-peer"
              >
                <div className="min-w-0 basis-full">
                  <p className="text-sm font-medium">{peer.label}</p>
                  <p className="font-mono text-label text-muted">{peer.fingerprint}</p>
                </div>
                <ConnectionChip peer={peer} />
                <SyncChip
                  peer={peer}
                  diverged={divergences.filter((row) => row.machine_id === peer.machine_id).length}
                />
                <Chip tone="neutral">
                  {peer.permission === "control" && peer.ask_each_time
                    ? "View + control · asks each time"
                    : peer.permission_label}
                </Chip>
                <Button
                  size="sm"
                  variant="ghost"
                  onClick={() => setAccess(peer)}
                  data-testid="fleet-access"
                >
                  Access…{" "}<span className="sr-only">for {peer.label} on this Mac</span>
                </Button>
                {peer.paired_via === "account" && (
                  <span className="text-label text-muted">via your Figurehead account</span>
                )}
                {!peer.pairing_unfinished && (
                  <span className="text-label text-muted">
                    {peer.last_seen_ms === null
                      ? "Not seen yet"
                      : `Last seen ${new Date(peer.last_seen_ms).toLocaleString()}`}
                  </span>
                )}
                {onInspectRemote && (
                  <Button
                    size="sm"
                    variant="secondary"
                    onClick={() => onInspectRemote(peer.machine_id, null)}
                    aria-label={`Inspect ${peer.label}`}
                    data-testid="fleet-inspect"
                  >
                    Inspect
                  </Button>
                )}
                <Button
                  size="sm"
                  variant="secondary"
                  onClick={() => setConfirm({ kind: "unpair", peer })}
                  aria-label={`Unpair ${peer.label}`}
                  data-testid="fleet-unpair"
                >
                  Unpair…
                </Button>
                {peer.pairing_unfinished && (
                  // Its own line in the row: the longer note never squeezes
                  // the fingerprint.
                  <div className="flex basis-full flex-wrap items-center gap-3">
                    <span
                      className="text-label text-muted"
                      role="status"
                      data-testid="fleet-pairing-unfinished"
                    >
                      Pairing may not have finished on {peer.label}. Pair again to be sure.
                    </span>
                    <Button
                      size="sm"
                      variant="ghost"
                      disabled={!link?.enabled || self?.trust === "broken"}
                      onClick={() => setWizard("host")}
                      data-testid="fleet-pair-again"
                    >
                      Pair again<span className="sr-only"> with {peer.label}</span>
                    </Button>
                  </div>
                )}
                <ClockSkewNote
                  label={peer.label}
                  skewMs={remote.find((entry) => entry.machine_id === peer.machine_id)?.clock_skew_ms ?? null}
                />
                <RemoteInstances
                  machine={remote.find((entry) => entry.machine_id === peer.machine_id) ?? null}
                  onInspect={(instanceId) => onInspectRemote?.(peer.machine_id, instanceId)}
                />
              </li>
            ))}
          </ul>
          </>
        )}
      </Card>

      <AccountMacsCard />
      </div>

      <div className="flex min-w-0 flex-col gap-grid">
      {self === null ? (
        // This computer's card as it lands: its heading, its name with Rename,
        // its line, and its facts (the standing loading rule).
        <output className="block" aria-label={`Loading ${THIS_MACHINE_IN_TEXT}`} aria-busy="true" data-testid="fleet-this-mac-loading">
        <Card className="flex flex-col gap-4 p-card">
          <span className="sr-only">Loading {THIS_MACHINE_IN_TEXT}</span>
          <span aria-hidden="true" className="flex flex-col">
            <TextBone size="section" width="w-24" />
            <span className="mt-0.5 flex items-center gap-2">
              <TextBone size="body" width="w-40" />
              <ButtonBone width="w-16" />
            </span>
            <TextBone size="meta" width="w-3/5" className="mt-0.5" />
          </span>
          <span aria-hidden="true" className="flex flex-col gap-2">
            <TextLines lines={2} size="meta" />
          </span>
        </Card>
        </output>
      ) : (
        <ThisMacCard
          self={self}
          linkOn={link?.enabled ?? false}
          onRename={(label) => run(() => fleetSetLabel(label))}
          onResetIdentity={() => setConfirm({ kind: "reset-identity" })}
        />
      )}
      <MachineUsageCard />
      </div>
      </div>

      {wizard !== null && self !== null && (
        <PairingWizard
          mode={wizard}
          selfLabel={self.label}
          selfFingerprint={self.fingerprint}
          onPaired={onPaired}
          onClose={() => {
            setWizard(null);
            void refresh();
          }}
        />
      )}

      {access !== null && (
        <AccessSheet
          peer={access}
          busy={busy}
          onCancel={() => setAccess(null)}
          onSave={(permission, ask) =>
            void run(async () => {
              await fleetSetPermission(access.machine_id, permission, ask);
              setAccess(null);
            })
          }
        />
      )}

      {confirm !== null && (
        <ConfirmSheet
          idPrefix="fleet-confirm"
          testId="fleet-confirm"
          actionTestId="fleet-confirm-action"
          busy={busy}
          title={
            confirm.kind === "unpair"
              ? `Unpair ${confirm.peer.label}?`
              : confirm.kind === "reset-identity"
                ? "Reset this Mac's identity?"
                : "Reset trust?"
          }
          action={
            confirm.kind === "unpair"
              ? `Unpair ${confirm.peer.label}`
              : confirm.kind === "reset-identity"
                ? "Reset identity"
                : "Reset trust"
          }
          onCancel={() => setConfirm(null)}
          // AJ-E3619 ranks 15 and 25 (D-126 batches 2 and 4): the compact
          // confirm: the computer's tile, a line naming it, one sentence,
          // and what ends, what stays and the way back.
          icon={IconComputer}
          subtitle={
            confirm.kind === "unpair"
              ? `${confirm.peer.permission_label} · paired ${confirm.peer.paired_via === "code" ? "with a code" : "through your account"}`
              : THIS_MACHINE
          }
          facts={
            <FactPanel label="What happens">
              <Fact icon={IconLeave} label="Ends">
                {confirm.kind === "unpair" ? `${confirm.peer.label} stops connecting to ${THIS_MACHINE_IN_TEXT} and leaves your Fleet board` : `Every paired ${MACHINE_WORD} stops connecting to this one`}
              </Fact>
              {confirm.kind === "reset-identity" && (
                <Fact icon={IconKey} label="Changes">
                  {THIS_MACHINE}'s identity and fingerprint
                </Fact>
              )}
              <Fact icon={IconShield} label="Stays" tone="done">
                The sessions, apps and history on each {MACHINE_WORD}
              </Fact>
              <Fact icon={IconReplay} label="Way back">
                {confirm.kind === "unpair" ? `Pair ${confirm.peer.label} again with a new code` : `Pair each ${MACHINE_WORD} again with a new code`}
              </Fact>
            </FactPanel>
          }
          onConfirm={() =>
            void run(() =>
              confirm.kind === "unpair"
                ? fleetUnpair(confirm.peer.machine_id)
                : confirm.kind === "reset-identity"
                  ? fleetResetIdentity()
                  : fleetResetTrust(),
            )
          }
        >
          {confirm.kind === "unpair"
            ? `${confirm.peer.label} will no longer connect to ${THIS_MACHINE_IN_TEXT}.`
            : confirm.kind === "reset-identity"
              ? `${THIS_MACHINE} gets a new identity, and every paired ${MACHINE_WORD} is removed.`
              : `Every paired ${MACHINE_WORD} is removed.`}
        </ConfirmSheet>
      )}
    </Page>
  );
}

/** AJ-E705: a connected machine's Instances, one click from the
 * inspector. Nothing is shown for a machine that hasn't reported. AJ-E708:
 * a machine that is away keeps its last-known rows, labelled as such. */
function RemoteInstances({
  machine,
  onInspect,
}: {
  machine: RemoteMachineInfo | null;
  onInspect: (instanceId: string) => void;
}): JSX.Element | null {
  if (!machine || machine.instances.length === 0) return null;
  const lastKnown = machine.freshness !== "live";
  const asOf = machine.last_heard_ms ?? machine.synced_at_ms;
  return (
    <>
    {lastKnown && (
      <p className="w-full pl-1 text-label text-muted" data-testid="fleet-last-known">
        Last known{asOf !== null ? ` · as of ${new Date(asOf).toLocaleString()}` : ""} — may have changed since.
      </p>
    )}
    <ul className="flex w-full flex-col gap-1 pl-1" aria-label={`Sessions on ${machine.label}${lastKnown ? " (last known)" : ""}`} data-testid="fleet-remote-instances">
      {machine.instances.map((row) => (
        <li key={row.id}>
          <button
            type="button"
            className="flex w-full flex-wrap items-center gap-2 rounded-lg border border-hairline px-2.5 py-1.5 text-left text-xs hover:border-accent/40"
            onClick={() => onInspect(row.id)}
            data-testid="fleet-remote-instance"
          >
            <span className="font-medium">{row.account_label}</span>
            <span className="text-muted">{providerDisplayName(row.provider)}</span>
            {row.project_name && <span className="text-muted">· {row.project_name}</span>}
            {row.model && <span className="text-muted">· {row.model}</span>}
            <span className="flex-1" />
            <Chip tone="neutral">{lastKnown ? `was ${statusWords(row.status).toLowerCase()}` : statusWords(row.status)}</Chip>
          </button>
        </li>
      ))}
    </ul>
    </>
  );
}

/** The sheet's choices: the three permissions, control split by "ask". */
type AccessChoice = "none" | "view" | "ask" | "control";

/** AJ-E709: what a paired machine may do on THIS Mac. Changed only here
 * — the click on this Mac is the confirmation; a console can never raise
 * its own access (ADR-0013). */
export function AccessSheet({
  peer,
  busy,
  onCancel,
  onSave,
}: {
  peer: FleetPeerInfo;
  busy: boolean;
  onCancel: () => void;
  onSave: (permission: FleetPermission, askEachTime: boolean) => void;
}): JSX.Element {
  const initial: AccessChoice =
    peer.permission === "control" ? (peer.ask_each_time ? "ask" : "control") : peer.permission === "no_access" ? "none" : "view";
  const [choice, setChoice] = useState<AccessChoice>(initial);
  const cancelRef = useRef<HTMLButtonElement | null>(null);
  useEffect(() => {
    const previous = document.activeElement as HTMLElement | null;
    cancelRef.current?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onCancel();
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
      previous?.focus?.();
    };
  }, [onCancel]);
  const options: Array<{ id: AccessChoice; title: string; body: string }> = [
    { id: "none", title: "No access", body: `${peer.label} sees nothing of this computer and can't act here. It stays paired, so you can let it back in here.` },
    { id: "view", title: "View only", body: `${peer.label} can see this Mac's accounts, apps, sessions and usage — it can't change anything.` },
    {
      id: "ask",
      title: "View + control, ask each time",
      body: `${peer.label} can ask to start, stop and switch sessions here, bring them forward and stop left-behind processes, using launch settings already on ${THIS_MACHINE_IN_TEXT}. It never reads your sign-ins. Each request waits for you to allow it here.`,
    },
    {
      id: "control",
      title: "View + control",
      body: `${peer.label} can start, stop and switch sessions here, bring them forward and stop left-behind processes, using launch settings already on ${THIS_MACHINE_IN_TEXT}. It never reads your sign-ins.`,
    },
  ];
  return (
    <DialogOverlay className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4">
      <DialogFrame
        className="rounded-card border border-hairline bg-surface shadow-dialog w-full max-w-md"
        role="dialog"
        aria-modal="true"
        aria-labelledby="fleet-access-title"
        data-testid="fleet-access-sheet"
        bodyClassName="flex flex-col gap-3 px-5 pt-3 pb-3"
        footerClassName="px-5 pt-3 pb-5"
        footer={
          <div className="flex justify-end gap-2">
            <Button ref={cancelRef} size="sm" variant="secondary" onClick={onCancel}>
              Cancel
            </Button>
            <Button
              size="sm"
              variant="primary"
              disabled={busy || choice === initial}
              onClick={() => onSave(choice === "none" ? "no_access" : choice === "view" ? "view" : "control", choice === "ask")}
              data-testid="fleet-access-save"
            >
              Change on this Mac
            </Button>
          </div>
        }
        headerClassName="px-5 pt-5"
        header={
          <p id="fleet-access-title" className="text-sm font-semibold">
            What may {peer.label} do on this Mac?
          </p>
        }
      >
        <div role="radiogroup" aria-labelledby="fleet-access-title" className="flex flex-col gap-2">
          {options.map((option) => (
            <label
              key={option.id}
              className={
                "flex items-start gap-2.5 rounded-lg border px-3 py-2.5 " +
                (choice === option.id ? SELECTED_CARD : "border-hairline")
              }
              data-testid={`fleet-access-${option.id}`}
            >
              <Radio
                name="fleet-access"
                className="mt-0.5"
                checked={choice === option.id}
                onChange={() => setChoice(option.id)}
              />
              <span className="flex flex-col gap-0.5">
                <span className="text-sm font-medium">{option.title}</span>
                <span className="text-label leading-relaxed text-muted">{option.body}</span>
              </span>
            </label>
          ))}
        </div>
        <p className="text-label text-muted">
          Only this Mac can change this. {peer.label} sees the change within half a minute.
        </p>
      </DialogFrame>
    </DialogOverlay>
  );
}
