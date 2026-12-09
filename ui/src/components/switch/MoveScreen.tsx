/**
 * ADR-0031 (D-93), rebuilt to DESIGN-SYSTEM §8 (D-142, rich mode, size M
 * 680 px). The maintainer: "UI/UX for wizards, edit, add and create
 * screens should be easy to read, clear icons, tags… not a monochrome
 * hell".
 *
 * - `MoveHeader`, the dialog's fixed header: an icon tile, "Continue on
 *   <App>", the conversation and where it is now, and a from → to strip
 *   with both Apps' logos (the one picture of what happens). A wizard's
 *   step marks sit under it.
 * - `HowChoice`, first in the body of every switch ("How it continues"):
 *   Move and Copy as RadioCards, always both, in the same place (D-178,
 *   amending D-127). One accent "Recommended" on Move when it can run;
 *   when it can't, Move is disabled with the reason in plain words (what
 *   stands in the way and the step that clears it, why it never runs
 *   here, or that the check failed), with Check again.
 * - `MoveBody`: a needs-you Alert that the Apps restart (true whenever
 *   they do); "What happens" as a summary panel of four fact rows (icon,
 *   label, value), and "Also moves" when the conversation's worktree or
 *   side-session notes go with it (AJ-E2328), and "Stays" when what it
 *   published belongs to the account it leaves (AJ-E2329, with a link to
 *   the guide); the project notes as a CheckRow; the conversations
 *   behind a Disclosure with their tags and the tool output left behind;
 *   and "What does this mean?" with the guide.
 * The words are the facts the backend reports, in plain words.
 */
import type { JSX, ReactNode } from "react";
import type { MoveOfferInfo } from "../../lib/ipc/switch-move";
import { trustOpen } from "../../lib/ipc/trust";
import { GUIDE } from "../../lib/switch-words";
import { Alert } from "../Alert";
import { CheckRow, Disclosure, RadioCard, RadioCards, RowList } from "../controls";
import { IconCopy, IconGoTo, IconMove, IconPage, IconReplay } from "../icons-actions";
import { IconMessage } from "../icons-canvas";
import { IconCheck } from "../icons-controls";
import { IconHistory } from "../icons-places";
import { Pill, RecommendedTag } from "../Pill";
import { Section } from "../Section";
import { LogoTile, ToolLogo } from "../ToolLogo";
import { Explain } from "./Explain";
import { Fact, FactPanel } from "../FactPanel";
import { placeNames, SwitchHeader } from "./SwitchHeader";
import { HolderDoors } from "./HolderDoors";

export type How = "move" | "copy";

const plural = (n: number, one: string, many: string) => (n === 1 ? one : many);

/** A line the backend wrote as a clause, shown as a sentence: capital
 * first, full stop last. */
export function sentence(text: string): string {
  const trimmed = text.trim();
  if (!trimmed) return trimmed;
  const capital = trimmed[0]!.toUpperCase() + trimmed.slice(1);
  return /[.!?…]$/.test(capital) ? capital : `${capital}.`;
}

/** A size in words ("1.2 GB"). */
function size(bytes: number): string {
  if (bytes >= 1e9) return `${(bytes / 1e9).toFixed(1)} GB`;
  if (bytes >= 1e6) return `${Math.round(bytes / 1e6)} MB`;
  return `${Math.max(1, Math.round(bytes / 1e3))} KB`;
}

/** The header: icon tile, title, where it is now, from → to, step marks. */
export function MoveHeader({
  offer,
  source,
  target,
  title,
  tool,
  marks,
}: {
  offer: MoveOfferInfo;
  source: string;
  target: string;
  /** The conversation's title, when it has one. */
  title: string | null;
  /** The tool's catalog id (both sides are the same tool). */
  tool: string;
  /** A wizard's step marks. */
  marks?: ReactNode;
}): JSX.Element {
  const { from, to } = placeNames(offer, source, target);
  const kind = offer.app ? "desktop" : "cli";
  return (
    <SwitchHeader
      icon={IconMove}
      title={`Continue on ${to}`}
      sub={`${title ?? "This conversation"} · now on ${from}`}
      from={{ name: from, logo: <ToolLogo tool={tool} kind={kind} size={24} /> }}
      to={{ name: to, logo: <ToolLogo tool={tool} kind={kind} size={24} /> }}
      marks={marks}
      testId="switch-move-header"
      titleTestId="switch-move-title"
      stripTestId="switch-move-strip"
    />
  );
}

/** The Move offer as read: still checking, the read failed, or read. */
export type MoveRead = { kind: "checking" } | { kind: "failed" } | { kind: "read"; offer: MoveOfferInfo };

/** Move can run now: read, it exists here, and nothing stands in its way. */
export function canMove(read: MoveRead): boolean {
  return read.kind === "read" && read.offer.applies && !read.offer.not_here && read.offer.blocks.length === 0;
}

/** Why Move can't run now, each in plain words (empty: it can). */
function whyNot(read: MoveRead): string[] {
  if (read.kind === "checking") return ["Checking whether this can move…"];
  if (read.kind === "failed") return ["Couldn't check whether this can move."];
  if (read.offer.not_here) return [sentence(read.offer.not_here)];
  if (!read.offer.applies) return ["This app can't move a conversation between its accounts, so the other account gets a copy."];
  return read.offer.blocks.map((block) => sentence(block.words));
}

/**
 * D-178 (amends D-127): "How it continues", first in the body of every
 * switch: Move and Copy, always both. Move is the default when it can
 * run; otherwise it is disabled, saying why and how to clear it, with
 * Check again wherever checking again can change it.
 */
export function HowChoice({
  read,
  value,
  onChange,
  target,
  source,
  onCheckAgain,
  onAnyway,
}: {
  read: MoveRead;
  value: How;
  onChange: (how: How) => void;
  target: string;
  source: string;
  /** Reads the offer again (what held Move may be done now). */
  onCheckAgain: () => void;
  /** D-179 / 1h: asks before moving anyway (offered with `anyway`). */
  onAnyway?: () => void;
}): JSX.Element {
  const ready = canMove(read);
  const why = whyNot(read);
  const offer = read.kind === "read" ? read.offer : null;
  // Check again where it can change the answer: a failed read, something
  // in the way now (never for a pair that can never move).
  const recheck = read.kind === "failed" || (offer !== null && !offer.not_here && offer.applies && !ready);
  return (
    <Section title="How it continues" testId="switch-how">
      <RadioCards label="How it continues" value={ready ? value : "copy"} onChange={(how) => onChange(how === "move" ? "move" : "copy")} columns={2} testId="switch-how-cards">
        <RadioCard
          align="start"
          value="move"
          logo={<LogoTile icon={IconMove} size={32} on={ready && value === "move"} />}
          title={
            <span className="inline-flex flex-wrap items-center gap-x-2 gap-y-1">
              Move
              {ready && <RecommendedTag />}
            </span>
          }
          sub={`The same conversation moves to ${target}. ${source} no longer lists it.`}
          disabled={!ready}
          reason={why[0]}
          testId="switch-how-move"
        >
          {ready && (
            // Under the check mark's corner, the tags may use the card's width.
            <span className="mt-1.5 -mr-7 flex flex-wrap gap-1.5">
              <Pill tone="neutral">No extra space</Pill>
              <Pill tone="neutral">Undo available</Pill>
            </span>
          )}
        </RadioCard>
        <RadioCard
          align="start"
          value="copy"
          logo={<LogoTile icon={IconCopy} size={32} on={!ready || value === "copy"} />}
          title="Copy"
          sub={`Makes a copy on ${target} · the original stays on ${source}, untouched`}
          testId="switch-how-copy"
        />
      </RadioCards>
      {why.length > 1 && (
        <ul className="ml-4 list-disc text-meta text-ink-2" data-testid="switch-how-why">
          {why.slice(1).map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
      )}
      {/* 0.5.1 F72: what holds the files, each with its door (the reason
          above names it), as a stop names them (AJ-E2319). */}
      {offer && !ready && <HolderDoors holders={offer.holders ?? []} testId="switch-how-holders" />}
      <span className="flex flex-wrap gap-x-4 gap-y-1">
        {recheck && (
          <button type="button" onClick={onCheckAgain} className="w-fit text-meta font-medium text-accent-hi underline-offset-2 hover:underline" data-testid="switch-how-again">
            Check again
          </button>
        )}
        {/* D-179 / 1h: the one step past a format AI Juggler doesn't know
            yet, behind an alert that says what it risks. */}
        {offer?.anyway && onAnyway && (
          <button type="button" onClick={onAnyway} className="w-fit text-meta font-medium text-accent-hi underline-offset-2 hover:underline" data-testid="switch-how-anyway">
            Move anyway…
          </button>
        )}
      </span>
    </Section>
  );
}

/** A conversation's tags: what is special about it, in a word or two. */
function tags(member: MoveOfferInfo["members"][number], target: string): string[] {
  const said: string[] = [];
  if (member.side === "relinked") said.push(`Already on ${target}`);
  if (member.archived) said.push("Archived");
  if (member.folder_missing) said.push("Folder gone");
  return said;
}

const TIPS = [
  "Move: the conversation itself goes to the other App, with every message and sub-session. Nothing is copied, and Undo puts both back.",
  "Both Apps quit and reopen during a move, so anything running in them stops.",
];

/** What Move does, under the choice. */
export function MoveBody({
  offer,
  target,
  source,
  tool,
  takeNotes,
  onTakeNotes,
}: {
  offer: MoveOfferInfo;
  target: string;
  source: string;
  tool: string;
  takeNotes: boolean;
  onTakeNotes: (take: boolean) => void;
}): JSX.Element {
  const moving = offer.members.filter((m) => m.side === "moves");
  const others = moving.length - 1;
  const restarts = offer.app ? offer.restarts.join(" and ") : "";
  const archived = moving.filter((m) => m.archived).length;
  const gone = moving.filter((m) => m.folder_missing).length;
  return (
    <div className="flex flex-col gap-5" data-testid="switch-move">
      {restarts && (
        <Alert level="needs-you" title={offer.restarts.length === 1 ? `${restarts} restarts.` : "Both Apps restart."} testId="switch-move-restart" live={null}>
          {restarts} quit and start again. Anything running in {offer.restarts.length === 1 ? "it" : "them"} stops, including other conversations&apos; work: start it again after the move.
        </Alert>
      )}
      <Section title="What happens">
        <FactPanel label="What happens">
          <Fact icon={IconMessage} label="Moves" testId="switch-move-what">
            <span>
              {others > 0 ? `The conversation and its ${others} ${plural(others, "session", "sessions")}` : "The conversation"}, with every message, sub-session and rewind point · {size(offer.bytes)}, moved, not copied, so it uses no extra disk space
            </span>
            {archived > 0 && <Pill tone="neutral">{archived} archived</Pill>}
            {gone > 0 && <Pill tone="neutral">{gone} folder{gone === 1 ? "" : "s"} gone</Pill>}
          </Fact>
          {offer.carried.length > 0 && (
            <Fact icon={IconMove} label="Also moves" testId="switch-move-carried">
              <span className="flex min-w-0 flex-col gap-1">
                {offer.carried.map((line) => (
                  <span key={line}>{sentence(line)}</span>
                ))}
              </span>
            </Fact>
          )}
          {offer.stays.length > 0 && (
            <Fact icon={IconPage} label="Stays" testId="switch-move-stays">
              <span className="flex min-w-0 flex-col gap-1">
                {offer.stays.map((line) => (
                  <span key={line}>{sentence(line)}</span>
                ))}
                <button
                  type="button"
                  onClick={() => void trustOpen({ kind: "guide", id: GUIDE.stays })}
                  className="inline-flex min-h-6 w-fit items-center rounded text-meta text-accent-hi outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60"
                  data-testid="switch-move-stays-more"
                >
                  What this means for its comments ↗
                </button>
              </span>
            </Fact>
          )}
          <Fact icon={IconHistory} label="Original" testId="switch-move-original">
            Moves to {target}: {source} won&apos;t list it any more. Undo puts it back exactly.
          </Fact>
          {restarts && (
            <Fact icon={IconReplay} label="Restarts" testId="switch-move-restarts">
              {restarts}
            </Fact>
          )}
          <Fact icon={IconGoTo} label="After" testId="switch-move-model">
            It opens in {target}. AI Juggler sends no message; send one to check it answers on {target}.
          </Fact>
        </FactPanel>
      </Section>
      {offer.notes.length > 0 && (
        <Alert level="info" live={null} testId="switch-move-notes">
          {offer.notes.map((note) => (
            <p key={note}>{sentence(note)}</p>
          ))}
        </Alert>
      )}
      {offer.notes_conflict && (
        <RowList>
          <CheckRow
            icon={IconPage}
            title={`Use this conversation's project notes on ${target}`}
            help={`Every conversation of this project there reads them. Off: ${target} keeps its own; either way, Undo restores them.`}
            checked={takeNotes}
            onChange={onTakeNotes}
            testId="switch-move-take-notes"
          />
        </RowList>
      )}
      {(offer.members.length > 1 || offer.kept_outputs > 0) && (
        <Disclosure testId="switch-move-family" summary={`${moving.length} ${plural(moving.length, "conversation moves", "conversations move")}`}>
          <ul className="mt-2 flex flex-col gap-1">
            {offer.members.map((member, index) => (
              <li key={`${member.title}-${index}`} className="flex min-w-0 flex-wrap items-center gap-x-2.5 gap-y-1 rounded-lg px-2 py-1.5 hover:bg-surface-2" data-testid="switch-move-member">
                {member.side === "relinked" ? (
                  <IconCheck aria-hidden="true" width={16} height={16} className="shrink-0 text-success" />
                ) : (
                  <IconMove aria-hidden="true" width={16} height={16} className="shrink-0 text-accent-hi" />
                )}
                <ToolLogo tool={tool} kind={offer.app ? "desktop" : "cli"} size={24} />
                <span className="min-w-0 flex-1 truncate text-body text-ink" title={member.title}>
                  {member.title}
                </span>
                {tags(member, target).map((tag) => (
                  <Pill key={tag} tone="neutral">
                    {tag}
                  </Pill>
                ))}
              </li>
            ))}
          </ul>
          {offer.kept_outputs > 0 && (
            <p className="mt-2 px-2 text-meta text-muted" data-testid="switch-move-outputs">
              {offer.kept_outputs} {plural(offer.kept_outputs, "folder", "folders")} of tool output {plural(offer.kept_outputs, "stays", "stay")} on {source}, where old messages point to {plural(offer.kept_outputs, "it", "them")}. Cleanup keeps {plural(offer.kept_outputs, "it", "them")}.
            </p>
          )}
        </Disclosure>
      )}
      <Explain tips={TIPS} guide={GUIDE.move} testId="switch-move-explain" />
    </div>
  );
}
