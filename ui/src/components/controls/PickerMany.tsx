/**
 * AJ-E3619 (D-126 batch 3, rank 18): the Picker for several things at
 * once, where a list of ticks would grow past 5 (PCK-1): a button saying
 * what is chosen ("3 projects"), opening the Picker's menu with a search
 * field, the call site's groups first (Suggested), then All. Each line
 * turns on and off and the menu stays open; Escape or a press outside
 * closes it, and focus comes back to the button.
 */
import { useRef, useState, type JSX } from "react";
import { MenuItem, MenuSeparator, RowMenu, type MenuAt } from "../RowMenu";
import { IconChevronDown } from "../icons-controls";
import { ChoiceLine } from "./ChoiceLine";
import { sections, type PickerGroup, type PickerOption } from "./Picker";

export function PickerMany<T extends string>({
  values,
  options,
  onChange,
  ariaLabel,
  groups,
  noun,
  searchLabel = "Search",
  allHeading = "All",
  testId,
}: {
  values: readonly T[];
  options: readonly PickerOption<T>[];
  onChange: (values: T[]) => void;
  /** What it picks ("Projects"); with the count, the button's name. */
  ariaLabel: string;
  /** Shown before All: the most used and most related here. */
  groups: readonly PickerGroup<T>[];
  /** The count's words: one and many ("project", "projects"). */
  noun: [string, string];
  searchLabel?: string;
  allHeading?: string;
  testId?: string;
}): JSX.Element {
  const button = useRef<HTMLButtonElement | null>(null);
  const [at, setAt] = useState<(MenuAt & { width: number }) | null>(null);
  const [query, setQuery] = useState("");
  const chosen = new Set(values);
  const names = options.filter((option) => chosen.has(option.value)).map((option) => option.label);
  const shown = names.length === 0 ? `Choose ${noun[1]}…` : names.length <= 2 ? names.join(", ") : `${names.length} ${noun[1]}`;
  const open = () => {
    const box = button.current?.getBoundingClientRect();
    if (!box) return;
    setQuery("");
    setAt({ x: box.left, y: box.bottom + 4, above: box.top - 4, right: box.right, width: Math.max(box.width, 260) });
  };
  const flip = (value: T) => onChange(chosen.has(value) ? values.filter((one) => one !== value) : [...values, value]);
  const list = sections(options, groups, query, allHeading);
  return (
    <>
      <button
        ref={button}
        type="button"
        aria-haspopup="menu"
        aria-expanded={at !== null}
        aria-label={`${ariaLabel}: ${names.length === 0 ? "none" : names.length === 1 ? `1 ${noun[0]}` : `${names.length} ${noun[1]}`}`}
        data-testid={testId}
        onClick={() => (at ? setAt(null) : open())}
        onKeyDown={(event) => {
          if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
          event.preventDefault();
          open();
        }}
        className="inline-flex h-9 min-w-0 max-w-full items-center gap-2 rounded-xl border border-frame bg-control px-3 text-sm font-medium text-ink outline-none transition-colors hover:bg-control-hi focus-visible:ring-2 focus-visible:ring-accent/60"
      >
        <span className={"min-w-0 flex-1 truncate text-left " + (names.length === 0 ? "text-muted" : "")}>{shown}</span>
        <IconChevronDown aria-hidden="true" width={14} height={14} strokeWidth={2} className="shrink-0 text-muted" />
      </button>
      {at && (
        <RowMenu
          heading=""
          ariaLabel={ariaLabel}
          at={at}
          minWidth={at.width}
          onClose={() => setAt(null)}
          focusFirst="input[data-picker-search]"
          field={
            <input
              autoCorrect="off"
              autoCapitalize="off"
              spellCheck={false}
              data-picker-search
              type="search"
              value={query}
              aria-label={searchLabel}
              placeholder={`${searchLabel}…`}
              data-testid={testId ? `${testId}-search` : undefined}
              onChange={(event) => setQuery(event.target.value)}
              onKeyDown={(event) => {
                if (event.key !== "Enter") return;
                event.preventDefault();
                const first = list.flatMap((section) => section.options).find((option) => !option.disabled);
                if (first) flip(first.value);
              }}
              className="mx-0.5 mb-1 h-8 rounded-lg border border-hairline bg-surface-2 px-2.5 text-body text-ink outline-none placeholder:text-muted focus-visible:ring-2 focus-visible:ring-accent/60"
            />
          }
        >
          {list.flatMap((section, index) => [
            ...(index > 0 ? [<MenuSeparator key={`sep-${index}`} />] : []),
            ...(section.label ? [<span key={`head-${index}`} className="px-2 pt-0.5 text-label font-semibold text-muted">{section.label}</span>] : []),
            ...(section.options.length === 0 ? [<span key={`none-${index}`} className="px-2 py-1 text-meta text-muted">Nothing matches</span>] : []),
            ...section.options.map((option) => (
              <MenuItem key={`${index}-${option.value}`} checked={chosen.has(option.value)} multi disabled={option.disabled} testId={testId ? `${testId}-${option.value}` : undefined} onClick={() => flip(option.value)}>
                <ChoiceLine icon={option.icon ?? null} label={option.label} hint={option.hint} checked={chosen.has(option.value)} />
              </MenuItem>
            )),
            ...(section.more > 0 ? [<span key={`more-${index}`} className="px-2 py-1 text-label text-muted">{section.more} more: type to find them</span>] : []),
          ])}
        </RowMenu>
      )}
    </>
  );
}
