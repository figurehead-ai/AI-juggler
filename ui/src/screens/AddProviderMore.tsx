/**
 * AJ-E3619 (D-126, the d126 `addacct` mock): Add an app's "More tools".
 * The card in the chooser's grid says what is behind it ("2 not on this
 * computer · 1 service"), and only shows when something is (D-127); its
 * view lists the tools not on this computer, each with its install page,
 * and (AJ-E1601) the services that answer for the tools here, each added
 * with its key.
 */
import type { JSX } from "react";
import { ToolLogo } from "../components/ToolLogo";
import { LetterMark } from "../components/ToolMark";
import { Button } from "../components/primitives";
import { Section } from "../components/Section";
import { RowList } from "../components/controls";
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

/** More tools' view: the tools to install, and the services. */
export function AddProviderMore({ notHere, services, onService }: { notHere: ProviderInstallData[]; services: ServiceInfo[]; onService: (id: string) => void }): JSX.Element {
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
          <RowList label="Through another service">
            {services.map((row) => (
              <div key={row.service.id} className="flex min-w-0 items-center gap-3 rounded-[10px] px-3 py-2" data-testid="service-card" data-service={row.service.id}>
                <span aria-hidden="true" className="flex size-8 shrink-0 items-center justify-center rounded-lg bg-surface-3 text-ink-2">
                  <LetterMark name={row.service.name} size={16} />
                </span>
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="text-body font-medium text-ink">{row.service.name}</span>
                  <span className="text-meta text-muted">For {row.tools.map((tool) => providerDisplayName(tool.tool)).join(", ")}</span>
                </span>
                <Button size="sm" variant="secondary" onClick={() => onService(row.service.id)} data-testid="service-choose">
                  Add with its key…
                </Button>
              </div>
            ))}
          </RowList>
        </Section>
      )}
    </div>
  );
}
