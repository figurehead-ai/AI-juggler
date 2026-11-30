/**
 * AJ-E3403 — the composer's two lists: `/` at the start of the box (the
 * tool's commands, as its files name them) and `@` before a word (the
 * project's files). Each is "suggested, then all": the commands used here
 * before, or the files changed lately, then the rest; typing narrows it,
 * ↑ ↓ and Return or Tab pick, Esc closes. Picking puts `/name ` or
 * `@path ` in place of what was typed.
 */
import type { JSX } from "react";
import type { FileHitInfo, SlashCommandInfo } from "../../lib/ipc/reply";

export type Trigger = { kind: "slash" | "file"; query: string; start: number };

/** What the text before the caret asks for: `/` at the box's start, or
 * `@` at a word's start. */
export function triggerAt(text: string, caret: number): Trigger | null {
  const before = text.slice(0, caret);
  const slash = /^\/([\w:.-]*)$/u.exec(before);
  if (slash) return { kind: "slash", query: slash[1] ?? "", start: 0 };
  const at = /(^|\s)@([^\s@]*)$/u.exec(before);
  if (at) return { kind: "file", query: at[2] ?? "", start: before.length - (at[2]?.length ?? 0) - 1 };
  return null;
}

/** `text` with the trigger replaced by what was picked (and a space). */
export function pickInto(text: string, caret: number, trigger: Trigger, picked: string): { text: string; caret: number } {
  const mark = trigger.kind === "slash" ? "/" : "@";
  const insert = `${mark}${picked} `;
  const next = text.slice(0, trigger.start) + insert + text.slice(caret);
  return { text: next, caret: trigger.start + insert.length };
}

export type Item = { key: string; label: string; detail: string | null; suggested: boolean; value: string };

const USED_KEY = "aij.composer.used";

/** Commands used before (newest first), kept in this window only. */
function usedCommands(): string[] {
  try {
    const kept: unknown = JSON.parse(localStorage.getItem(USED_KEY) ?? "[]");
    return Array.isArray(kept) ? kept.filter((name): name is string => typeof name === "string") : [];
  } catch {
    return [];
  }
}

/** Notes a command as used (for "Suggested"). */
export function noteUsed(name: string): void {
  try {
    localStorage.setItem(USED_KEY, JSON.stringify([name, ...usedCommands().filter((one) => one !== name)].slice(0, 12)));
  } catch {
    // A convenience only.
  }
}

/** The `/` list: used ones first, then all; narrowed by `query`. */
export function commandItems(commands: SlashCommandInfo[], query: string): Item[] {
  const q = query.toLowerCase();
  const used = usedCommands();
  const matching = commands.filter((command) => command.name.toLowerCase().includes(q));
  const rank = (command: SlashCommandInfo) => {
    const at = used.indexOf(command.name);
    return at < 0 ? used.length + (command.name.toLowerCase().startsWith(q) ? 0 : 1) : at;
  };
  return matching
    .sort((a, b) => rank(a) - rank(b) || a.name.localeCompare(b.name))
    .slice(0, 30)
    .map((command) => ({ key: `/${command.name}`, label: `/${command.name}`, detail: command.description, suggested: used.includes(command.name), value: command.name }));
}

/** The `@` list as the backend ranked it. */
export function fileItems(files: FileHitInfo[]): Item[] {
  return files.map((file) => ({ key: file.path, label: file.path, detail: null, suggested: file.suggested, value: file.path }));
}

export function PickerList({ items, index, kind, onPick }: { items: Item[]; index: number; kind: Trigger["kind"]; onPick: (item: Item) => void }): JSX.Element {
  const suggested = items.filter((item) => item.suggested);
  const rest = items.filter((item) => !item.suggested);
  const row = (item: Item) => {
    const at = items.indexOf(item);
    return (
      <li key={item.key}>
        <button
          type="button"
          tabIndex={-1}
          aria-current={at === index ? "true" : undefined}
          onMouseDown={(event) => {
            // Keep the box focused.
            event.preventDefault();
            onPick(item);
          }}
          className={"flex w-full min-w-0 items-baseline gap-2 rounded-md px-2 py-1 text-left text-meta " + (at === index ? "bg-surface-3 text-ink" : "text-ink-2 hover:bg-surface-3")}
          data-testid="composer-option"
        >
          <span className={"min-w-0 shrink-0 truncate " + (kind === "file" ? "font-mono" : "font-medium")}>{item.label}</span>
          {item.detail && <span className="min-w-0 truncate text-label text-muted">{item.detail}</span>}
        </button>
      </li>
    );
  };
  const head = (words: string) => <li className="px-2 pb-0.5 pt-1.5 text-label font-medium uppercase tracking-wider text-muted" aria-hidden="true">{words}</li>;
  return (
    <ul aria-label={kind === "slash" ? "Commands" : "Files"} className="absolute bottom-full left-0 right-0 mb-1 max-h-64 overflow-y-auto rounded-xl border border-hairline bg-surface p-1 shadow-lg" data-testid="composer-picker" data-kind={kind}>
      {items.length === 0 ? (
        <li className="px-2 py-1.5 text-meta text-muted">
          {kind === "slash" ? "No command by that name" : "No file by that name"}
        </li>
      ) : (
        <>
          {suggested.length > 0 && head("Suggested")}
          {suggested.map(row)}
          {suggested.length > 0 && rest.length > 0 && head("All")}
          {rest.map(row)}
        </>
      )}
    </ul>
  );
}
