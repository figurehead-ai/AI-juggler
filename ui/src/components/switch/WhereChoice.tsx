/**
 * Where the switched conversation continues. 0.3.5 offered two choices
 * here, Desktop and CLI, under one folder's row; AJ-E213 makes every App
 * a row of its own in the switch list (a Claude app profile, a CLI
 * folder), so the App picked there decides it: a desktop App's row
 * continues in that App, a CLI App's in a terminal. This step only says
 * where (one line, the App's logo and name), and the last button names it
 * ("Switch to Desktop").
 */
import type { JSX } from "react";
import type { PreflightInfoData, SwitchExecutedData } from "../../lib/ipc/switch-preflight";
import { parseSourceKey } from "../../lib/ipc/conversations";
import { markOpening } from "../../lib/just-opened";
import type { DestinationsInfo } from "../../types/generated/DestinationsInfo";
import { toolSpec } from "../../lib/tools";
import { Section } from "../Section";
import { ToolLogo } from "../ToolLogo";

export type Destination = "desktop" | "cli";

/** What the preflight says; a backend that predates 0.3.5 offers CLI. */
export function destinationsOf(preflight: Pick<PreflightInfoData, "destinations">): DestinationsInfo {
  const info = preflight.destinations;
  if (!info) return { suggested: "cli", desktop: null, desktop_why_not: null, cli_why_not: null };
  // A backend before 0.4 sends no cli_why_not.
  return { ...info, cli_why_not: info.cli_why_not ?? null };
}

/** AJ-E213: where a switch continues, from the row picked: a desktop
 * App's (its place id) in that App, a CLI App's in a terminal. */
export function destinationOf(targetPlaceId: string | null | undefined): Destination {
  return targetPlaceId ? "desktop" : "cli";
}

/** The user-facing name of a destination. */
export function destinationName(destination: Destination): string {
  return destination === "desktop" ? "Desktop" : "CLI";
}

/** The last button: where it goes ("Switch to CLI anyway" when the
 * target is out of room or low). */
export function switchLabel(destination: Destination, risky: boolean): string {
  return `Switch to ${destinationName(destination)}${risky ? " anyway" : ""}`;
}

/** AJ-E213 R3: where it continues, said (never chosen here): the App
 * picked in the list, its logo and name; a desktop App not running says
 * AI Juggler starts it. When the App can't take it now (gone from the
 * account since the list was read), why, on its face (RC-6). */
export function WhereLine({ preflight, destination }: { preflight: PreflightInfoData; destination: Destination }): JSX.Element {
  const info = destinationsOf(preflight);
  const spec = toolSpec(preflight.target_tool);
  const desktop = destination === "desktop" ? info.desktop : null;
  const name = destination === "desktop" ? (desktop?.name ?? `${spec.desktop_app ?? "Desktop"} app`) : `${spec.display_name} in a terminal`;
  const why = destination === "desktop" ? (desktop ? null : info.desktop_why_not) : info.cli_why_not;
  return (
    <Section title="Continues in" testId="switch-where">
      <div className="flex items-start gap-3" data-testid={`switch-where-${destination}`} data-destination={destination}>
        <ToolLogo tool={preflight.target_tool} kind={destination} appId={desktop?.app_id ?? undefined} size={32} />
        <span className="flex min-w-0 flex-col gap-0.5">
          <span className="text-body font-medium text-ink [overflow-wrap:anywhere]" data-testid="switch-where-name">
            {name}
          </span>
          {why && <span className="text-meta text-ink-2" data-testid="switch-where-why">{why}</span>}
          {desktop && !desktop.running && (
            <span className="text-meta text-ink-2" data-testid="switch-where-starts">
              AI Juggler starts it as it switches.
            </span>
          )}
        </span>
      </div>
    </Section>
  );
}

/** Where it continues, in words: "on Desktop, in the Claude app", "on
 * the CLI, in a terminal". */
export function whereWords(destination: Destination, preflight: PreflightInfoData): string {
  if (destination === "cli") return "in a terminal (CLI)";
  const name = preflight.destinations?.desktop?.name;
  if (name) return `in ${name}`;
  const app = toolSpec(preflight.target_tool).desktop_app;
  return app ? `in the ${app} app (Desktop)` : "in the desktop app";
}

/** The page a switch opens: the Claude app's conversation for a switch
 * that continued in Desktop, else the new session. 0.4.1 (the rc7 walk):
 * a Desktop copy is marked as just opened, so its page reads Starting
 * until the app reports it (`lib/just-opened`). */
export function openedPage(
  result: Pick<SwitchExecutedData, "session_id" | "conversation_key">,
  continuedIn: Destination,
  preflight: Pick<PreflightInfoData, "destinations" | "target_tool">,
): string {
  const key = continuedIn === "desktop" ? result.conversation_key : null;
  const copy = key ? parseSourceKey(key) : null;
  if (!key || !copy) return result.session_id;
  const app = destinationsOf(preflight).desktop?.name ?? toolSpec(preflight.target_tool).desktop_app ?? "its app";
  markOpening(copy.accountId, copy.id, app);
  return key;
}
