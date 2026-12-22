/**
 * 0.5.11: Settings › Advanced › Bot debug log. Off by default; on, for
 * each question asked, what Bot was given, its tools, drafts, checks and
 * what was shown go to a file on this computer only, so a wrong answer can
 * be traced. Its size, Clear and Show in Finder are always
 * shown, disabled with the reason while the file is empty.
 */
import { useEffect, useState, type JSX } from "react";
import { Button } from "../../components/primitives";
import { errorText } from "../../lib/bridge";
import { byteSize } from "../../lib/compact";
import { botDebugLogClear, botDebugLogGet, botDebugLogReveal, botDebugLogSet, type BotDebugLogInfo } from "../../lib/ipc/bot-debug-log";
import { PaneSection, SettingLineBone, SettingRow, SwitchBone, SwitchRow } from "./parts";
import { IconBot } from "../../components/bot/bot-icons";
import { IconFolderOpen } from "../../components/icons-actions";

/** What the switch says "on" does. */
export const BOT_DEBUG_HINT =
  "For every question you ask Bot, saves what it was given (instructions, conversation, context and memory), the tools it used, every draft and check, and the answer you saw. Saved in a file on this computer only, never sent anywhere.";

/** The file's line: its size and questions, or why its buttons are off. */
export function botDebugFileWords(info: BotDebugLogInfo): string {
  if (info.bytes === 0) return "Empty: nothing to show or clear yet.";
  const questions = `${info.turns.toLocaleString()} ${info.turns === 1 ? "question" : "questions"}`;
  return `${questions}, ${byteSize(info.bytes)}. At most 20 MB: the oldest questions go first.`;
}

export function BotDebugLogSection(): JSX.Element {
  const [info, setInfo] = useState<BotDebugLogInfo | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    botDebugLogGet().then(setInfo, (cause: unknown) => setError(errorText(cause)));
  }, []);
  const act = (step: () => Promise<BotDebugLogInfo>, done: string | null) => {
    setError(null);
    step().then(
      (next) => {
        setInfo(next);
        setNote(done);
      },
      (cause: unknown) => setError(errorText(cause)),
    );
  };
  const reveal = () => {
    setError(null);
    botDebugLogReveal().catch((cause: unknown) => setError(errorText(cause)));
  };
  const empty = info === null || info.bytes === 0;
  return (
    <PaneSection
      id="bot-debug-log"
      title="Bot debug log"
      footer="On this computer only, readable by you only. It never goes with a bug report or diagnostics."
    >
      {info === null ? (
        <SettingRow icon={IconBot} title="Bot debug log" description={error ?? <SettingLineBone label="Reading the log's setting" />} control={error ? undefined : <SwitchBone />} testId="bot-debug-loading" />
      ) : (
        <>
          <SwitchRow
            icon={IconBot}
            title="Bot debug log"
            description={BOT_DEBUG_HINT}
            checked={info.on}
            onChange={(on) => act(() => botDebugLogSet(on), on ? "On from the next question." : "Off. The file stays until you clear it.")}
            testId="bot-debug-log"
            note={error ?? note}
            noteTone={error ? "warning" : "info"}
          />
          <SettingRow
            icon={IconFolderOpen}
            title="The Bot debug file"
            description={botDebugFileWords(info)}
            testId="bot-debug-file"
            control={
              <>
                <Button size="sm" variant="secondary" disabled={empty} onClick={reveal} data-testid="bot-debug-reveal">
                  Show in Finder
                </Button>
                <Button size="sm" variant="secondary" disabled={empty} onClick={() => act(botDebugLogClear, "Cleared.")} data-testid="bot-debug-clear">
                  Clear
                </Button>
              </>
            }
          />
        </>
      )}
    </PaneSection>
  );
}
