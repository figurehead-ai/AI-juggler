/**
 * D-118, AJ-E3713 R5 — the feed's filters, as the story-feed mock draws
 * them: the tabs (All · Needs you · Sessions · Tasks · Pools · Switches &
 * limits · This Mac) with a ⋯ at the row's end ("Include my actions",
 * "Mark all read", and under Sessions "Mark all reviewed", "Pick up where
 * you left off" folded in, D-118 point 3); then the state chips (Running,
 * Finished, Failed, each in its own tint with its count today) and
 * "Showing:" one App, Account or project (the pickers rule: the ones in
 * the feed most first, then All, search past 8). Remembered per viewer.
 * The pinned zone is never filtered.
 *
 * 0.5.5 (D-169, the approved mock `feed-x-reports-055/3-filter-bar`):
 * "Bot reports" first, beside every other filter, All included, only with
 * an engine (`lib/bot-reports`); while it's chosen the state chips and the
 * Showing picker hide (a report isn't running, finished or failed, and it
 * spans every App) and one help line says when reports come. The ⋯ is
 * "More ⌄" in words (ICN-3).
 */
import { useState, type JSX } from "react";
import { Picker, type PickerOption } from "./controls";
import { SELECTED } from "./controls/selected";
import { Button } from "./primitives";
import { MenuItem, MenuLine, MenuSeparator, RowMenu, menuPoint, type MenuAt } from "./RowMenu";
import { FeedTabs, TAB_ICONS } from "./FeedTabs";
import { IconProfiles, IconProjects, IconSessions } from "./icons";
import { IconPool } from "./icons-actions";
import { IconCheck, IconChevronDown, IconChevronRight } from "./icons-controls";
import { IconRead } from "./icons-menu";
import { cliAppName } from "../lib/app-name";
import { MARK_HINTS } from "../lib/feed-words";
import { STATES, TABS, tabsOf, type StateChip, type Tab } from "../lib/feed-chips";
import { REPORT_JOB, type ReportsState } from "../lib/bot-reports";
import { useAiJobs } from "../lib/ai-availability";
import { checkedWords, nextReportWords, reportsStatusWords, useReportsNext } from "../lib/reports-next";
import type { FeedFiltersInfo } from "../lib/ipc/feed";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import type { PoolsInfo } from "../types/generated/PoolsInfo";
import type { SubscriptionInfo } from "../lib/subscriptions";
import { accountNamesApart } from "../lib/subscriptions";

/** What the Showing picker offers: a project, an App (its folder), a
 * pool or an Account (its folders), each a value `kind:id`. */
export interface Facets {
  projects: readonly ProjectInfo[];
  accounts: readonly AccountInfo[];
  subscriptions: readonly SubscriptionInfo[] | null;
  pools: PoolsInfo | null;
}

/** How often each picker value comes up in the posts loaded (`app:…`,
 * `project:…`): the most first in the picker. */
export type Seen = ReadonlyMap<string, number>;

/** The picked one with its kind ("billing · Project"); `undefined` for every app. */
function facetLabel(options: readonly PickerOption[], facet: string): string | undefined {
  const picked = options.find((option) => option.value === facet);
  return picked?.hint ? `${picked.label} · ${picked.hint}` : undefined;
}

function facetOptions(facets: Facets, seen: Seen): { options: PickerOption[]; suggested: string[] } {
  const projects = [...facets.projects].sort((a, b) => (b.last_activity_ms ?? 0) - (a.last_activity_ms ?? 0));
  const options: PickerOption[] = [{ value: "all", label: "Every app", pinned: true }];
  for (const account of facets.accounts) options.push({ value: `app:${account.id}`, label: cliAppName(account.provider, account.label), hint: "App", icon: IconSessions });
  const named = accountNamesApart(facets.subscriptions ?? []);
  for (const sub of facets.subscriptions ?? []) if (sub.profiles.length > 1) options.push({ value: `account:${sub.key}`, label: named(sub), hint: "Account", icon: IconProfiles });
  for (const project of projects) options.push({ value: `project:${project.id}`, label: project.name, hint: "Project", icon: IconProjects });
  for (const pool of facets.pools?.pools ?? []) options.push({ value: `pool:${pool.id}`, label: pool.name, hint: "Pool", icon: IconPool });
  // Suggested: what the feed shows most, then the most recent projects.
  const inFeed = [...seen.entries()].filter(([value]) => options.some((option) => option.value === value)).sort((a, b) => b[1] - a[1]).map(([value]) => value);
  const suggested = [...new Set([...inFeed, ...projects.slice(0, 2).map((project) => `project:${project.id}`)])].slice(0, 5);
  return { options, suggested };
}

/** The picker's value for `filters`. */
function facetOf(filters: FeedFiltersInfo, facets: Facets): string {
  if (filters.project) return `project:${filters.project}`;
  if (filters.pool) return `pool:${filters.pool}`;
  if (filters.folders?.length === 1) return `app:${filters.folders[0]}`;
  const sub = (facets.subscriptions ?? []).find((one) => filters.folders && one.profiles.every((profile) => filters.folders!.includes(profile.id)));
  return sub ? `account:${sub.key}` : "all";
}

/** `filters` with the facet `value` chosen (one at a time). */
function withFacet(filters: FeedFiltersInfo, value: string, facets: Facets): FeedFiltersInfo {
  const next: FeedFiltersInfo = { category: filters.category ?? null, state: filters.state ?? null, include_mine: filters.include_mine, project: null, pool: null, folders: null };
  const [kind, ...rest] = value.split(":");
  const id = rest.join(":");
  if (kind === "project") next.project = id;
  if (kind === "pool") next.pool = id;
  if (kind === "app") next.folders = [id];
  if (kind === "account") next.folders = (facets.subscriptions ?? []).find((one) => one.key === id)?.profiles.map((profile) => profile.id) ?? null;
  return next;
}

/** The tab a viewer's filters are on (0.5.1's Finished chip is now the
 * Finished state: `tabOf` reads it as All). */
export function tabOf(filters: FeedFiltersInfo): Tab {
  return TABS.find((one) => one.value === filters.category)?.value ?? "all";
}

/** The state chip on, if any (0.5.1's kept Finished chip included). */
export function stateOf(filters: FeedFiltersInfo): StateChip | null {
  if (filters.category === "finished") return "finished";
  return STATES.find((one) => one.value === filters.state)?.value ?? null;
}

/** 0.5.5 (D-169, the mock's state chips): a neutral chip, its state's
 * hue only on its 6 px dot (COL-4: words stay neutral). */
const DOT: Record<StateChip, string> = {
  running: "bg-live",
  finished: "bg-success",
  failed: "bg-danger",
};

const NO_COUNTS: Readonly<Record<StateChip, number | null>> = { running: null, finished: null, failed: null };

/** The Bot reports filter as Home holds it. */
interface ReportsChoice {
  state: ReportsState;
  /** Bot reports is the filter shown now. */
  chosen: boolean;
  /** Choose it. */
  choose: () => void;
}

/** 0.5.5 (D-169): Bot reports with none written yet: the way to what
 * happened (All). D-175: and when the next report comes and what it waits
 * for, or why none comes and where that is changed. */
export function ReportsEmpty({ onShowAll }: { onShowAll: () => void }): JSX.Element {
  const job = useAiJobs()?.find((info) => info.job === REPORT_JOB);
  const info = useReportsNext();
  const { line, fix } = nextReportWords(info, job);
  const said = ["No report yet.", checkedWords(info), line].filter((part) => part !== "").join(" ");
  return (
    <div className="flex flex-wrap items-center gap-2 py-3" data-testid="feed-empty" data-reports="yes">
      <p className="min-w-0 flex-1 basis-64 text-body text-ink-2" data-testid="feed-reports-next">{said}</p>
      {fix && (
        <Button size="sm" variant="secondary" onClick={() => window.dispatchEvent(new CustomEvent("aij:open-settings", { detail: { section: fix.section } }))} data-testid="feed-reports-fix">{fix.label}</Button>
      )}
      <Button size="sm" variant={fix ? "ghost" : "secondary"} onClick={onShowAll} data-testid="feed-show-all">Show All</Button>
    </div>
  );
}

/** Under Bot reports: when reports come, and (once reports are written)
 * the way to their switch (Settings › Notifications; 0.5.7: it read
 * "Change in Bot", and Bot has no report setting). While reports are
 * listed, 0.5.7: the last check and when the next one comes (the empty
 * line says them when none is). */
function ReportsHelp({ on, listed }: { on: boolean; listed: boolean }): JSX.Element {
  const job = useAiJobs()?.find((info) => info.job === REPORT_JOB);
  const status = reportsStatusWords(useReportsNext(), job);
  return (
    <div className="flex flex-wrap items-center gap-x-2 gap-y-1 text-meta text-muted" data-testid="feed-reports-help">
      {listed && status !== "" && <p className="w-full text-ink-2" data-testid="feed-reports-status">{status}</p>}
      <p className="min-w-0 flex-1 basis-64">Bot writes one report across your accounts at your times, sooner when something breaks or a lot gets done.</p>
      {on && (
        <button type="button" onClick={() => window.dispatchEvent(new CustomEvent("aij:open-settings", { detail: { section: "notifications" } }))} className="inline-flex shrink-0 items-center gap-1 rounded-md px-0.5 font-medium text-accent-hi outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="feed-reports-change">
          Report settings
          <IconChevronRight width={14} height={14} aria-hidden="true" />
        </button>
      )}
    </div>
  );
}

export function HomeFeedFilters({ filters, onChange, facets, seen = new Map(), counts = NO_COUNTS, toReview, onReviewAll, onReadAll, reports, reportsListed = false }: {
  filters: FeedFiltersInfo;
  /** The Bot reports filter (`lib/bot-reports`); none: not offered. */
  reports?: ReportsChoice;
  /** 0.5.7: the feed lists reports now (the status line shows above
   * them; with none, the empty line says it). */
  reportsListed?: boolean;
  onChange: (next: FeedFiltersInfo) => void;
  facets: Facets;
  seen?: Seen;
  /** Each state's count today, `null` when it isn't known yet. */
  counts?: Readonly<Record<StateChip, number | null>>;
  /** Finished sessions not reviewed yet (Mark all reviewed): the
   * backend's count, `null` until it is read (F-K2-7a, 0.4.6). */
  toReview: number | null;
  onReviewAll: () => void;
  onReadAll: () => void;
}): JSX.Element {
  const [menu, setMenu] = useState<MenuAt | null>(null);
  const [hiddenTabs, setHiddenTabs] = useState<Tab[]>([]);
  const offered = reports?.state.shown ?? false;
  const onReports = offered && (reports?.chosen ?? false);
  const tabs = tabsOf(offered);
  const tab = onReports ? "reports" : tabOf(filters);
  const state = stateOf(filters);
  const { options, suggested } = facetOptions(facets, seen);
  const facet = facetOf(filters, facets);
  // Any other tab is a change to the remembered filters (which leaves
  // Bot reports); Bot reports itself never is.
  const setTab = (value: Tab) => (value === "reports" ? reports?.choose() : onChange({ ...filters, category: value === "all" ? null : value, state: state ?? null }));
  const setState = (value: StateChip) => onChange({ ...filters, category: tab === "all" ? null : tab, state: state === value ? null : value });
  return (
    <div className="flex flex-col gap-2.5" data-testid="feed-filters">
      {/* 0.5.5 (D-169): the bar ends in the column's rule, as the mock. */}
      <div className="flex items-start gap-2 border-b border-hairline pb-2.5" data-testid="feed-toolbar">
        <FeedTabs tab={tab} onTab={setTab} onHidden={setHiddenTabs} tabs={tabs} />
        <button type="button" aria-label="More feed options" aria-haspopup="menu" aria-expanded={menu !== null} onClick={(event) => setMenu(menuPoint(event))} className={"flex shrink-0 items-center gap-1 rounded-full py-[5px] pr-2.5 pl-[11px] text-meta text-ink-2 outline-none hover:bg-hover hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60" + (menu ? " bg-hover" : "")} data-testid="feed-more">
          More
          <IconChevronDown width={14} height={14} aria-hidden="true" />
        </button>
        {menu && (
          <RowMenu heading="Feed" ariaLabel="Feed options" at={menu} onClose={() => setMenu(null)} testId="feed-menu">
            {/* 0.5.2: the tabs the row has no room for (FeedTabs), first. */}
            {hiddenTabs.map((value) => (
              <MenuItem key={value} onClick={() => { setTab(value); setMenu(null); }} testId={`feed-more-tab-${value}`}>
                <MenuLine icon={TAB_ICONS[value]} label={tabs.find((one) => one.value === value)?.label ?? value} />
              </MenuItem>
            ))}
            {hiddenTabs.length > 0 && <MenuSeparator />}
            {/* 0.5.1 F60 (N8): every line carries its icon, as every menu's. */}
            <MenuItem checked={filters.include_mine} onClick={() => onChange({ ...filters, include_mine: !filters.include_mine })} testId="feed-include-mine">
              <MenuLine icon={IconProfiles} label="Include my actions" tick={filters.include_mine} />
            </MenuItem>
            {/* AJ-E1548 #19: each "mark all" says what it clears; done once chosen. */}
            <MenuItem onClick={() => { onReadAll(); setMenu(null); }} testId="feed-read-all">
              <MenuLine icon={IconRead} label="Mark all read" labelTestId="feed-read-all-label" note={MARK_HINTS.read} />
            </MenuItem>
            {(tab === "sessions" || state === "finished") && (
              <MenuItem disabled={toReview === 0} onClick={() => { onReviewAll(); setMenu(null); }} testId="feed-review-all">
                <MenuLine
                  icon={IconCheck}
                  label={toReview === null ? "Mark all reviewed" : toReview > 0 ? `Mark all ${toReview} reviewed` : "Nothing to review"}
                  labelTestId="feed-review-all-label"
                  note={toReview !== 0 ? MARK_HINTS.reviewed : undefined}
                />
              </MenuItem>
            )}
          </RowMenu>
        )}
      </div>
      {onReports && <ReportsHelp on={reports?.state.on ?? false} listed={reportsListed} />}
      {!onReports && (
        <div className="flex flex-wrap items-center gap-1.5" data-testid="feed-states">
          {STATES.map((one) => {
            const count = counts[one.value];
            // 0.5.5 J8: a today count says no zero ("Failed 0" beside two
            // sessions stopped with an error yesterday read as "nothing
            // broke"); its title says none today. Running is now, so its 0 is.
            const said = count !== null && (count > 0 || one.value === "running") ? count : null;
            const on = state === one.value;
            return (
              <button
                key={one.value}
                type="button"
                aria-pressed={on}
                onClick={() => setState(one.value)}
                title={count === null ? undefined : one.value === "running" ? `${count} running now` : count === 0 ? "None today" : `${count} today`}
                className={"inline-flex items-center gap-1.5 rounded-full px-2.5 py-[3px] text-label outline-none focus-visible:ring-1 focus-visible:ring-accent/60 " + (on ? SELECTED : "bg-control text-ink-2 hover:bg-control-hi")}
                data-testid={`feed-state-${one.value}`}
              >
                {on ? <IconCheck width={11} height={11} aria-hidden="true" /> : <span aria-hidden="true" className={"size-1.5 shrink-0 rounded-full " + DOT[one.value]} />}
                {one.label}
                {said !== null && <span className="tabular-nums"> {said}</span>}
              </button>
            );
          })}
          <span className="flex-1" />
          <Picker
            value={facet}
            options={options}
            groups={[{ label: "In your feed", values: suggested }]}
            onChange={(value) => onChange(withFacet(filters, value, facets))}
            // AJ-E1548 #21: closed, it says what it narrows ("Showing: Every
            // app", or the picked one with its kind); its name reads the same.
            ariaLabel="Showing"
            prefix="Showing:"
            label={facetLabel(options, facet)}
            heading="Show one"
            allHeading="All"
            searchLabel="Search Apps, Accounts and projects"
            size="sm"
            look="quiet"
            testId="feed-facet"
          />
        </div>
      )}
    </div>
  );
}
