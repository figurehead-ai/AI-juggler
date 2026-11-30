/**
 * What Picker and PickerMany share: the menu's place under its button
 * (opened by a click, ↓ or ↑) and the search field on top of it.
 */
import { useRef, useState, type JSX, type KeyboardEvent } from "react";
import type { MenuAt } from "../RowMenu";

/** The button, where its menu opens (`null`: closed) and the search
 * words. `minWidth`: the menu at least this wide; `focus`: opening moves
 * focus to the button (WebKit doesn't on a click), so it comes back there. */
export function usePickerMenu({ minWidth = 0, focus = false }: { minWidth?: number; focus?: boolean } = {}) {
  const button = useRef<HTMLButtonElement | null>(null);
  const [at, setAt] = useState<(MenuAt & { width: number }) | null>(null);
  const [query, setQuery] = useState("");
  const open = () => {
    const box = button.current?.getBoundingClientRect();
    if (!box) return;
    if (focus) button.current?.focus();
    setQuery("");
    setAt({ x: box.left, y: box.bottom + 4, above: box.top - 4, right: box.right, width: Math.max(box.width, minWidth) });
  };
  /** ↓ or ↑ on the button opens the menu. */
  const onKey = (event: KeyboardEvent<HTMLButtonElement>) => {
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    event.preventDefault();
    open();
  };
  return { button, at, setAt, query, setQuery, open, onKey };
}

/** The search field on top of the menu: Enter takes the first match. */
export function PickerSearch({
  value,
  label,
  testId,
  onChange,
  onEnter,
}: {
  value: string;
  label: string;
  /** The picker's test id (the field is `<testId>-search`). */
  testId?: string;
  onChange: (value: string) => void;
  onEnter: () => void;
}): JSX.Element {
  return (
    <input
      autoCorrect="off"
      autoCapitalize="off"
      spellCheck={false}
      data-picker-search
      type="search"
      value={value}
      aria-label={label}
      placeholder={`${label}…`}
      data-testid={testId ? `${testId}-search` : undefined}
      onChange={(event) => onChange(event.target.value)}
      onKeyDown={(event) => {
        if (event.key !== "Enter") return;
        event.preventDefault();
        onEnter();
      }}
      className="mx-0.5 mb-1 h-8 rounded-lg border border-hairline bg-surface-2 px-2.5 text-body text-ink outline-none placeholder:text-muted focus-visible:ring-2 focus-visible:ring-accent/60"
    />
  );
}
