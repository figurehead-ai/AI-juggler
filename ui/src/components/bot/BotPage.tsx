/**
 * D-136 point 4 — the Bot page, a destination like Watches: the same one
 * conversation, larger, with Search in its head and "Back to the panel"
 * (the same place in the conversation); What Bot remembers, a tab of the
 * page (ADR-0037 §9 as amended); and a side column with a short memory
 * summary and the watches Bot set. The approved mock-up's dashed "Later ·
 * Longer tasks" card is left out by the maintainer's one change: it drew
 * a feature that doesn't exist yet (D-127); it returns with 0.6's.
 *
 * 0.5.8: the side column hides and shows like every page's (the header's
 * toggle after ⋯, ⌥⌘B, its slim edge; remembered for the Bot page). Too
 * narrow for it beside the conversation, it folds to the edge and floats
 * over the conversation when asked, never hidden without a trace.
 */
import { useEffect, useState, type JSX, type ReactNode } from "react";
import { IconChevronRight } from "../icons-controls";
import { IconMore } from "../icons-canvas";
import { Segmented } from "../controls";
import { BotConversation } from "./BotConversation";
import { BotComposer } from "./BotComposer";
import { BotEmpty, BotSetup } from "./BotEmpty";
import { BotEngineBadge, BotFindBar, BotMenu } from "./BotHead";
import { useRunChanges } from "../../lib/bot-harness";
import { useBotEngine } from "../../lib/bot-engine";
import { lazyNamed } from "../../lib/lazy";
import { ListSkeleton } from "../ListSkeleton";
import { BotClearSheet, BotForgetHost } from "./BotSheets";
import { IconBookmark, IconBot, IconCollapse, IconEye, IconFolder, IconSearch } from "./bot-icons";
import { WORDS } from "../../lib/bot-words";
import { backToPanel, leftPage, openFind, pageOpened, useBot } from "../../lib/bot-store";
import { keptCount, useMemories, useMemorySummary } from "../../lib/bot-memory";
import { isShown, useAiJob, useAiJobs } from "../../lib/ai-availability";
import { reportsState } from "../../lib/bot-reports";
import { BotReports, REPORTS } from "./BotReports";
import { watchesNewest, type WatchLine } from "../../lib/ipc/watches";
import { SIDE_PANEL_ID, SideEdge, SideFloat, SidePanelToggle, useSideColumn } from "../SidePanelToggle";

/** 0.5.6: the memory screen, its code loaded when the tab first opens. */
const BotMemories = lazyNamed(() => import("./BotMemories"), "BotMemories", false, () => <ListSkeleton label={WORDS.tabMemory} rows={5} />);

type Tab = "conversation" | "reports" | "memory";

/** Under this width of its own the page draws no column beside the
 * conversation (it was hidden under a 1180 px window, about this much page
 * beside the rail). */
const SIDE_FROM = 880;
const SIDE_LABEL = "Memory and watches";

/** `lead`: before the title (the column's toggle, on its first card). */
function SideCard({ title, link, onLink, lead, children }: { title: string; link?: string; onLink?: () => void; lead?: ReactNode; children: JSX.Element | JSX.Element[] | null }): JSX.Element {
  return (
    <section className="flex flex-col gap-2.5 rounded-[14px] bg-surface p-3.5 inset-ring-1 inset-ring-hairline/75" aria-label={title}>
      <div className="flex items-center gap-2">
        {lead}
        <h3 className="grow text-section font-semibold text-ink">{title}</h3>
        {link && onLink && (
          <button type="button" className="inline-flex items-center gap-1 rounded-md text-meta font-medium text-accent-hi outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent/60" onClick={onLink}>
            {link}
            <IconChevronRight width={12} height={12} aria-hidden="true" />
          </button>
        )}
      </div>
      {children}
    </section>
  );
}

function Side({ onMemories, id }: { onMemories: () => void; id?: string }): JSX.Element {
  const { info } = useMemories();
  const [watches, setWatches] = useState<WatchLine[] | null>(null);
  useEffect(() => {
    void watchesNewest(3).then(setWatches).catch(() => setWatches([]));
  }, []);
  const items = info?.items ?? [];
  return (
    <aside id={id} className="flex min-h-0 flex-col gap-3.5" aria-label="Beside the conversation" data-side-panel={id ? "bot" : undefined} data-testid="bot-page-side">
      {/* The column's own toggle starts its first card's head (0.5.10:
          inside the column, never in the page's header). */}
      <SideCard title={WORDS.whatBotRemembers} link={items.length > 0 ? WORDS.all(items.length) : undefined} onLink={onMemories} lead={<SidePanelToggle page="bot" />}>
        {items.length === 0 ? (
          <span className="text-meta text-muted">Nothing yet. Say “Remember: …” to keep a name or a note.</span>
        ) : (
          items.slice(0, 3).map((m) => (
            <div key={m.key} className="flex items-start gap-2.5 text-meta leading-snug text-ink-2">
              {m.slot === "focus" ? <IconFolder width={14} height={14} aria-hidden="true" className="mt-px shrink-0 text-faint" /> : <IconBookmark width={14} height={14} aria-hidden="true" className="mt-px shrink-0 text-faint" />}
              <span>
                {m.slot === "alias" && m.about ? (
                  <>
                    You call “{m.about}” <b className="font-medium text-ink">{m.text}</b>
                  </>
                ) : m.slot === "focus" && m.about ? (
                  `“${m.about}” matters most`
                ) : (
                  m.text
                )}
              </span>
            </div>
          ))
        )}
      </SideCard>
      {watches && watches.length > 0 && (
        <SideCard title={WORDS.watchesBotSet}>
          {watches.map((w) => (
            <div key={w.id} className="flex items-start gap-2.5 text-meta leading-snug text-ink-2">
              <IconEye width={14} height={14} aria-hidden="true" className="mt-px shrink-0 text-faint" />
              <span>{w.words}</span>
            </div>
          ))}
        </SideCard>
      )}
    </aside>
  );
}

/** The conversation and, beside it, the side column: hidden by the user
 * or too narrow for it, its slim edge, floated over the conversation when
 * asked. Mounted only on the Conversation tab (the others have no column,
 * so no toggle). */
function BotTalk({ ready, find, now, onMemories }: { ready: boolean; find: boolean; now: number; onMemories: () => void }): JSX.Element {
  const [own, side] = useSideColumn("bot", SIDE_FROM);
  return (
    <div ref={own} className={"relative grid min-h-0 flex-1 " + (side.collapsed ? "grid-cols-[minmax(0,1fr)_auto] gap-x-3" : "grid-cols-[minmax(0,1fr)_308px] gap-x-7")} data-testid="bot-page-columns" data-side={side.collapsed ? "collapsed" : "shown"}>
      <section className="flex min-h-0 flex-col overflow-hidden rounded-2xl bg-surface inset-ring-1 inset-ring-hairline/75" aria-label={WORDS.tabConversation}>
        {ready && find && <BotFindBar />}
        {ready ? (
          <>
            <BotConversation now={now} wide empty={<BotEmpty />} />
            <div className="px-3 pb-1">
              <BotComposer />
            </div>
          </>
        ) : (
          <BotSetup />
        )}
      </section>
      {side.collapsed ? (
        <div className="flex min-h-0">
          <SideEdge page="bot" label={SIDE_LABEL} />
        </div>
      ) : (
        <Side id={SIDE_PANEL_ID("bot")} onMemories={onMemories} />
      )}
      {side.collapsed && side.narrow && side.open && (
        <SideFloat page="bot" label={SIDE_LABEL} className="right-[52px]">
          <Side onMemories={onMemories} />
        </SideFloat>
      )}
    </div>
  );
}

export function BotPage({ onBack }: { onBack: () => void }): JSX.Element {
  const bot = useBot();
  const job = useAiJob("chat");
  const [tab, setTab] = useState<Tab>("conversation");
  const [now] = useState(() => Date.now());
  const [menu, setMenu] = useState(false);
  const [clearing, setClearing] = useState(false);
  const kept = keptCount(useMemorySummary());
  const ready = isShown(job);
  // AJ-E3825: the engine starts lazily when Bot opens with an AI chosen.
  useBotEngine(ready);
  // ADR-0040 §6.5: steps and jobs heard while Bot shows.
  useRunChanges(ready);
  // ADR-0042 §10.4: the Reports topic, only while reports are written.
  const reports = reportsState(useAiJobs()).shown && ready;
  // A reply asked from the Reports topic is answered in the conversation.
  const asking = bot.pending !== null;
  // Adjusted while rendering (no effect): the moment a reply is asked from
  // the Reports topic, the conversation shows.
  const [wasAsking, setWasAsking] = useState(asking);
  if (asking !== wasAsking) {
    setWasAsking(asking);
    if (asking && tab === "reports") setTab("conversation");
  }
  useEffect(() => {
    pageOpened();
    const toMemory = () => setTab("memory");
    window.addEventListener("aij:bot-memories", toMemory);
    return () => {
      window.removeEventListener("aij:bot-memories", toMemory);
      leftPage();
    };
  }, []);
  const back = () => {
    backToPanel();
    onBack();
  };
  const openMemory = () => setTab("memory");
  return (
    <div className="flex h-full min-h-0 flex-col" data-testid="bot-page">
      <div className="relative flex shrink-0 flex-wrap items-center gap-2.5 pb-3.5">
        <span className="grid size-10 place-items-center rounded-xl bg-accent-soft text-accent-hi">
          <IconBot width={20} height={20} aria-hidden="true" />
        </span>
        <div className="flex flex-col gap-0.5">
          <h2 className="text-title text-ink">{WORDS.title}</h2>
          <span className="text-meta whitespace-nowrap text-muted max-[1100px]:hidden">{WORDS.pageLead}</span>
        </div>
        {ready && job && <BotEngineBadge />}
        <Segmented
          className="ml-[18px]"
          label="Bot"
          value={tab}
          onChange={setTab}
          segments={[
            { value: "conversation", label: WORDS.tabConversation },
            ...(reports ? [{ value: "reports" as const, label: REPORTS.tab }] : []),
            { value: "memory", label: `${WORDS.tabMemory} ${kept ?? ""}`.trim() },
          ]}
          testId="bot-tabs"
        />
        <span className="grow" />
        {tab === "conversation" && ready && (
          <button type="button" className="flex h-8 w-[190px] items-center gap-2 rounded-[10px] max-[1100px]:hidden bg-fill px-2.5 text-meta text-faint inset-ring-1 inset-ring-hairline/75 outline-none focus-visible:ring-2 focus-visible:ring-accent/60" onClick={openFind} data-testid="bot-page-search">
            <IconSearch width={14} height={14} aria-hidden="true" />
            Search
          </button>
        )}
        <button type="button" className="inline-flex h-7 items-center gap-1.5 rounded-lg bg-surface-2 px-2.5 text-meta font-medium text-ink inset-ring-1 inset-ring-hairline outline-none hover:bg-surface-3 focus-visible:ring-2 focus-visible:ring-accent/60" onClick={back} data-testid="bot-back-to-panel">
          <IconCollapse width={14} height={14} aria-hidden="true" />
          {WORDS.backToPanel}
        </button>
        <button type="button" className="grid size-[30px] place-items-center rounded-lg text-muted outline-none hover:bg-surface-2 hover:text-ink focus-visible:ring-2 focus-visible:ring-accent/60" aria-label={WORDS.moreLabel} aria-haspopup="menu" aria-expanded={menu} onClick={() => setMenu((m) => !m)}>
          <IconMore width={16} height={16} aria-hidden="true" />
        </button>
        {menu && <BotMenu job={job} at="right-0 top-12" onClose={() => setMenu(false)} onClear={() => setClearing(true)} onMemories={() => setTab("memory")} setup={!ready} />}
      </div>
      {tab === "memory" ? (
        <BotMemories />
      ) : tab === "reports" && reports ? (
        <BotReports now={now} onReply={() => setTab("conversation")} />
      ) : (
        <BotTalk ready={ready} find={bot.find !== null} now={now} onMemories={openMemory} />
      )}
      <BotForgetHost />
      {clearing && <BotClearSheet onClose={() => setClearing(false)} onMemories={() => setTab("memory")} />}
    </div>
  );
}
