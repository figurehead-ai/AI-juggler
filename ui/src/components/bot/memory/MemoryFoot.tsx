/**
 * 0.5.6 — the memory screen's foot: every watch (not Bot's memory: a door
 * to the Watches page), the questions kept in the conversation, and
 * Forget everything (asks first, with what goes, what stays and the
 * backup words word for word).
 */
import { useState, type JSX, type ReactNode } from "react";
import { ConfirmSheet } from "../../ConfirmSheet";
import { LogoTile } from "../../ToolLogo";
import { IconEye, IconQuestion, IconUndo } from "../bot-icons";
import { openWatches } from "../../../lib/watches-open";
import { DOORS } from "../../watches/watches-words";
import { THIS_MACHINE_IN_TEXT } from "../../../lib/machine-words";
import { memoryForgetAll, type BotMemorySummaryInfo } from "../../../lib/ipc/bot-memory-screen";
import { MEMORY_CHANGED } from "../../../lib/bot-memory";
import { MEMORY } from "./memory-words";

const LINK = "shrink-0 rounded text-meta font-medium outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60";

function Tile({ icon, title, help, aside }: { icon: typeof IconEye; title: string; help: string; aside?: ReactNode }): JSX.Element {
  return (
    <div className="flex min-w-[260px] grow basis-0 items-center gap-3 rounded-[14px] bg-surface px-3.5 py-3 inset-ring-1 inset-ring-hairline/75">
      <LogoTile icon={icon} size={32} />
      <div className="flex grow flex-col">
        <span className="text-body font-medium text-ink">{title}</span>
        <span className="text-meta text-muted">{help}</span>
      </div>
      {aside}
    </div>
  );
}

export function MemoryFoot({ summary, onForgot }: { summary: BotMemorySummaryInfo; onForgot: (n: number) => void }): JSX.Element {
  const [asking, setAsking] = useState(false);
  const [busy, setBusy] = useState(false);
  const forgetAll = () => {
    setBusy(true);
    void memoryForgetAll()
      .then((done) => {
        window.dispatchEvent(new Event(MEMORY_CHANGED));
        onForgot(done.told + done.noticed);
      })
      .finally(() => {
        setBusy(false);
        setAsking(false);
      });
  };
  const any = summary.told + summary.noticed > 0;
  return (
    <div className="mt-5 flex flex-wrap items-stretch gap-4">
      <Tile
        icon={IconEye}
        title={MEMORY.watches(summary.watches)}
        help={MEMORY.watchesHelp}
        aside={
          <button type="button" onClick={() => openWatches()} className={LINK + " text-accent-hi"} data-testid="bot-memories-watches">
            {DOORS.manage(summary.watches).replace(/ · \d+$/, "")} <span aria-hidden="true">›</span>
          </button>
        }
      />
      <Tile icon={IconQuestion} title={`What you asked · ${summary.questions}`} help={`Your questions, on ${THIS_MACHINE_IN_TEXT}. Clear them from the conversation’s ⋯ menu.`} />
      {any && (
        <Tile
          icon={IconUndo}
          title={MEMORY.forgetAll}
          help={MEMORY.forgetAllHelp}
          aside={
            <button type="button" onClick={() => setAsking(true)} className={LINK + " text-danger"} data-testid="bot-memory-forget-all">
              {MEMORY.forgetAll}…
            </button>
          }
        />
      )}
      {asking && (
        <ConfirmSheet idPrefix="bot-forget-all" testId="bot-forget-all-sheet" title={MEMORY.forgetAllAsk} action={MEMORY.forgetAll} actionTestId="bot-forget-all-confirm" busy={busy} onCancel={() => setAsking(false)} onConfirm={forgetAll}>
          {MEMORY.forgetAllFacts(summary.told, summary.noticed)} {summary.forget_and_backups}
        </ConfirmSheet>
      )}
    </div>
  );
}
