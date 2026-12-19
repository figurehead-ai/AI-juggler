import { useCallback, useEffect, useRef, useState, type JSX } from "react";
import { Button } from "../components/primitives";
import { errorText } from "../lib/bridge";
import { fleetDiscovered, pairingHostClose, pairingHostDecide, pairingHostOpen, pairingHostState, pairingJoinDecide, pairingJoinReset, pairingJoinStart, pairingJoinState, pairingReEnable, type PairPermission } from "../lib/ipc/link";
import type { DiscoveredMachineInfo } from "../types/generated/DiscoveredMachineInfo";
import type { PairingStateInfo } from "../types/generated/PairingStateInfo";
import { Radio } from "../components/controls";
import { keepTabInside, useDialogFocus } from "../components/form";
import { SELECTED_CARD } from "../components/controls/selected";
import { DialogFooter, DialogFrame, DialogOverlay } from "../components/DialogFrame";
import { Failure } from "./pairing/Failure";
import { StepMarks } from "../components/StepMarks";
import { LogoTile } from "../components/ToolLogo";
import { IconComputer } from "../components/icons-actions";
import { IconEye } from "../components/watches/watch-icons";
import { IconPlay } from "../components/icons-controls";
import { RadioCard, RadioCards } from "../components/controls";
import { RecommendedTag } from "../components/Pill";
import { Alert } from "../components/Alert";
import { MACHINE_WORD, THIS_MACHINE, THIS_MACHINE_IN_TEXT } from "../lib/machine-words";
import { Bar, Dot } from "../components/skeleton";

/** Which side of pairing this Mac is on. */
export type PairingMode = "host" | "join";

/**
 * AJ-E704 pairing wizard — `Find → Verify → Permissions`, three steps
 * at most, Back always available (Nielsen #5, HIG progressive
 * disclosure). Trust comes only from the code exchange plus both users
 * comparing fingerprints; discovery never implies trust.
 *
 * - **Add a machine** (host): shows a single-use 6-digit code for two
 *   minutes, and a pairing link that also carries this Mac's
 *   fingerprint.
 * - **Join a machine**: pick a machine on this network (or type an
 *   address, for machines connected by Tailscale/WireGuard) and enter
 *   its code.
 *
 * Each failure has its own words and a next action.
 */
export function PairingWizard({
  mode,
  selfLabel,
  selfFingerprint,
  onClose,
  onPaired,
}: {
  mode: PairingMode;
  selfLabel: string;
  selfFingerprint: string;
  onClose: () => void;
  onPaired: () => void;
}): JSX.Element {
  const [state, setState] = useState<PairingStateInfo | null>(null);
  const [verified, setVerified] = useState(false);
  const [permission, setPermission] = useState<PairPermission>("view");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const dialogRef = useRef<HTMLDivElement | null>(null);

  const poll = useCallback(async () => {
    try {
      const next = mode === "host" ? await pairingHostState() : await pairingJoinState();
      setState(next);
    } catch (cause) {
      setError(errorText(cause));
    }
  }, [mode]);

  // Open the host window on mount; the joiner starts on Find.
  useEffect(() => {
    let cancelled = false;
    void (async () => {
      try {
        const first = mode === "host" ? await pairingHostOpen() : await pairingJoinState();
        if (!cancelled) setState(first);
      } catch (cause) {
        if (!cancelled) setError(errorText(cause));
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [mode]);

  useEffect(() => {
    // poll: the pairing exchange is live only while this wizard is open
    const timer = window.setInterval(() => void poll(), 500);
    return () => window.clearInterval(timer);
  }, [poll]);

  // A new confirm step always starts unverified with the safe default.
  const phase = state?.phase ?? "idle";
  useEffect(() => {
    if (phase !== "confirm") {
      setVerified(false);
      setPermission("view");
    }
  }, [phase]);

  const notified = useRef(false);
  useEffect(() => {
    if (phase === "paired" && !notified.current) {
      notified.current = true;
      onPaired();
    }
    if (phase !== "paired") notified.current = false;
  }, [phase, onPaired]);

  const close = useCallback(async () => {
    try {
      if (mode === "host") {
        if (phase === "confirm") await pairingHostDecide(false, "view");
        await pairingHostClose();
      } else {
        if (phase === "confirm") await pairingJoinDecide(false, "view");
        await pairingJoinReset();
      }
    } catch {
      // Closing never blocks on an error.
    }
    onClose();
  }, [mode, phase, onClose]);

  // Esc = Cancel; focus moves into the dialog on each step.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        void close();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [close]);

  const step: 1 | 2 | 3 | "done" | "failed" =
    phase === "paired"
      ? "done"
      : phase === "failed"
        ? "failed"
        : phase === "confirm"
          ? verified
            ? 3
            : 2
          : 1;

  useEffect(() => {
    const target = dialogRef.current?.querySelector<HTMLElement>("[data-autofocus]");
    target?.focus();
  }, [step]);

  // AJ-E710 (the keyboard sweep): focus in, kept inside, and back on close.
  useDialogFocus(dialogRef);

  const decide = async (commit: boolean) => {
    setBusy(true);
    try {
      const next =
        mode === "host"
          ? await pairingHostDecide(commit, permission)
          : await pairingJoinDecide(commit, permission);
      setState(next);
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  };

  const restart = async (reEnable = false) => {
    setError(null);
    setBusy(true);
    try {
      if (reEnable) await pairingReEnable();
      if (mode === "host") setState(await pairingHostOpen());
      else {
        await pairingJoinReset();
        setState(await pairingJoinState());
      }
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  };

  const title = mode === "host" ? "Add a machine" : "Join a machine";

  return (
    <DialogOverlay ref={dialogRef} className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4">
      <DialogFrame
        className="rounded-card border border-hairline bg-surface shadow-dialog w-full max-w-[560px]"
        onKeyDown={(event) => keepTabInside(dialogRef.current, event)}
        role="dialog"
        aria-modal="true"
        aria-labelledby="pairing-title"
        data-testid="pairing-wizard"
        data-mode={mode}
        data-step={String(step)}
        bodyClassName="flex flex-col gap-4 px-5 pt-4 pb-4"
        footerClassName="flex flex-wrap items-center justify-end gap-2 px-5 py-3"
        headerClassName="px-5 pt-5"
        header={
          // AJ-E3619 (D-126 batch 1, rank 9): the dialog anatomy's icon
          // tile, title and one line, then the kit's step marks (WIZ-1).
          <div className="flex flex-col gap-3.5">
            <div className="flex items-start gap-3">
              <LogoTile icon={IconComputer} size={40} on />
              <div className="flex min-w-0 flex-col">
                <h3 id="pairing-title" className="type-section">
                  {title}
                </h3>
                <p className="type-help mt-0.5">{mode === "host" ? `Pair another ${MACHINE_WORD} with this one, directly over your network` : `Pair ${THIS_MACHINE_IN_TEXT} with another, directly over your network`}</p>
              </div>
            </div>
            <StepMarks steps={["Find", "Verify", "Permissions"]} step={typeof step === "number" ? step - 1 : step === "done" ? 3 : 0} testId="pairing-steps" />
          </div>
        }
      >

        {error && (
          <Alert level="broken">{error}</Alert>
        )}

        {step === 1 && mode === "host" && (
          <HostFind state={state} onCancel={() => void close()} />
        )}
        {step === 1 && mode === "join" && (
          <JoinFind
            state={state}
            busy={busy}
            onStart={async (target, code) => {
              setError(null);
              setBusy(true);
              try {
                setState(await pairingJoinStart(target, code));
              } catch (cause) {
                setError(errorText(cause));
              } finally {
                setBusy(false);
              }
            }}
            onCancel={() => void close()}
          />
        )}
        {step === 2 && state && (
          <Verify
            state={state}
            selfLabel={selfLabel}
            selfFingerprint={selfFingerprint}
            onBack={() => void decide(false)}
            onMatch={() => setVerified(true)}
          />
        )}
        {step === 3 && state && (
          <Permissions
            peerLabel={state.peer_label ?? "that machine"}
            permission={permission}
            busy={busy}
            onChange={setPermission}
            onBack={() => setVerified(false)}
            onPair={() => void decide(true)}
          />
        )}
        {step === "done" && state && (
          <div className="flex flex-col gap-3" data-testid="pairing-done" role="status">
            <p className="text-sm font-medium">✓ Paired with {state.peer_label}</p>
            <p className="text-xs leading-relaxed text-ink-2">
              It's listed under Paired machines and connects whenever Link is on on both
              machines. You can unpair it any time.
            </p>
            <DialogFooter>
              <Button variant="primary" onClick={() => void close()} data-autofocus>
                Done
              </Button>
            </DialogFooter>
          </div>
        )}
        {step === "failed" && state && (
          <Failure
            mode={mode}
            state={state}
            busy={busy}
            onRetry={(reEnable) => void restart(reEnable)}
            onClose={() => void close()}
          />
        )}
      </DialogFrame>
    </DialogOverlay>
  );
}


function useCountdown(until: number | null): string | null {
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    const timer = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(timer);
  }, []);
  if (until === null) return null;
  const left = Math.max(0, Math.round((until - now) / 1000));
  return `${Math.floor(left / 60)}:${String(left % 60).padStart(2, "0")}`;
}

function HostFind({
  state,
  onCancel,
}: {
  state: PairingStateInfo | null;
  onCancel: () => void;
}): JSX.Element {
  const left = useCountdown(state?.expires_at_ms ?? null);
  const [copied, setCopied] = useState(false);
  const code = state?.code ?? null;
  return (
    <div className="flex flex-col gap-3" data-testid="pairing-host-find">
      <p className="text-body text-ink-2">
        On the other {MACHINE_WORD}, open Fleet, choose <span className="font-medium text-ink">Join a machine</span>,
        pick {THIS_MACHINE_IN_TEXT} and enter this code.
      </p>
      {state?.reason === "mismatch" || state?.reason === "cancelled" ? (
        <Alert level="info" testId="pairing-notice" data-reason={state.reason}>
          {state.reason === "mismatch"
            ? "That code didn't match, so here's a new one."
            : "Pairing was cancelled on one of the machines. The code below still works."}
        </Alert>
      ) : null}
      <div className="flex flex-col items-center gap-1.5 rounded-xl bg-surface-2 py-5">
        <p
          className="font-mono text-3xl font-semibold tracking-[0.3em] text-ink"
          aria-label={code ? `Pairing code ${code.replace(/\s/g, "").split("").join(" ")}` : "Getting a code"}
          data-testid="pairing-code"
          aria-live="polite"
        >
          {code ?? "··· ···"}
        </p>
        {left !== null && (
          <p className="text-meta text-muted" data-testid="pairing-countdown">
            Works for {left}
          </p>
        )}
      </div>
      <div className="flex items-center gap-3">
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="text-body font-medium text-ink">Or send a pairing link</span>
          <span className="text-meta text-muted">It carries {THIS_MACHINE_IN_TEXT}'s fingerprint too, so the other {MACHINE_WORD} checks it for you.</span>
        </span>
        <Button
          size="sm"
          variant="secondary"
          disabled={!state?.link}
          onClick={async () => {
            if (!state?.link) return;
            await navigator.clipboard?.writeText(state.link).catch(() => null);
            setCopied(true);
            window.setTimeout(() => setCopied(false), 1500);
          }}
          data-testid="pairing-copy-link"
        >
          {copied ? "Copied" : "Copy link"}
        </Button>
      </div>
      <DialogFooter>
        <p className="mr-auto flex items-center gap-2 text-meta text-ink-2" role="status">
          <span aria-hidden="true" className="size-2 rounded-full bg-live" />
          Waiting for the other {MACHINE_WORD}…
        </p>
        <Button variant="ghost" onClick={onCancel} data-autofocus>
          Cancel
        </Button>
      </DialogFooter>
    </div>
  );
}

const PAIR_LINK = /^aijuggler-pair:v1:(\d{6}):[0-9A-Fa-f]{32}$/;

function JoinFind({
  state,
  busy,
  onStart,
  onCancel,
}: {
  state: PairingStateInfo | null;
  busy: boolean;
  onStart: (target: { instanceId: string } | { address: string }, code: string) => Promise<void>;
  onCancel: () => void;
}): JSX.Element {
  const [machines, setMachines] = useState<DiscoveredMachineInfo[] | null>(null);
  const [chosen, setChosen] = useState<string | null>(null);
  const [byAddress, setByAddress] = useState(false);
  // AJ-E710: the address field sits above its toggle, so Tab from the toggle
  // would skip it; opening it moves focus there.
  const addressRef = useRef<HTMLInputElement | null>(null);
  useEffect(() => {
    if (byAddress) addressRef.current?.focus();
  }, [byAddress]);
  const [address, setAddress] = useState("");
  const [digits, setDigits] = useState<string[]>(["", "", "", "", "", ""]);
  const [link, setLink] = useState<string | null>(null);
  const boxes = useRef<Array<HTMLInputElement | null>>([]);

  useEffect(() => {
    let alive = true;
    const load = async () => {
      try {
        const found = await fleetDiscovered();
        if (alive) setMachines(found);
      } catch {
        if (alive) setMachines([]);
      }
    };
    void load();
    const timer = window.setInterval(() => void load(), 2000);
    return () => {
      alive = false;
      window.clearInterval(timer);
    };
  }, []);

  useEffect(() => {
    if (machines && machines.length === 1 && chosen === null) setChosen(machines[0]!.instance_id);
  }, [machines, chosen]);

  const code = digits.join("");
  const complete = /^\d{6}$/.test(code);
  const target: { instanceId: string } | { address: string } | null = byAddress
    ? address.trim()
      ? { address: address.trim() }
      : null
    : chosen
      ? { instanceId: chosen }
      : null;
  const connecting = state?.phase === "connecting";

  const fill = (text: string) => {
    const trimmed = text.trim();
    const fromLink = PAIR_LINK.exec(trimmed);
    if (fromLink) {
      setLink(trimmed);
      setDigits(fromLink[1]!.split(""));
      return true;
    }
    const only = trimmed.replace(/\D/g, "");
    if (only.length === 6) {
      setLink(null);
      setDigits(only.split(""));
      boxes.current[5]?.focus();
      return true;
    }
    return false;
  };

  return (
    <form
      id="pairing-join-form"
      className="flex flex-col gap-4"
      data-testid="pairing-join-find"
      onSubmit={(event) => {
        event.preventDefault();
        if (target && complete && !busy && !connecting) void onStart(target, link ?? code);
      }}
    >
      <fieldset className="flex flex-col gap-2">
        <legend className="mb-1 text-xs font-medium">1. Choose the machine</legend>
        {!byAddress && machines === null && (
          // A search the user started: its progress said at once
          // (data-progress), over the machine rows as they land.
          <div aria-busy="true" className="flex flex-col gap-1" data-testid="pairing-looking">
            <output className="text-xs text-ink-2" data-progress="">
              Looking on this network…
            </output>
            {[0, 1].map((row) => (
              <span key={row} aria-hidden="true" className="flex h-[38px] items-center gap-2 rounded-lg border border-hairline px-3">
                <Dot size="size-4" />
                <Bar className={`h-3 ${row === 0 ? "w-32" : "w-24"}`} />
                <Bar className="ml-auto h-2 w-10" />
              </span>
            ))}
          </div>
        )}
        {!byAddress && machines !== null && machines.length === 0 && (
          <p className="rounded-lg border border-hairline px-3 py-2 text-xs leading-relaxed" data-testid="pairing-none-found">
            No machines found. Check both machines are on the same network with Link on.
          </p>
        )}
        {!byAddress && machines !== null && machines.length > 0 && (
          <div role="radiogroup" aria-label="Machines on this network" className="flex flex-col gap-1">
            {machines.map((machine, index) => (
              <label
                key={machine.instance_id}
                className={
                  "flex items-center gap-2 rounded-lg border px-3 py-2 text-sm " +
                  (chosen === machine.instance_id ? SELECTED_CARD : "border-hairline")
                }
                data-testid="pairing-machine"
              >
                <Radio
                  name="pairing-machine"
                  checked={chosen === machine.instance_id}
                  onChange={() => setChosen(machine.instance_id)}
                  data-autofocus={index === 0 ? true : undefined}
                />
                <span className="flex-1">{machine.label}</span>
                <span className="text-label text-muted">v{machine.version}</span>
              </label>
            ))}
          </div>
        )}
        {byAddress ? (
          <div className="flex flex-col gap-1">
            <label className="text-label font-medium" htmlFor="pairing-address">
              The other machine's address
            </label>
            <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
              id="pairing-address"
              ref={addressRef}
              value={address}
              onChange={(event) => setAddress(event.target.value)}
              placeholder="100.64.0.2"
              className="rounded-lg border border-hairline bg-canvas px-2.5 py-1.5 font-mono text-sm text-ink outline-none focus:border-accent/50"
              data-testid="pairing-address"
              data-autofocus
            />
            <p className="text-label leading-relaxed text-muted">
              Not on the same network? Connect your machines with Tailscale or WireGuard
              first, then enter the other machine's address. AI Juggler never relays
              through the internet.
            </p>
          </div>
        ) : null}
        <button
          type="button"
          className="self-start text-label text-accent-hi underline-offset-2 hover:underline"
          onClick={() => setByAddress((now) => !now)}
          data-testid="pairing-toggle-address"
        >
          {byAddress ? "Choose from this network instead" : "Pair by address instead (VPN)"}
        </button>
      </fieldset>

      <fieldset className="flex flex-col gap-2">
        <legend className="mb-1 text-xs font-medium">2. Enter the code it shows</legend>
        <div role="group" aria-label="Pairing code" className="flex items-center gap-1.5">
          {digits.map((digit, index) => (
            <input autoCorrect="off" autoCapitalize="off" spellCheck={false}
              key={index}
              ref={(element) => {
                boxes.current[index] = element;
              }}
              value={digit}
              inputMode="numeric"
              autoComplete="one-time-code"
              maxLength={1}
              aria-label={`Digit ${index + 1} of 6`}
              className={
                "h-10 w-9 rounded-lg border border-hairline bg-canvas text-center font-mono text-lg text-ink outline-none focus:border-accent/60 " +
                (index === 3 ? "ml-2" : "")
              }
              data-testid="pairing-digit"
              onFocus={(event) => event.target.select()}
              onPaste={(event) => {
                if (fill(event.clipboardData.getData("text"))) event.preventDefault();
              }}
              onChange={(event) => {
                const value = event.target.value;
                if (value.length > 1 && fill(value)) return;
                const next = value.replace(/\D/g, "").slice(-1);
                setLink(null);
                setDigits((now) => now.map((d, i) => (i === index ? next : d)));
                if (next && index < 5) boxes.current[index + 1]?.focus();
              }}
              onKeyDown={(event) => {
                if (event.key === "Backspace" && !digit && index > 0) {
                  boxes.current[index - 1]?.focus();
                }
                if (event.key === "ArrowLeft" && index > 0) boxes.current[index - 1]?.focus();
                if (event.key === "ArrowRight" && index < 5) boxes.current[index + 1]?.focus();
              }}
            />
          ))}
        </div>
        {link && (
          <p className="text-label text-muted" data-testid="pairing-link-pasted">
            Pairing link pasted — the other machine's fingerprint will be checked automatically.
          </p>
        )}
      </fieldset>

      {connecting && (
        <p className="text-xs text-ink-2" role="status">
          Connecting securely…
        </p>
      )}
      {/* In the fixed footer, outside the form: the Connect names its form. */}
      <DialogFooter>
        <Button variant="secondary" onClick={onCancel}>
          Cancel
        </Button>
        <Button
          type="submit"
          form="pairing-join-form"
          variant="primary"
          disabled={!target || !complete || busy || connecting}
          data-testid="pairing-connect"
        >
          Connect
        </Button>
      </DialogFooter>
    </form>
  );
}

/** AJ-E3619 (D-126 batch 1, rank 9): the two fingerprints on the inset
 * tone, side by side, the one to check first; "They match" the primary. */
function Verify({
  state,
  selfLabel,
  selfFingerprint,
  onBack,
  onMatch,
}: {
  state: PairingStateInfo;
  selfLabel: string;
  selfFingerprint: string;
  onBack: () => void;
  onMatch: () => void;
}): JSX.Element {
  return (
    <div className="flex flex-col gap-4" data-testid="pairing-verify">
      <p className="text-body text-ink-2">
        The code matched. Check it's the right {MACHINE_WORD}: Fleet on <span className="font-medium text-ink">{state.peer_label}</span> shows the
        same fingerprint under {THIS_MACHINE}.
      </p>
      <dl className="grid grid-cols-1 gap-2 @container sm:grid-cols-2">
        <div className="flex flex-col gap-1 rounded-xl bg-surface-2 px-4 py-3">
          <dt className="text-meta text-muted" data-testid="pairing-peer-label">
            {state.peer_label}
          </dt>
          <dd className="font-mono text-body tracking-wide text-ink" aria-label={`Its fingerprint ${state.peer_fingerprint ?? ""}`} data-testid="pairing-peer-fingerprint">
            {state.peer_fingerprint}
          </dd>
        </div>
        <div className="flex flex-col gap-1 rounded-xl bg-surface-2 px-4 py-3">
          <dt className="text-meta text-muted">{selfLabel} ({THIS_MACHINE_IN_TEXT})</dt>
          <dd className="font-mono text-body tracking-wide text-ink-2">{selfFingerprint}</dd>
        </div>
      </dl>
      <DialogFooter>
        <Button variant="ghost" className="mr-auto" onClick={onBack} data-testid="pairing-mismatch">
          They don't match
        </Button>
        <Button variant="primary" onClick={onMatch} data-autofocus data-testid="pairing-fingerprints-match">
          They match
        </Button>
      </DialogFooter>
    </div>
  );
}

/** AJ-E3619: the two access levels as choice cards with an icon each,
 * the safe one recommended and chosen; the primary names the outcome. */
function Permissions({
  peerLabel,
  permission,
  busy,
  onChange,
  onBack,
  onPair,
}: {
  peerLabel: string;
  permission: PairPermission;
  busy: boolean;
  onChange: (permission: PairPermission) => void;
  onBack: () => void;
  onPair: () => void;
}): JSX.Element {
  return (
    <div className="flex flex-col gap-4" data-testid="pairing-permissions">
      <p className="text-body text-ink-2">What may {peerLabel} do on {THIS_MACHINE_IN_TEXT}? You can change it or unpair any time in Fleet.</p>
      <RadioCards label={`What ${peerLabel} may do on ${THIS_MACHINE_IN_TEXT}`} value={permission} onChange={(next) => onChange(next === "control" ? "control" : "view")}>
        <RadioCard value="view" align="start" logo={<LogoTile icon={IconEye} size={40} on={permission === "view"} />} title="View only" sub={`Sees ${THIS_MACHINE_IN_TEXT}'s accounts, apps, sessions and usage; changes nothing.`} testId="pairing-permission-view">
          <span className="mt-1.5 flex">
            <RecommendedTag />
          </span>
        </RadioCard>
        <RadioCard value="control" align="start" logo={<LogoTile icon={IconPlay} size={40} on={permission === "control"} />} title="View and control" sub={`Also starts and stops work here with the launch settings already on ${THIS_MACHINE_IN_TEXT}. Never reads a sign-in.`} testId="pairing-permission-control" />
      </RadioCards>
      <DialogFooter>
        <Button variant="ghost" onClick={onBack}>
          Back
        </Button>
        <Button variant="primary" disabled={busy} onClick={onPair} data-testid="pairing-pair">
          Pair with {peerLabel}
        </Button>
      </DialogFooter>
    </div>
  );
}
