/**
 * AJ-E1542/AJ-E1543: in the switch flow, what the target account lacks.
 * What this conversation used comes first; what it didn't waits under one
 * collapsed line ("Also on Work Max, not on Personal"), and a `null`
 * `used` (the tool's transcripts don't say) is never read as "not used".
 * Each row says what happens and whether it holds up the switch: set up
 * as it is, translated, needs you (with the target tool's steps and
 * command to give a server its own secret, AJ-E1543), or, for what comes
 * with the other account (a claude.ai skill), how to turn it on there
 * (Show me how, its page, Check again). Rows that can be set up safely and were used start
 * ticked; nothing is written until the switch runs. Each list has one
 * "What does this mean?" (AJ-E3619): every row's consequence, an example
 * and the switching guide.
 */
import { useState, type JSX } from "react";
import {
  switchSetupUndo,
  type AppliedInfo,
  type OfferInfo,
  type SetupCheckInfo,
} from "../lib/ipc/switchSetup";
import { TurnOnSteps } from "./SwitchSetupTurnOn";
import { ListMeaning } from "./SwitchSetupMeaning";
import { SecretSteps } from "./switch/SecretSteps";
import { IN_HANDOVER, NOTES_KIND, NotesRow } from "./switch/NotesRow";
import { ConnectorOfferRow } from "./switch/ConnectorOfferRow";
import { CONNECTOR_OFFER } from "../lib/ipc/switchSetup";
import { Checkbox, Disclosure, RowChip, type ControlIcon } from "./controls";
import { IconHelpers, IconShield, IconTerminal } from "./icons";
import { IconPlus, IconSliders } from "./icons-actions";
import { IconConnect } from "./icons-menu";
import { IconCode } from "./icons-places";
import { IconLines, IconSparkle } from "./bot/bot-icons";

const KIND_WORDS: Record<string, string> = {
  "mcp-server": "MCP server",
  skill: "Skill",
  command: "Command",
  subagent: "Subagent",
  rules: "Rules",
  "main-rules": "Main rules",
  plugin: "Plugin",
  permissions: "Permissions",
  "status-line": "Status line",
};

/** AJ-E1558 (D-126): each kind's icon, the row's chip (the accent's soft
 * step once ticked). */
const KIND_ICONS: Record<string, ControlIcon> = {
  "mcp-server": IconConnect,
  skill: IconSparkle,
  command: IconTerminal,
  subagent: IconHelpers,
  rules: IconLines,
  "main-rules": IconLines,
  plugin: IconPlus,
  permissions: IconShield,
  "status-line": IconCode,
};


/** How many of the offers will be set up, in a sentence. */
export function setupSummary(check: SetupCheckInfo, picked: ReadonlySet<string>): string {
  // This project's notes (D-51) are no conversation's: their row asks for
  // itself, and the count is of what was set up.
  // AJ-E3013: AI Juggler's connector is its own, not a thing it lacks.
  const offers = check.offers.filter((offer) => offer.kind !== NOTES_KIND && offer.verdict !== CONNECTOR_OFFER);
  // What will be set up before the switch: notes quoted in the handover
  // aren't set up anywhere.
  const setUpCount = [...picked].filter((id) => !check.offers.some((offer) => offer.id === id && offer.verdict === IN_HANDOVER)).length;
  const missing = offers.length;
  if (missing === 0) {
    return offers.length < check.offers.length
      ? `${check.to} has everything else ${check.from} has set up.`
      : `${check.to} already has everything ${check.from} has set up.`;
  }
  // Only a tool that says what was used can say "this conversation".
  const reported = offers.some((offer) => offer.used !== null);
  const lead = offers.filter((offer) => offer.used !== false);
  if (lead.length === 0) {
    const setUp = setUpCount > 0 ? ` ${setUpCount} will be set up.` : "";
    return `${check.to} has everything this conversation used.${setUp}`;
  }
  const thing = lead.length === 1 ? "thing" : "things";
  const what = reported ? "this conversation used" : `${check.from} has`;
  const turnOn = lead.filter((offer) => offer.verdict === "turn-on" && !picked.has(offer.id)).length;
  // "0 will be set up" says nothing when none of them can be.
  const settable = lead.some((offer) => ["copy", "translate", "needs-you"].includes(offer.verdict) || offer.can_copy);
  if (!settable) {
    const them = turnOn === lead.length ? (turnOn === 1 ? "it" : "them") : `${turnOn} of them`;
    return `${check.to} doesn't have ${lead.length} ${thing} ${what}.${turnOn > 0 ? ` You turn ${them} on yourself.` : ""}`;
  }
  const yours = turnOn > 0 ? `, ${turnOn} you turn on yourself` : "";
  return `${check.to} doesn't have ${lead.length} ${thing} ${what}. ${setUpCount} will be set up${yours}.`;
}

function SetupRow({
  offer,
  check,
  picked,
  onToggle,
  onCheckAgain,
}: {
  offer: OfferInfo;
  check: SetupCheckInfo;
  picked: ReadonlySet<string>;
  onToggle: (id: string) => void;
  onCheckAgain?: (offerId: string) => Promise<string>;
}): JSX.Element {
  const settable = ["copy", "translate", "needs-you"].includes(offer.verdict);
  const id = `switch-setup-${offer.id}`;
  const kind = KIND_WORDS[offer.kind] ?? offer.kind;
  const checkAgain = onCheckAgain && (() => onCheckAgain(offer.id));
  // AJ-E3619 (D-126 batch 1, rank 6): a CheckRow's look. The chip, the
  // name, one line saying what a tick does (its kind first, "used here"
  // in words), the tick at the right; one tag, only for what needs a step
  // from you (TAG-2: what simply copies has none). Steps sit under the
  // words as text actions; what each row means is in the list's one
  // "What does this mean?" (the ruling on R6).
  const one = kind.toLowerCase() === offer.name.toLowerCase();
  const help = [one ? null : kind, offer.used === true ? "used here" : null, tickWords(offer, check)].filter(Boolean).join(" · ");
  return (
    <li className="flex flex-col" data-testid="switch-setup-row" data-verdict={offer.verdict}>
      <label htmlFor={settable ? id : undefined} className={"flex min-w-0 items-center gap-3 rounded-[10px] px-3 py-[9px] " + (settable ? "cursor-pointer hover:bg-surface-2" : "")} data-kit="check-row">
        <RowChip icon={KIND_ICONS[offer.kind] ?? IconSliders} on={settable && picked.has(offer.id)} />
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="flex flex-wrap items-center gap-x-2 gap-y-0.5">
            <span className="text-body font-medium text-ink">{one ? kind : offer.name}</span>
            <VerdictTag verdict={offer.verdict} />
          </span>
          <span className="text-meta text-muted" data-testid="switch-setup-help">{help}</span>
        </span>
        {settable && <Checkbox id={id} className="shrink-0" checked={picked.has(offer.id)} onChange={() => onToggle(offer.id)} />}
      </label>
      <div className="-mt-1.5 flex min-w-0 flex-col gap-0.5 pb-1 pl-[54px] pr-3">
        {offer.verdict === "turn-on" && offer.get_it && (
          <TurnOnSteps getIt={offer.get_it} name={offer.name} onCheckAgain={checkAgain} />
        )}
        {offer.verdict === "needs-you" && offer.get_it && (
          <SecretSteps getIt={offer.get_it} name={offer.name} to={check.to} onCheckAgain={checkAgain} />
        )}
        {offer.verdict === "turn-on" && offer.can_copy && (
          <label className="flex items-center gap-1.5 text-meta text-ink">
            <Checkbox checked={picked.has(offer.id)} onChange={() => onToggle(offer.id)} />
            Copy {offer.name} to {check.to} now instead (only if you made it)
          </label>
        )}
      </div>
    </li>
  );
}

/** What a tick does, in a few words, for the row's help line. */
function tickWords(offer: OfferInfo, check: SetupCheckInfo): string {
  switch (offer.verdict) {
    case "copy":
      return `copied into ${check.to}'s own folder`;
    case "translate":
      return `set up ${offer.note ?? "in this tool's form"}`;
    case "needs-you":
      return `set up without its value; you give ${check.to} its own`;
    case "turn-on":
      return `${check.to} turns it on itself`;
    default:
      return "stays behind";
  }
}

/** What can happen to it, in a word or two, tinted (0.3.5): AI Juggler
 * can set it up (when ticked), it needs a step from you, you turn it on,
 * or it can't go along. */
// AJ-E1558 (PAT-COLOR-2, PAT-SURF-6): no edge, never an amber fill.
// AJ-E3614 (D-117): each a plain fact about the setting, so one neutral
// tag; what AI Juggler can do carries a ✓ in green (the hue on the glyph,
// as Settings' ✓ On), the rest neutral words (a step later is L1: nothing
// waits on it).
const VERDICT_TAGS: Record<string, { words: string; done?: boolean }> = {
  copy: { words: "Can copy", done: true },
  translate: { words: "Can set up", done: true },
  "needs-you": { words: "Needs a step" },
  "turn-on": { words: "You turn it on" },
};

function VerdictTag({ verdict }: { verdict: string }): JSX.Element | null {
  const tag = VERDICT_TAGS[verdict] ?? { words: "Can't go along" };
  // AJ-E3619: healthy is no tag (TAG-2); a step from you is the exception.
  if (tag.done) return null;
  return (
    <span className="rounded-full bg-surface-2 px-1.5 py-px text-label font-medium text-ink-2" data-testid="switch-setup-tag">
      {tag.done && <span aria-hidden="true" className="mr-1 text-success">✓</span>}
      {tag.words}
    </span>
  );
}

export function SwitchSetupList({
  check,
  picked,
  onToggle,
  onCheckAgain,
  bare = false,
  titled = true,
  toFolder,
}: {
  /** The target's folder: its desktop app is offered AI Juggler's
   * connector on its own card (AJ-E3013). */
  toFolder?: string;
  check: SetupCheckInfo;
  picked: ReadonlySet<string>;
  onToggle: (id: string) => void;
  /** Reads the target's set-up again (Check again, after turning
   * something on, or giving it its secret); resolves to what it found
   * for that offer, in words. */
  onCheckAgain?: (offerId: string) => Promise<string>;
  /** The rows only, under a line that already says what they are
   * (AJ-E1508's "Start with the same settings as …"). */
  bare?: boolean;
  /** Its own title; off under a heading that already says it ("Before
   * you switch", 0.3.5: one heading, not two stacked). */
  titled?: boolean;
}): JSX.Element | null {
  if (check.offers.length === 0) {
    // Nothing missing: one line, and the switch screen stays short.
    if (bare || check.already_there === 0) return null;
    return (
      <p className="text-meta text-ink" data-testid="switch-setup-summary">
        {setupSummary(check, picked)}
      </p>
    );
  }
  const lead = check.offers.filter((offer) => offer.used !== false);
  const rest = check.offers.filter((offer) => offer.used === false);
  const row = (offer: OfferInfo) =>
    // D-51: this project's notes, one row for all of them.
    offer.kind === NOTES_KIND ? (
      <NotesRow key={offer.id} offer={offer} check={check} picked={picked} onToggle={onToggle} />
    ) : offer.verdict === CONNECTOR_OFFER ? (
      <ConnectorOfferRow key={offer.id} offer={offer} check={check} toFolder={toFolder} />
    ) : (
      <SetupRow key={offer.id} offer={offer} check={check} picked={picked} onToggle={onToggle} onCheckAgain={onCheckAgain} />
    );
  return (
    <section
      className="flex flex-col gap-2"
      data-testid="switch-setup"
      aria-labelledby={bare || !titled ? undefined : "switch-setup-title"}
      aria-label={bare ? `What comes from ${check.from}` : titled ? undefined : `Set up on ${check.to}`}
    >
      {!bare && (
        <>
          {titled && (
            <h4 id="switch-setup-title" className="text-section text-ink">
              Set up on {check.to}
            </h4>
          )}
          <p className="text-meta text-ink" data-testid="switch-setup-summary">
            {setupSummary(check, picked)}
          </p>
        </>
      )}
      {lead.length > 0 && <ul className="-mx-3 flex flex-col gap-0.5">{lead.map(row)}</ul>}
      <ListMeaning offers={lead} check={check} />
      {rest.length > 0 && (
        <Disclosure testId="switch-setup-unused" summary={<>Also on {check.from}, not on {check.to} ({rest.length}, not used in this conversation)</>}>
          <ul className="-mx-3 mt-2 flex flex-col gap-0.5">{rest.map(row)}</ul>
          <ListMeaning offers={rest} check={check} />
        </Disclosure>
      )}
    </section>
  );
}

/** What was set up when the switch ran, each with its own Undo. */
export function SwitchSetupResults({
  target,
  results,
}: {
  target: string;
  results: AppliedInfo[];
}): JSX.Element | null {
  const [undone, setUndone] = useState<Record<string, string>>({});
  if (results.length === 0) return null;
  const undo = async (record: string) => {
    try {
      const message = await switchSetupUndo(record);
      setUndone((current) => ({ ...current, [record]: message }));
    } catch (cause) {
      setUndone((current) => ({ ...current, [record]: String(cause) }));
    }
  };
  return (
    <section className="flex flex-col gap-1" data-testid="switch-setup-results">
      <h4 className="text-section font-semibold text-ink">Set up on {target}</h4>
      <ul className="flex flex-col gap-1">
        {results.map((result) => {
          const record = result.record;
          return (
            <li key={result.offer} className={"flex items-center gap-2 text-label " + (record ? "text-muted" : "text-warning")}>
              <span>{record && undone[record] ? undone[record] : result.message}</span>
              {record && !undone[record] && (
                <button
                  type="button"
                  onClick={() => void undo(record)}
                  aria-label={`Undo: ${result.message}`}
                  className="rounded border border-hairline px-1.5 py-0.5 text-label hover:bg-surface-2"
                >
                  Undo
                </button>
              )}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
