/**
 * AJ-E3619 (D-126 batch 3, rank 18): the Picker for several things at
 * once, where a list of ticks would grow past 5 (PCK-1): a button saying
 * what is chosen ("3 projects"), opening the Picker's menu with a search
 * field, the call site's groups first (Suggested), then All. Each line
 * turns on and off and the menu stays open; Escape or a press outside
 * closes it, and focus comes back to the button.
 */
import type { JSX } from "react";
import { MenuItem, RowMenu } from "../RowMenu";
import { IconChevronDown } from "../icons-controls";
import { ChoiceLine } from "./ChoiceLine";
import { lines, sections, type PickerGroup, type PickerOption } from "./Picker";
import { PickerSearch, usePickerMenu } from "./picker-menu";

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
  const { button, at, setAt, query, setQuery, open, onKey } = usePickerMenu({ minWidth: 260 });
  const chosen = new Set(values);
  const names = options.filter((option) => chosen.has(option.value)).map((option) => option.label);
  const shown = names.length === 0 ? `Choose ${noun[1]}…` : names.length <= 2 ? names.join(", ") : `${names.length} ${noun[1]}`;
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
        onKeyDown={onKey}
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
            <PickerSearch
              value={query}
              label={searchLabel}
              testId={testId}
              onChange={setQuery}
              onEnter={() => {
                const first = list.flatMap((section) => section.options).find((option) => !option.disabled);
                if (first) flip(first.value);
              }}
            />
          }
        >
          {lines(list, (option, key) => (
            <MenuItem key={key} checked={chosen.has(option.value)} multi disabled={option.disabled} testId={testId ? `${testId}-${option.value}` : undefined} onClick={() => flip(option.value)}>
              <ChoiceLine icon={option.icon ?? null} label={option.label} hint={option.hint} checked={chosen.has(option.value)} />
            </MenuItem>
          ))}
        </RowMenu>
      )}
    </>
  );
}
