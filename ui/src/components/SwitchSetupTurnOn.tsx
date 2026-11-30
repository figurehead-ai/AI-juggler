/**
 * How the other account gets something AI Juggler can't copy to it (a
 * skill that comes with the claude.ai account, an OpenAI plugin): the
 * needs in plain lines, then Show me how (the numbered steps), the page
 * that does it, and Check again, which reads the account again. Used by
 * the switch's set-up list and by Settings' reminders, so both read the
 * same. Also the "What does this mean?" disclosure every choice there
 * carries, with its example and the switching guide.
 */
import { useId, useState, type JSX, type ReactNode } from "react";
import { SWITCHING_GUIDE_URL, switchSetupOpen, type GetItInfo } from "../lib/ipc/switchSetup";
import { errorText } from "../lib/bridge";
import { trustOpen } from "../lib/ipc/trust";
import { Disclosure } from "./controls";
import { Button } from "./primitives";


/** "Open claude.ai settings", from the page's own address. */
export function openWords(url: string): string {
  try {
    return `Open ${new URL(url).host} settings`;
  } catch {
    return "Open the settings page";
  }
}

export function TurnOnSteps({
  getIt,
  name,
  onCheckAgain,
  onOpen,
  startOpen = false,
}: {
  getIt: GetItInfo;
  /** What it's for ("computer-use"), for the controls' names. */
  name: string;
  /** Reads the account again; resolves to what it found, in words. */
  onCheckAgain?: () => Promise<string>;
  /** The steps shown or hidden (AJ-E3013: the connector's guide checks
   * for its completion only while they're shown). */
  onOpen?: (open: boolean) => void;
  /** Shown at first (a guide opened on purpose). */
  startOpen?: boolean;
}): JSX.Element {
  const [open, setOpenState] = useState(startOpen);
  const toggle = () => {
    setOpenState(!open);
    onOpen?.(!open);
  };
  const [copied, setCopied] = useState<"yes" | "no" | null>(null);
  const copy = async (command: string) => {
    try {
      await navigator.clipboard.writeText(command);
      setCopied("yes");
    } catch {
      setCopied("no");
    }
  };
  const [status, setStatus] = useState<string | null>(null);
  const [checking, setChecking] = useState(false);
  const panel = useId();
  const page = getIt.open_url;
  const say = (cause: unknown) => setStatus(errorText(cause));
  const checkAgain = async () => {
    if (!onCheckAgain) return;
    setChecking(true);
    try {
      setStatus(await onCheckAgain());
    } catch (cause) {
      say(cause);
    } finally {
      setChecking(false);
    }
  };
  return (
    <div className="flex flex-col gap-1.5" data-testid="turn-on">
      {getIt.needs.length > 0 && (
        <ul className="flex flex-col gap-0.5 text-meta text-ink" data-testid="turn-on-needs">
          {getIt.needs.map((need) => (
            <li key={need}>{need}</li>
          ))}
        </ul>
      )}
      <div className="flex flex-wrap items-center gap-4">
        <Button size="sm" variant="ghost" className="!h-6 !px-0 text-accent-hi hover:!bg-transparent hover:underline"
          aria-expanded={open}
          aria-controls={panel}
          aria-label={`Show me how to turn on ${name}`}
          onClick={toggle}
        >
          Show me how {open ? "▾" : "▸"}
        </Button>
        {page && (
          <Button size="sm" variant="ghost" className="!h-6 !px-0 text-accent-hi hover:!bg-transparent hover:underline"
            aria-label={`${openWords(page)} (opens in your browser)`}
            onClick={() => void switchSetupOpen(page).catch(say)}
          >
            {openWords(page)} ↗
          </Button>
        )}
        {onCheckAgain && (
          <Button size="sm" variant="ghost" className="!h-6 !px-0 text-accent-hi hover:!bg-transparent hover:underline"
            disabled={checking}
            aria-label={`Check again for ${name}`}
            onClick={() => void checkAgain()}
          >
            {checking ? "Checking…" : "Check again"}
          </Button>
        )}
      </div>
      {open && (
        <div id={panel} className="flex flex-col gap-1 rounded border border-hairline p-2" data-testid="turn-on-steps">
          <ol className="list-decimal pl-5 text-body text-ink">
            {getIt.steps.map((step) => (
              <li key={step}>{step}</li>
            ))}
          </ol>
          {getIt.command && (
            <div className="flex items-start gap-2">
              <pre className="min-w-0 flex-1 whitespace-pre-wrap break-words rounded-lg bg-surface-2 px-3 py-2 font-mono text-meta text-ink" data-testid="turn-on-command">
                {getIt.command}
              </pre>
              <Button size="sm" variant="ghost" className="!h-6 !px-0 text-accent-hi hover:!bg-transparent hover:underline" onClick={() => void copy(getIt.command!)} aria-label={`Copy the command for ${name}`} data-testid="turn-on-copy">
                Copy
              </Button>
            </div>
          )}
          {copied && (
            <output className="block text-meta text-ink-2" data-testid="turn-on-copied">
              {copied === "yes" ? "Copied: paste it where the step says." : "Couldn't copy it; select the command and copy it yourself."}
            </output>
          )}
          {getIt.then && <p className="text-meta text-ink">{getIt.then}</p>}
        </div>
      )}
      {status && (
        <p className="text-meta text-ink" role="status">
          {status}
        </p>
      )}
    </div>
  );
}

/** "What does this mean?": the choice in a sentence, an example, and the
 * guide's section. */
export function Meaning({ text, example, guide, lead }: { text: string; example: string; guide?: string; lead?: ReactNode }): JSX.Element {
  return (
    <Disclosure className="text-meta" testId="setup-meaning" summary="What does this mean?">
      <div className="mt-1 flex flex-col gap-1 text-ink">
        {/* 0.3.5: what the row would have said under it (where it's from,
            what ticking does), folded here so the row stays one line. */}
        {lead}
        <p>{text}</p>
        <p>For example: {example}</p>
        <p>
          <button
            type="button"
            className="text-accent underline underline-offset-2 hover:no-underline"
            // A section of its own (D-51's notes), or the guide's on what
            // the other account doesn't have.
            onClick={() => void (guide ? trustOpen({ kind: "guide", id: guide }) : switchSetupOpen(SWITCHING_GUIDE_URL))}
          >
            Read more in the switching guide ↗
          </button>
        </p>
      </div>
    </Disclosure>
  );
}
