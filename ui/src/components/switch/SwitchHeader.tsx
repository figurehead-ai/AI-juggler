/**
 * 0.5.0 (D-142, DESIGN-SYSTEM §8): every switch dialog's fixed header, on
 * every step and phase: an icon tile, the title, the conversation and
 * where it is now, a from → to strip with each side's logo (the one
 * picture of what happens), and a wizard's step marks under it.
 */
import { useState, type JSX, type ReactNode, type SVGProps } from "react";
import type { PreflightInfoData } from "../../lib/ipc/switch-preflight";
import type { MoveOfferInfo } from "../../lib/ipc/switch-move";
import { appShortOf, cliAppName, sessionAppName } from "../../lib/app-name";
import { IconProfiles, IconStateHandover } from "../icons";
import { LogoTile, ToolLogo } from "../ToolLogo";
import { toolSpec } from "../../lib/tools";
import { destinationsOf, type Destination } from "./WhereChoice";
import { LoadingState } from "../LoadingState";
import { useLoadDeadline, type LoadState } from "../../lib/loading";
import { Bone } from "../skeleton";

type Icon = (props: SVGProps<SVGSVGElement>) => JSX.Element;

/** One side of the strip: its logo and its name. */
export interface Side {
  name: string;
  logo: ReactNode;
}

export function SwitchHeader({
  icon,
  title,
  sub,
  from,
  to,
  marks,
  testId,
  titleTestId,
  stripTestId,
}: {
  icon: Icon;
  title: string;
  /** The conversation and where it is now. */
  sub: string;
  from: Side;
  to: Side;
  /** A wizard's step marks. */
  marks?: ReactNode;
  testId: string;
  titleTestId: string;
  stripTestId: string;
}): JSX.Element {
  return (
    <div className="flex flex-col gap-3" data-testid={testId}>
      <div className="flex items-start gap-3">
        <LogoTile icon={icon} size={40} on />
        <div className="flex min-w-0 flex-col gap-0.5">
          <h2 className="type-section" data-testid={titleTestId}>
            {title}
          </h2>
          <p className="type-help truncate" title={sub}>
            {sub}
          </p>
        </div>
      </div>
      <div className="flex min-w-0 flex-wrap items-center gap-2 text-meta font-medium text-ink" data-testid={stripTestId}>
        <span className="inline-flex min-w-0 items-center gap-2 rounded-full bg-surface-2 py-1 pr-3 pl-1">
          {from.logo}
          <span className="truncate">{from.name}</span>
        </span>
        <svg aria-hidden="true" width="40" height="12" viewBox="0 0 40 12" className="shrink-0 text-faint">
          <path d="M1 6h36M32 1.5 37 6l-5 4.5" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
        <span className="sr-only">to</span>
        <span className="inline-flex min-w-0 items-center gap-2 rounded-full bg-accent-soft py-1 pr-3 pl-1">
          {to.logo}
          <span className="truncate">{to.name}</span>
        </span>
      </div>
      {marks}
    </div>
  );
}

/** A copy switch's source side as an App with its logo (DESIGN-SYSTEM §8).
 * F94 (the AJ-E2317 class): the App it is in, by its id, as its row is (a
 * desktop App's Code tab conversation is that App's, open or not); a check
 * that names none goes by where it is open, else its CLI App. */
export function sourceSideOf(preflight: PreflightInfoData | null): { sourceTool: string | null; sourceDesktop: boolean; sourceHost: string | undefined; fromName: string } {
  const source = preflight?.source_account ?? "this account";
  const sourceTool = preflight?.source_tool || null;
  const sourceId = preflight?.source_app_id ?? null;
  const openOutside = Boolean(sourceTool && preflight?.source_outside && preflight.source_app && preflight.source_app === toolSpec(sourceTool).desktop_app);
  const sourceDesktop = sourceId ? sourceId.startsWith("app:") : openOutside;
  const named = preflight?.source_app_name || null;
  const fromName = named ?? (sourceTool ? sessionAppName({ kind: sourceDesktop ? "desktop" : "cli", provider: sourceTool, account_label: source }) : source);
  return { sourceTool, sourceDesktop, sourceHost: sourceDesktop && sourceId ? sourceId.split(":")[1] : undefined, fromName };
}

/** The two Apps by name ("Claude app · Work"), where a Move offer names
 * both (it lists the one the conversation is on, then the other); else
 * the switch's own labels. */
export function placeNames(offer: Pick<MoveOfferInfo, "restarts">, source: string, target: string): { from: string; to: string } {
  const [from, to] = offer.restarts.length === 2 ? offer.restarts : [];
  return { from: from ?? source, to: to ?? target };
}

/** J36 (0.5.5, DLG-11): where a switch goes, named once for the whole
 * dialog: the App by its full name (the strip's chip, Move's title) and
 * by its short name, its profile as the rail shortens it (the copy's
 * title, "Ready to switch to …" and the last button), so the title, the
 * chip and the button name one target in the same terms. Move names the
 * App its offer restarts (`moveTo`); a copy the App picked in the list
 * (AJ-E213): a desktop App's own name, else the tool's CLI App on the
 * target's folder. Before the check answers, the target alone. */
export function switchTarget(preflight: Pick<PreflightInfoData, "target_tool" | "destinations"> | null, target: string, destination: Destination, moveTo?: string | null): { app: string; name: string } {
  const desktop = preflight && destination === "desktop" ? destinationsOf(preflight).desktop : null;
  const tool = preflight?.target_tool || null;
  const app = moveTo || desktop?.name || (tool ? cliAppName(tool, target) : target);
  return { app, name: appShortOf(app) || target };
}

/** The switch dialog's target (`switchTarget`) and its title: Move's
 * "Continue on <App>" where moving applies, else "Switch to <name>", as
 * `FlowHeader` draws it. */
export function flowTarget(offer: Pick<MoveOfferInfo, "restarts"> | null, preflight: PreflightInfoData | null, target: string, destination: Destination): { app: string; name: string; title: string } {
  const moveTo = offer && preflight ? placeNames(offer, "", target).to : null;
  const named = switchTarget(preflight, target, destination, moveTo);
  return { ...named, title: moveTo ? `Continue on ${named.app}` : `Switch to ${named.name}` };
}

/** A copy switch's header (the switch's own, where Move doesn't apply):
 * "Switch to Personal", the conversation and the account it is on now,
 * and from → to, the App it continues in (`switchTarget`). */
function CopyHeader({ preflight, target, destination, marks }: { preflight: PreflightInfoData | null; target: string; destination: Destination; marks?: ReactNode }): JSX.Element {
  const desktop = preflight && destination === "desktop" ? destinationsOf(preflight).desktop : null;
  const tool = preflight?.target_tool ?? null;
  const { app: to, name } = switchTarget(preflight, target, destination);
  const { sourceTool, sourceDesktop, sourceHost, fromName } = sourceSideOf(preflight);
  return (
    <SwitchHeader
      icon={IconStateHandover}
      title={`Switch to ${name}`}
      sub={`${preflight?.source_title ?? "This conversation"} · now on ${fromName}`}
      from={{ name: fromName, logo: sourceTool ? <ToolLogo tool={sourceTool} kind={sourceDesktop ? "desktop" : "cli"} appId={sourceHost} size={24} /> : <LogoTile icon={IconProfiles} size={24} /> }}
      to={{ name: to, logo: tool ? <ToolLogo tool={tool} kind={destination === "desktop" ? "desktop" : "cli"} appId={desktop?.app_id} size={24} /> : <LogoTile icon={IconProfiles} size={24} on /> }}
      marks={marks}
      testId="switch-copy-header"
      titleTestId="switch-title"
      stripTestId="switch-strip"
    />
  );
}

/** The last check's answer: kept while a phase that holds none (the
 * switch running) shows. */
export function useLastCheck(checked: PreflightInfoData | null): PreflightInfoData | null {
  const [seen, setSeen] = useState<PreflightInfoData | null>(checked);
  // Kept as it changes (React's "adjusting state on a prop change").
  if (checked && checked !== seen) setSeen(checked);
  return checked ?? seen;
}

/** The switch dialog's header: Move's "Continue on <App>" where moving
 * applies, else the copy's. */
export function FlowHeader({ move, marks, target, preflight, destination }: { move: { offer: unknown; header: (marks: ReactNode, target: string, preflight: PreflightInfoData) => ReactNode }; marks: ReactNode; target: string; preflight: PreflightInfoData | null; destination: Destination }): JSX.Element {
  if (move.offer && preflight) return <>{move.header(marks, target, preflight)}</>;
  return <CopyHeader preflight={preflight} target={target} destination={destination} marks={marks} />;
}

/** While the check runs (EMP-2, never a blank body): the words, and the
 * summary panel's shape where its facts will be, only while it reads
 * (AJ-E1552: LoadingState), "Still loading…" after 3 s; a check that
 * failed says so with Retry; one with nothing to say has its own words.
 * The switch flow shows it while its check reads (its failure is the
 * flow's own failed step). */
export function Checking({ target, state = "loading", failed, onRetry = () => {} }: { target: string; state?: LoadState; failed?: string; onRetry?: () => void }): JSX.Element {
  const { slow } = useLoadDeadline(state === "loading", `the switch to ${target}`, { timeoutMs: Number.POSITIVE_INFINITY });
  return (
    <LoadingState
      state={state}
      slow={slow}
      what={`the check of the switch to ${target}`}
      failed={failed}
      onRetry={onRetry}
      skeleton={
        <div className="flex flex-col gap-4" aria-busy="true" data-testid="switch-checking">
          {/* The switch the user just asked for, said at once: an action's
              own progress (data-progress), beside the check's skeleton. */}
          <p className="text-body text-ink-2" data-testid="switch-preflighting" data-progress="">
            Checking the switch to {target}…
          </p>
          <div aria-hidden="true" className="flex flex-col gap-3 rounded-card bg-accent-soft px-4 py-4">
            {[72, 88, 64].map((width) => (
              <Bone key={width} className="h-3 rounded-full" style={{ width: `${width}%` }} />
            ))}
          </div>
        </div>
      }
      empty={
        <p className="text-body text-ink-2" data-testid="switch-check-empty">
          Nothing to check for the switch to {target}.
        </p>
      }
    >
      {null}
    </LoadingState>
  );
}
