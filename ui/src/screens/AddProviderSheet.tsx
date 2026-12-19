import { LogoTile, ToolLogo } from "../components/ToolLogo";
import { useEffect, useRef, useState } from "react";
import { Button } from "../components/primitives";
import { IconJuggler } from "../components/icons";
import { IconClose } from "../components/icons-controls";
import { IconArrowRight, IconLock } from "../components/bot/bot-icons";
import { funnelStep } from "../lib/funnel";
import { providersDiscover, type ProviderInstallData } from "../lib/ipc/providers";
import type { AccountInfo } from "../types/generated/AccountInfo";
import { FOUND_UNCHECKED, toolFound, versionUnchecked } from "../lib/providers";
import { servicesList, type ServiceInfo } from "../lib/ipc/services";
import { lazyNamed } from "../lib/lazy";
import { RadioCard, RadioCards } from "../components/controls";
import { DialogFrame, DialogOverlay, wrapTab } from "../components/DialogFrame";
import { AddProviderMore, MoreFoot, MoreToolsCard } from "./AddProviderMore";
import { THIS_MACHINE_IN_TEXT } from "../lib/machine-words";
import { IconBone, TextBone } from "../components/skeleton";

const ServiceAccountSheet = lazyNamed(() => import("./accounts/ServiceAccountSheet"), "ServiceAccountSheet");

/**
 * AJ-E306 flow (c), folded into Add an app (D-25 stage 4, AJ-E1023):
 * when more than one tool is installed, Add an app first asks which
 * tool it is for. Choosing one hands it to the Add flow (find → bring in
 * or a fresh app → sign in), which keeps flow (c) within 4 clicks.
 *
 * AJ-E3619 (D-126, the d126 `addacct` mock): the tools on this computer
 * as cards in two columns, each its own logo (read at run time), what is
 * installed in a line, the first chosen; the one primary "Continue with
 * <tool>" (RC-1, BTN-1). A desktop app states its one-at-a-time limit
 * on its card, before it is chosen (Req.3). A tool whose install couldn't
 * be checked is faded with why and Check again (RC-6). "More tools"
 * (AJ-E1601's services, and the tools not on this computer with their
 * install pages) is a card that opens its own view, only when it holds
 * something (D-127).
 */
/** The service chosen in More tools, else the first offered. */
function serviceOf(offered: readonly ServiceInfo[], chosen: string | null): ServiceInfo | null {
  return offered.find((row) => row.service.id === chosen) ?? offered[0] ?? null;
}

export function AddProviderSheet({
  onClose,
  onChoose,
  onServiceAdded,
}: {
  onClose: () => void;
  onChoose: (provider: string) => void;
  /** AJ-E1601: an account through another service was added (its
   * profiles). Without it, services aren't offered. */
  onServiceAdded?: (profiles: AccountInfo[]) => void;
}) {
  const [installs, setInstalls] = useState<ProviderInstallData[] | null>(null);
  const [services, setServices] = useState<ServiceInfo[]>([]);
  const [serviceFor, setServiceFor] = useState<string | null>(null);
  const [chosen, setChosen] = useState<string | null>(null);
  const [more, setMore] = useState(false);
  const [serviceChosen, setServiceChosen] = useState<string | null>(null);
  const frameRef = useRef<HTMLDivElement | null>(null);
  // The parent passes a new onClose on every render (App re-renders on
  // its clock and on every session event): keep the latest in a ref so
  // the effects below run once, and focus never jumps back to the frame.
  const onCloseRef = useRef(onClose);
  onCloseRef.current = onClose;
  // A modal dialog (WCAG 2.4.3): focus moves in once, Tab stays inside,
  // Escape closes it, and focus goes back to what opened it.
  useEffect(() => {
    const opener = document.activeElement as HTMLElement | null;
    frameRef.current?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        onCloseRef.current();
        return;
      }
      if (event.key !== "Tab" || !frameRef.current) return;
      if (!frameRef.current.contains(document.activeElement) || document.activeElement === frameRef.current) {
        const first = frameRef.current.querySelector<HTMLElement>(REACH);
        if (first) {
          event.preventDefault();
          first.focus();
        }
        return;
      }
      wrapTab(event, frameRef.current, REACH);
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
      if (opener && opener.isConnected) opener.focus();
    };
  }, []);

  const discover = () => void providersDiscover().then(setInstalls);
  useEffect(() => {
    funnelStep("c-add-provider", "open");
    void providersDiscover().then(setInstalls);
    void servicesList().then(setServices, () => setServices([]));
  }, []);

  const rows = installs ?? [];
  // Found counts, even when its version couldn't be read (0.0.11).
  const ready = rows.filter(toolFound);
  // Its install couldn't be checked: the user can try again (RC-6).
  const unchecked = rows.filter((row) => row.status === "probe_failed" && !row.binary);
  const notHere = rows.filter((row) => row.status === "not_installed" && row.install_url);
  const offered = onServiceAdded ? services : [];
  const pick = chosen ?? ready[0]?.provider ?? null;
  const pickName = ready.find((row) => row.provider === pick)?.display_name ?? "";
  // AJ-E3619 rank 23 (D-126 batch 4): More tools' service, the first
  // chosen, continued from the foot.
  const service = serviceOf(offered, serviceChosen);

  // AJ-E1601: a service picked under More tools opens its own sheet;
  // closing it comes back here.
  if (serviceFor && onServiceAdded) {
    return <ServiceAccountSheet serviceId={serviceFor} onClose={() => setServiceFor(null)} onAdded={onServiceAdded} />;
  }

  return (
    <DialogOverlay role="dialog" aria-modal="true" aria-label="Add an app: which tool?" ref={frameRef} tabIndex={-1} className="fixed inset-0 z-50 flex items-center justify-center bg-canvas/70 p-4 outline-none backdrop-blur-sm">
      <DialogFrame
        size="M-cards"
        className="rounded-card bg-surface shadow-dialog inset-ring-1 inset-ring-hairline"
        headerClassName="flex items-start gap-3 px-6 pb-1.5 pt-5"
        header={
          <>
            <LogoTile icon={IconJuggler} size={32} on />
            <div className="flex min-w-0 flex-1 flex-col gap-0.5">
              <h2 className="type-section leading-8">{more ? "More tools" : "Add an app"}</h2>
              <p className="text-meta text-ink-2">{more ? `Tools not on ${THIS_MACHINE_IN_TEXT}, and services that answer for yours.` : "Which tool is it for? You sign in with that tool's own sign-in."}</p>
            </div>
            <button type="button" onClick={onClose} aria-label="Close" title="Close" className="-mr-1.5 flex size-8 shrink-0 items-center justify-center rounded-lg text-muted outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60" data-testid="provider-close">
              <IconClose aria-hidden="true" width={16} height={16} />
            </button>
          </>
        }
        bodyClassName="px-6 pb-5 pt-4"
        bodyTestId="provider-cards"
        footerClassName="flex flex-wrap items-center gap-2 !border-divider px-6 py-3.5"
        footer={
          <>
            <p className="mr-auto flex min-w-0 items-center gap-2 text-meta text-muted">
              <IconLock aria-hidden="true" width={14} height={14} className="shrink-0" />
              AI Juggler never sees your password.
            </p>
            {more ? (
              <MoreFoot service={service} onBack={() => setMore(false)} onContinue={setServiceFor} />
            ) : (
              <>
                <Button variant="ghost" onClick={onClose} data-testid="provider-cancel">
                  Cancel
                </Button>
                {pick && (
                  <Button
                    variant="primary"
                    onClick={() => {
                      funnelStep("c-add-provider", "choose");
                      onChoose(pick);
                    }}
                    data-testid="provider-continue"
                  >
                    Continue with {pickName}
                    <IconArrowRight aria-hidden="true" width={16} height={16} />
                  </Button>
                )}
              </>
            )}
          </>
        }
      >
        {installs === null && (
          // The tool cards as they land, two to a row: each its logo, its
          // name and its line (the standing loading rule).
          <output aria-label="Checking which tools this computer has" aria-busy="true" className="grid grid-cols-2 gap-2.5" data-testid="add-provider-loading">
            <span className="sr-only">Checking which tools this computer has</span>
            {[0, 1, 2, 3].map((card) => (
              <span key={card} aria-hidden="true" className="flex items-center gap-3 rounded-card bg-surface-2 p-3.5">
                <IconBone size="size-10" />
                <span className="flex min-w-0 flex-1 flex-col">
                  <TextBone size="body" width={card % 2 === 0 ? "w-1/2" : "w-2/5"} />
                  <TextBone size="meta" width="w-3/4" />
                </span>
              </span>
            ))}
          </output>
        )}
        {installs !== null && more && <AddProviderMore notHere={notHere} services={offered} chosen={service?.service.id ?? null} onChoose={setServiceChosen} />}
        {installs !== null && !more && (
          <div className="flex flex-col gap-3">
            <RadioCards label="Which tool" value={pick} onChange={setChosen} columns={2}>
              {[...ready, ...unchecked].map((row) => (
                <ToolCard key={row.provider} row={row} />
              ))}
              {(notHere.length > 0 || offered.length > 0) && <MoreToolsCard notHere={notHere.length} services={offered.length} onOpen={() => setMore(true)} />}
            </RadioCards>
            {unchecked.length > 0 && (
              <button type="button" onClick={discover} className="self-start rounded text-meta font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" data-testid="provider-check-again">
                Check again
              </button>
            )}
          </div>
        )}
      </DialogFrame>
    </DialogOverlay>
  );
}

/** What the keyboard can reach in the dialog, for its Tab wrap. */
const REACH = "button:not(:disabled), a[href], input[type='radio']:checked:not(:disabled), [tabindex]:not([tabindex='-1'])";

/** One tool on this computer: its logo, what is installed, and a desktop
 * app's one-at-a-time limit. */
function ToolCard({ row }: { row: ProviderInstallData }) {
  const desktop = row.kind === "desktop";
  const found = toolFound(row);
  const state = !found ? "Couldn't check what's installed" : versionUnchecked(row) ? FOUND_UNCHECKED : `Installed · ${desktop ? "desktop app" : "CLI"}`;
  return (
    <div className="contents" data-testid="provider-card" data-provider={row.provider} data-status={row.status} data-kind={row.kind ?? "terminal"}>
      <RadioCard
        value={row.provider}
        logo={<ToolLogo tool={row.provider} kind={desktop ? "desktop" : "cli"} size={40} />}
        title={row.display_name}
        sub={<span data-testid="provider-state">{state}</span>}
        disabled={!found}
        reason={found ? undefined : `AI Juggler couldn't check it on ${THIS_MACHINE_IN_TEXT}. Check again once it's installed.`}
        testId="provider-choose"
      >
        {/* The backend's note names how AI Juggler tracks it; here, what
            that means for the user (Req.3, before it is chosen). */}
        {desktop && row.single_instance_note && <span className="text-label text-muted">One account at a time: one session at a time with this app.</span>}
      </RadioCard>
    </div>
  );
}
