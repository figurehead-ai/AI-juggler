/**
 * AJ-E3619 (D-126, the d126 `addacct` mock): Add an app's "More tools".
 * The card in the chooser's grid says what is behind it ("2 not on this
 * computer · 1 service"), and only shows when something is (D-127); its
 * view lists the tools not on this computer, each with its install page,
 * and (AJ-E1601) the services that answer for the tools here, each added
 * with its key.
 */
import type { JSX } from "react";
import { listWords } from "../lib/account-terms";
import { Button } from "../components/primitives";
import { IconArrowRight } from "../components/bot/bot-icons";
import { ToolLogo } from "../components/ToolLogo";
import { Section } from "../components/Section";
import { RadioCard, RadioCards, RowList } from "../components/controls";

import { IconPlus } from "../components/icons-actions";
import { IconChevronRight } from "../components/icons-controls";
import { providerDisplayName } from "../lib/providers";
import { THIS_MACHINE_IN_TEXT } from "../lib/machine-words";
import type { ProviderInstallData } from "../lib/ipc/providers";
import type { ServiceInfo } from "../lib/ipc/services";

/** What the card says is behind it. */
function behind(notHere: number, services: number): string {
  const parts = [notHere > 0 ? `${notHere} not on ${THIS_MACHINE_IN_TEXT}` : null, services === 1 ? "1 service" : services > 1 ? `${services} services` : null];
  return parts.filter(Boolean).join(" · ");
}

/** The card in the chooser's grid that opens More tools: not a choice
 * (no mark), a quieter fill, a chevron. */
export function MoreToolsCard({ notHere, services, onOpen }: { notHere: number; services: number; onOpen: () => void }): JSX.Element {
  return (
    <button
      type="button"
      onClick={onOpen}
      className="flex w-full min-w-0 items-center gap-3.5 rounded-card bg-surface-2 px-4 py-3.5 text-left outline-none transition-colors hover:bg-hover focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ink-2"
      data-testid="add-more-toggle"
    >
      <span aria-hidden="true" className="flex size-10 shrink-0 items-center justify-center rounded-[10px] bg-surface-3 text-ink-2">
        <IconPlus width={18} height={18} />
      </span>
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span className="text-body font-semibold text-ink">More tools</span>
        <span className="text-meta text-ink-2">{behind(notHere, services)}</span>
      </span>
      <IconChevronRight aria-hidden="true" width={16} height={16} className="shrink-0 text-muted" />
    </button>
  );
}

/** More tools' view: the tools to install, and the services.
 *
 * AJ-E3619 rank 23 (D-126 batch 4): the services are the chooser's own
 * RadioCards (rank 3's), each its letter squircle at 40 (no logo is
 * bundled, D-38), the first chosen; the dialog's foot carries the one
 * primary, "Continue with <service>", where each row had its own
 * "Add with its key…" (RC-1, BTN-1). */
export function AddProviderMore({ notHere, services, chosen, onChoose }: { notHere: ProviderInstallData[]; services: ServiceInfo[]; chosen: string | null; onChoose: (id: string) => void }): JSX.Element {
  return (
    <div className="flex flex-col gap-6" data-testid="add-more">
      {notHere.length > 0 && (
        <Section title={`Not on ${THIS_MACHINE_IN_TEXT}`} help="Install one, then add it here">
          <RowList label={`Not on ${THIS_MACHINE_IN_TEXT}`}>
            {notHere.map((row) => (
              <div key={row.provider} className="flex min-w-0 items-center gap-3 rounded-[10px] px-3 py-2" data-testid="provider-install" data-provider={row.provider}>
                <ToolLogo tool={row.provider} kind={row.kind === "desktop" ? "desktop" : "cli"} size={32} />
                <span className="min-w-0 flex-1 text-body font-medium text-ink">{row.display_name}</span>
                <a href={row.install_url} target="_blank" rel="noreferrer" className="shrink-0 rounded text-meta font-medium text-accent-hi outline-none underline-offset-2 hover:underline focus-visible:ring-2 focus-visible:ring-accent/60">
                  Install {row.display_name} ↗
                </a>
              </div>
            ))}
          </RowList>
        </Section>
      )}
      {services.length > 0 && (
        <Section title="Through another service" help="A subscription that answers for your tools; you paste its key once" testId="add-through-service">
          <RadioCards label="Through another service" value={chosen} onChange={onChoose} columns={2}>
            {services.map((row) => (
              <RadioCard
                key={row.service.id}
                value={row.service.id}
                logo={<ToolLogo tool={row.service.id} name={row.service.name} size={40} />}
                title={row.service.name}
                sub={`For ${listWords(row.tools.map((tool) => providerDisplayName(tool.tool)))} · by ${row.vendor}`}
                testId="service-card"
              />
            ))}
          </RadioCards>
        </Section>
      )}
    </div>
  );
}

/** More tools' foot: Back, and the one primary continuing with the
 * service chosen (AJ-E3619 rank 23). */
export function MoreFoot({ service, onBack, onContinue }: { service: ServiceInfo | null; onBack: () => void; onContinue: (id: string) => void }): JSX.Element {
  return (
    <>
      <Button variant="ghost" onClick={onBack} data-testid="add-more-back">
        Back
      </Button>
      {service && (
        <Button variant="primary" onClick={() => onContinue(service.service.id)} data-testid="service-continue">
          Continue with {service.service.name}
          <IconArrowRight aria-hidden="true" width={16} height={16} />
        </Button>
      )}
    </>
  );
}
