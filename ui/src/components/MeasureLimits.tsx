/**
 * 0.4.4 (main's finding): "Measure its limits" measured nothing; it only
 * opened a page. One control for every place that offers it (Home's
 * Runway, the Accounts card, the Account page), measuring where
 * it is through D-39's ask (the tool's own usage check, `quota_probe_run`:
 * an async command, so the window never waits on it):
 * - on for the account: a click asks ("Measuring…"), then reads its limits
 *   again, so the reading shows where the button was; a failure says why;
 * - turned off for it: says so, with the way to turn it on (its App's
 *   settings, where it was turned off);
 * - D-103.4: a tool with no such check never offers "Measure its limits":
 *   the line reads "How it's measured ›", which opens where its limits
 *   come from (the words the Accounts card folds, `unmeasuredWords`), in
 *   place or in the caller's own fold (`how`).
 */
import { useEffect, useId, useRef, useState, type JSX } from "react";
import { rememberTab } from "../pages/registry";
import { openApp } from "../lib/apps";
import { cliAppId } from "../lib/app-name";
import { errorText } from "../lib/bridge";
import { probeRun, probeStatus, type ProbeStatusInfo } from "../lib/ipc/probe";
import { quotaDisplays } from "../lib/kept-reads";
import { providerDisplayName } from "../lib/providers";
import { toolSpec } from "../lib/tools";

/** Why an account has no reading now, and where one comes from: its
 * tool's own records (the desktop app's meter while it runs, a limit hit),
 * never a dead end (the maintainer's third report). */
export function unmeasuredWords(tool: string): string {
  const spec = toolSpec(tool);
  // Only a tool whose app keeps a meter AI Juggler reads says so (the
  // Codex app's limits come in Codex's own records).
  const app = spec.desktop_app && spec.supports.app_meter ? `the ${spec.desktop_app} app's meter while it's open on this account` : null;
  const name = providerDisplayName(tool);
  return app
    ? `No current reading. Limits come from ${app}, and from ${name} when it hits a limit.`
    : `No current reading. Limits come from ${name}'s own records when it reports them.`;
}

/** A caller that shows where limits come from itself (the Accounts
 * card's fold): whether it's open, and the toggle. */
type HowShown = { open: boolean; onToggle: () => void };

/** A newer reading came in (D-181). A `ran` kept from before 0.5.7 only
 * says the check ended well, so it doesn't count. */
function probeRefreshed(outcome: string | null): boolean {
  return outcome === "refreshed";
}

/** How an ask ended, in words (`ProbeStatusInfo.last_outcome`). D-181:
 * whether a newer reading came in, not only whether it ran (item 1g: five
 * weeks of "it answered" with no reading). */
export function probeOutcome(outcome: string | null, tool: string): string {
  switch (outcome) {
    case "refreshed":
      return "a newer reading came in";
    case "ran":
      return "it answered";
    case "no_change":
      return `${tool} ran, but no newer reading came in`;
    case "signed_out":
      return `${tool}'s own sign-in here has ended, so it can't measure until it's signed in again`;
    case "failed":
      return `${tool} couldn't check (signed out, or offline)`;
    case "folder_in_use":
      return `${tool} is running on this account right now, so it's asked again once that's closed`;
    case "reached_model":
      return `this version of ${tool} sent its usage command to the model instead of running it, so it isn't asked again until ${tool} updates`;
    case "timed_out":
      return "it took too long and was stopped";
    case "not_started":
      return `${tool} couldn't be started`;
    default:
      return "it didn't answer";
  }
}

/** After the tool answered, its limits are read again after these waits
 * (ms): the answer is in its own state file, which AI Juggler reads at its
 * next pass (about a second). */
const READ_AGAIN_MS: readonly number[] = [1_000, 2_000, 4_000];

/** Where to ask: the first of the account's folders it's on for, else
 * the first it's offered on (turned off there), else none. */
type Door = { folder: string; status: ProbeStatusInfo };

async function doorOf(folders: readonly string[]): Promise<Door | null> {
  const all = await Promise.all(folders.map((folder) => probeStatus(folder).then((status) => ({ folder, status }), () => null)));
  const offered = all.filter((door): door is Door => door !== null && door.status.offered);
  return offered.find((door) => door.status.state === "on") ?? offered[0] ?? null;
}

/** Opens the folder's App on its settings, where asking is turned on. */
function openTurnOn(folder: string): void {
  rememberTab("app", "settings");
  openApp(cliAppId(folder));
}

const wait = (ms: number) => new Promise<void>((done) => setTimeout(done, ms));
/** D-117 (AJ-E3607 R2, proposal M26): an ink-2 link, underlined on hover,
 * the accent only on focus (the accent is for the one primary action). */
const LINK = "rounded font-medium text-ink-2 underline-offset-2 outline-none hover:text-ink hover:underline focus-visible:ring-1 focus-visible:ring-accent/60 disabled:cursor-default disabled:text-muted disabled:no-underline";

export function MeasureLimits({
  folders,
  tool,
  name,
  onMeasured,
  readAgainMs = READ_AGAIN_MS,
  how,
}: {
  /** The account's folders (one on an App's or folder's page). */
  folders: readonly string[];
  /** Its tool's id, for the words. */
  tool: string;
  /** The account's name, for screen readers. */
  name: string;
  /** After each read again: a page reading its own limits reads them too. */
  onMeasured?: () => void;
  readAgainMs?: readonly number[];
  /** With no check: the caller shows the words, this only toggles them. */
  how?: HowShown;
}): JSX.Element | null {
  const [door, setDoor] = useState<Door | null | undefined>(undefined);
  const [measuring, setMeasuring] = useState(false);
  const [said, setSaid] = useState<{ words: string; problem: boolean } | null>(null);
  const alive = useRef(true);
  const key = folders.join("\u0000");
  useEffect(() => {
    alive.current = true;
    void doorOf(folders).then((found) => alive.current && setDoor(found));
    return () => {
      alive.current = false;
    };
    // The folders by value: a new array of the same ones isn't a change.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key]);
  const toolName = providerDisplayName(tool);
  if (door === undefined) return null;
  if (door === null) return <HowMeasured tool={tool} name={name} how={how} />;
  if (door.status.state !== "on") {
    return (
      <span className="text-label text-muted" data-testid="measure-limits-off">
        Asking {toolName} for its limits is off here ·{" "}
        <button type="button" onClick={() => openTurnOn(door.folder)} className={LINK} data-testid="measure-limits-turn-on">
          Turn on ›<span className="sr-only"> — {name}</span>
        </button>
      </span>
    );
  }
  const measure = async () => {
    setMeasuring(true);
    setSaid(null);
    try {
      const after = await probeRun(door.folder);
      if (!alive.current) return;
      setDoor({ ...door, status: after });
      if (!probeRefreshed(after.last_outcome)) {
        setSaid({ words: `Couldn't measure: ${probeOutcome(after.last_outcome, toolName)}.`, problem: true });
        return;
      }
      for (const ms of readAgainMs) {
        await wait(ms);
        if (!alive.current) return;
        await quotaDisplays.refresh();
        onMeasured?.();
      }
      // Still here after the re-reads: it answered with no limits for this
      // account. Say so and how they'll come, never a wait with no end
      // (the 0.4.4 persona walk M6: "answered" and then nothing).
      if (alive.current) setSaid({ words: `${toolName} answered without limits for this account; it may not be signed in with a plan. They also show once a session on it reports them.`, problem: false });
    } catch (cause) {
      if (alive.current) setSaid({ words: `Couldn't measure: ${errorText(cause)}`, problem: true });
    } finally {
      if (alive.current) setMeasuring(false);
    }
  };
  const label = measuring ? "Measuring…" : "Measure its limits";
  return (
    <span className="inline-flex flex-wrap items-baseline gap-x-2 gap-y-1" data-testid="measure-limits">
      <button type="button" disabled={measuring} aria-busy={measuring} onClick={() => void measure()} className={`text-label ${LINK}`} data-testid="measure-limits-run">
        {label}
        {!measuring && " ›"}
        <span className="sr-only"> — {name}</span>
      </button>
      {said && (
        <output className={`text-label ${said.problem ? "text-warning" : "text-muted"}`} data-testid="measure-limits-said">
          {said.words}
        </output>
      )}
    </span>
  );
}

/** D-103.4: no check for this tool, so nothing to measure here: "How it's
 * measured ›" opens where its limits come from. */
function HowMeasured({ tool, name, how }: { tool: string; name: string; how?: HowShown }): JSX.Element {
  const [mine, setMine] = useState(false);
  const id = useId();
  const open = how ? how.open : mine;
  const toggle = how ? how.onToggle : () => setMine(!mine);
  // It names the words only while they're there (its own, not a caller's).
  const controls = !how && open ? id : undefined;
  const label = "How it's measured";
  return (
    <span className="inline-flex flex-wrap items-baseline gap-x-2 gap-y-1" data-testid="measure-limits-how">
      <button type="button" aria-expanded={open} aria-controls={controls} onClick={toggle} className={`text-label ${LINK}`} data-testid="measure-limits-how-open">
        {label} ›<span className="sr-only"> — {name}</span>
      </button>
      {!how && open && (
        <span id={id} className="basis-full text-label text-muted" data-testid="measure-limits-how-words">
          {unmeasuredWords(tool)}
        </span>
      )}
    </span>
  );
}
