/**
 * AJ-E3402 — find in a conversation: the terminal's find bar
 * (`TerminalSearch`) at the top of the messages. Enter goes to the next
 * older match, Shift+Enter to the newer one, Esc closes; "3 of 12", "12
 * so far" while it still reads back, "Loading earlier messages…" while a
 * match's turn is paged in, "Search further back" past what one find
 * reads.
 */
import { useEffect, useRef, type JSX } from "react";
import { IconSearch } from "../../components/bot/bot-icons";
import type { ConversationFind } from "./useConversationFind";

const TOOL = "rounded-md px-1.5 py-0.5 text-label text-muted outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60";

/** The conversation header's Find button (shown only when there is
 * something to search). */
export function FindButton({ find }: { find: ConversationFind }): JSX.Element {
  return (
    <button type="button" className={TOOL + " inline-flex items-center"} title="Find in the conversation (⌘F)" aria-label="Find in the conversation" aria-pressed={find.open} onClick={find.open ? find.close : find.openBar} data-testid="conversation-find">
      <IconSearch width={14} height={14} aria-hidden="true" />
    </button>
  );
}

export function FindBar({ find }: { find: ConversationFind }): JSX.Element {
  const input = useRef<HTMLInputElement | null>(null);
  useEffect(() => {
    input.current?.focus();
  }, []);
  return (
    <div className="flex flex-wrap items-center gap-2 border-b border-hairline bg-surface px-5 py-1.5" data-testid="conversation-find-bar">
      <input
        ref={input}
        type="search"
        autoCorrect="off"
        autoCapitalize="off"
        spellCheck={false}
        value={find.query}
        aria-label="Find in the conversation"
        placeholder="Find"
        className="h-7 min-w-0 flex-1 basis-40 rounded-md border border-hairline bg-surface-2 px-2 text-meta text-ink outline-none focus-visible:ring-1 focus-visible:ring-accent/60"
        onChange={(event) => find.setQuery(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter") {
            event.preventDefault();
            if (event.shiftKey) find.newer();
            else find.older();
          } else if (event.key === "Escape") {
            event.preventDefault();
            event.stopPropagation();
            find.close();
          }
        }}
        data-testid="conversation-find-input"
      />
      <span className="shrink-0 text-label tabular-nums text-muted" aria-live="polite" data-testid="conversation-find-count">
        {find.paging ? "Loading earlier messages…" : find.words}
      </span>
      {find.more && (
        <button type="button" className={TOOL + " font-medium text-ink-2"} onClick={find.searchFurther} data-testid="conversation-find-further">
          Search further back
        </button>
      )}
      <button type="button" className={TOOL} title="Older (Enter)" onClick={find.older} data-testid="conversation-find-older">
        ↑<span className="sr-only"> older match</span>
      </button>
      <button type="button" className={TOOL} title="Newer (Shift+Enter)" onClick={find.newer} data-testid="conversation-find-newer">
        ↓<span className="sr-only"> newer match</span>
      </button>
      <button type="button" className={TOOL} title="Close (Esc)" onClick={find.close} data-testid="conversation-find-close">
        Done
      </button>
    </div>
  );
}
