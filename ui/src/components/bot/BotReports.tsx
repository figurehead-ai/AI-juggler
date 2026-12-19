/**
 * ADR-0042 §10.4 — **the Reports topic in Bot**: Bot's reports as its own
 * posts (the feed's report post, J23's three rows, its gap line when one
 * couldn't be checked), newest first, a page at a time (the shared
 * windowed list), with the question box under them for replies. Reply
 * on a report attaches its chip (the report by id, ADR-0040 §7, never its
 * words) and asks in the conversation, where the answer reads the report
 * with `feed_item` and cites it. Shown only while reports are written
 * (D-127). The mock: `AIJuggler-design-refs/feed-x-reports-055/2-bot-report`.
 */
import { HERE_MAX, hereRef, useBotHere } from "../../lib/bot-here";
import { useCallback, type JSX } from "react";
import { HomeFeedReport } from "../HomeFeedReport";
import { WindowedList } from "../WindowedList";
import { BotComposer } from "./BotComposer";
import { opens, useBotNav } from "./bot-nav";
import { IconMessage } from "./bot-icons";
import { attachRef } from "../../lib/bot-store";
import { feedPage, type FeedItemInfo } from "../../lib/ipc/feed";
import { feedWhen } from "../../lib/feed-words";
import { useWindowedPages, type PageRequest } from "../../lib/paged";
import type { BotRowInfo } from "../../types/generated/BotRowInfo";
import type { ReportCite } from "../../types/generated/ReportCite";
import type { BotRowKind } from "../../types/generated/BotRowKind";
import { TextBone, TextLines } from "../skeleton";

export const REPORTS = {
  tab: "Reports",
  label: "Bot’s reports",
  empty: "No reports yet. Bot writes one at your report times, when something happened.",
  reply: "Reply",
  replyTo: (title: string) => `Reply to ${title}`,
  loading: "Reading the reports…",
} as const;

/** The feed category reports are under (`bot-reports.ts`). */
const FILTERS = { category: "reports", include_mine: true } as const;

/** A cited record as the row its link opens (by kind and id). */
function citeRow({ kind, id, account_key }: Pick<ReportCite, "kind" | "id" | "account_key">): BotRowInfo | null {
  // Briefings §2: a group's heading opens its project, or its App.
  const kinds: Record<string, BotRowKind> = { session: "session", task: "task", account: "account", pool: "pool", project: "project", app: "app" };
  const rowKind = kinds[kind];
  if (!rowKind) return null;
  return { kind: rowKind, id, title: "", name_hidden: false, state: null, at_ms: null, started_ms: null, provider: null, app_id: null, app_label: null, desktop: false, project: null, project_id: null, pool: null, pool_id: null, holder: null, files_changed: null, branch: null, used_percent: null, window: null, resets_at_ms: null, blocked_by: null, quote: null, then_state: null, gone: false, account_key: account_key ?? null };
}

/** A report's chip name: its title words, at most 32 characters. */
function chipName(item: FeedItemInfo): string {
  const text = item.subject || "Bot’s report";
  return text.length > 32 ? `${text.slice(0, 31)}…` : text;
}

function Report({ item, now, onReply }: { item: FeedItemInfo; now: number; onReply: () => void }): JSX.Element | null {
  const nav = useBotNav();
  if (!item.report) return null;
  const open = (cite: Pick<ReportCite, "kind" | "id" | "account_key">) => {
    const row = citeRow(cite);
    if (row && opens(row)) nav.openRow(row);
  };
  return (
    <div className="flex flex-col gap-1 border-b border-divider px-4 py-3" data-testid="bot-report">
      <HomeFeedReport item={item} report={item.report} when={feedWhen(item.at_ms, now)} now={now} onOpen={open} onAll={() => undefined} />
      {item.report.state === "posted" && (
        <button type="button" className="inline-flex h-7 items-center gap-1.5 self-start rounded-lg px-2 text-meta font-medium text-ink-2 outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60" aria-label={REPORTS.replyTo(chipName(item))} onClick={onReply} data-testid="bot-report-reply">
          <IconMessage width={14} height={14} aria-hidden="true" />
          {REPORTS.reply}
        </button>
      )}
    </div>
  );
}

/** The Reports topic: the reports, then the question box. `onAsked`:
 * a reply was attached (the page shows the conversation, where it is
 * asked). */
export function BotReports({ now, onReply }: { now: number; onReply: () => void }): JSX.Element {
  const fetchPage = useCallback((request: PageRequest) => feedPage(request, FILTERS), []);
  const list = useWindowedPages<FeedItemInfo>("bot-reports", fetchPage, { keyOf: (item) => item.id });
  // 0.5.6: Bot is told this is Bot's reports and which reports it lists.
  useBotHere({ screen: "Bot reports", filter: null, about: null, visible: list.items.slice(0, HERE_MAX).map((item) => hereRef("feed_item", item.id, chipName(item))) });
  const reply = (item: FeedItemInfo) => {
    attachRef({ kind: "feed_item", id: item.id, name: chipName(item), at: 0 });
    onReply();
  };
  return (
    <section className="flex min-h-0 flex-1 flex-col overflow-hidden rounded-2xl bg-surface inset-ring-1 inset-ring-hairline/75" aria-label={REPORTS.label} data-testid="bot-reports">
      <div className="min-h-0 flex-1">
        {list.loading ? (
          // The reports as they land: a title, its lines, a cited row.
          <div className="flex flex-col gap-4 px-4 py-3" aria-busy="true" data-testid="bot-reports-loading">
            <span className="sr-only">{REPORTS.loading}</span>
            {[0, 1].map((report) => (
              <span key={report} aria-hidden="true" className="flex flex-col gap-1">
                <TextBone size="label" width="w-24" />
                <TextBone size="section" width={report === 0 ? "w-1/2" : "w-2/5"} />
                <TextLines lines={3} />
              </span>
            ))}
          </div>
        ) : (
          <WindowedList
            list={list}
            keyOf={(item) => item.id}
            label={REPORTS.label}
            empty={
              <p className="flex items-center gap-2 px-4 py-3 text-meta text-muted" data-testid="bot-reports-empty">
                {REPORTS.empty}
              </p>
            }
            rowHeight={180}
            maxHeight="100%"
            bare
            testId="bot-reports-list"
            renderRow={(item) => <Report item={item} now={now} onReply={() => reply(item)} />}
          />
        )}
      </div>
      <div className="px-3 pb-1">
        <BotComposer />
      </div>
    </section>
  );
}
