/**
 * 0.1.5 — a project's Overview, visual first: what's open and how much
 * work happened this week, activity over the last 30 days and who did it,
 * the sessions open now, the checkout's state with what to do, which
 * account starts work here, and how the work travelled between accounts.
 */
import { useEffect, useMemo, useState, type JSX, type ReactNode } from "react";
import { ChartBody, Legend, Section } from "../../components/charts/ChartCard";
import { StatTile } from "../../components/charts/StatTile";
import { TimeChart } from "../../components/charts/TimeChart";
import { Timeline } from "../../components/charts/Timeline";
import { short } from "../../components/charts/scale";
import { seriesColor } from "../../components/charts/colors";
import { GRID, SPAN } from "../../components/usage/Dashboard";
import { IconChart, IconPlay, IconRoute, IconUser } from "../../components/usage/controls";
import { Disclosure, Segmented } from "../../components/controls";
import { IconTasks } from "../../components/icons-places";
import { openTasks, taskWords, type ProjectOpen } from "../../lib/project-summary";
import { useProjectTasks } from "./useProjectTasks";
import { chartSeries, useUsageHistory } from "../../components/usage/useUsage";
import { SwitchGraph } from "../../components/SwitchGraph";
import { switchGraphOverview } from "../../lib/ipc/switch-targets";
import { bucketWords, tickWords, weekend } from "../../lib/usage/range";
import { agoWords } from "../../lib/time-words";
import { lastWorked } from "../../lib/project-words";
import type { ProjectInfo } from "../../types/generated/ProjectInfo";
import type { Row } from "../SessionsList";
import { CheckoutCallout, OpenSessions } from "./Callouts";
import { ranWithin, WeekTokensTile, WhoDidTheWork } from "./WhoDidTheWork";
import { BusyLine, ChartSkeleton, LanesSkeleton, LegendSkeleton } from "../../components/skeleton";

export function ProjectOverviewView({
  project,
  rows,
  now,
  sharedBy,
  accounts,
  checkouts,
  open,
  accountsUsed,
  onOpenSession,
  onAllSessions,
}: {
  project: ProjectInfo;
  rows: Row[];
  now: number;
  /** The most live sessions sharing one checkout. */
  sharedBy: number;
  /** The accounts card (who starts work here). */
  accounts: ReactNode;
  /** The checkouts card, when there are several. */
  checkouts: ReactNode;
  /** 0.3: its sessions open now (AI Juggler's and other apps'). */
  open: ProjectOpen | undefined;
  /** 0.3: every account that worked here. */
  accountsUsed: string[];
  onOpenSession: (id: string) => void;
  onAllSessions: () => void;
}): JSX.Element {
  const [split, setSplit] = useState<Split>("profile");
  const month = useUsageHistory("30d", split, { project: project.id }, 0);
  const week = useUsageHistory("7d", "profile", { project: project.id }, 0);
  const data = month.data;
  const cut = month.cut;
  const series = useMemo(() => (data && data.edges_ms.length === cut.edges.length ? chartSeries(data, split, "tokens") : []), [data, split, cut.edges.length]);
  const live = rows.filter((row) => row.live);
  const needs = live.filter((row) => row.railState === "asks_you").length;
  const taskCounts = useProjectTasks(project.id);
  const tasks = openTasks(taskCounts);
  const last = lastWorked(project) || rows[0]?.last || 0;
  const apps = open?.apps ?? 0;
  const daily = data ? data.edges_ms.slice(1).map((_, i) => data.series.reduce((sum, entry) => sum + (entry.io[i] ?? 0), 0)) : [];
  // The standing loading rule: until the month's figures come, the
  // charts are their skeletons, shaped like what lands.
  const loading = data === null && month.error === null;
  return (
    <div className="@container flex flex-col gap-grid" data-testid="project-visual-overview" aria-busy={loading || undefined}>
      {loading && <BusyLine label="Loading this project's usage" />}
      <div className="grid grid-cols-2 gap-grid @min-[860px]:grid-cols-4" data-testid="project-summary">
        <StatTile
          label="Open sessions"
          icon={<IconPlay width={15} height={15} />}
          value={open?.open ?? live.length}
          unit="count"
          note={openNote(open?.open ?? live.length, { apps, needs, working: open?.working ?? 0, last, now })}
          testId="tile-open"
        />
        <StatTile
          label="Tasks"
          icon={<IconTasks width={15} height={15} />}
          value={tasks?.open ?? null}
          unit="count"
          loading={taskCounts === null}
          note={taskCounts === null ? undefined : <span data-testid="tile-tasks-note">{taskWords(taskCounts)}</span>}
          testId="tile-tasks"
        />
        <WeekTokensTile week={week.data} trend={daily} rows={rows} now={now} />
        <StatTile
          label="Apps used"
          icon={<IconUser width={15} height={15} />}
          value={accountsUsed.length}
          unit="count"
          note={<span className="block truncate" title={accountsUsed.join(", ")}>{accountsUsed.length === 0 ? "None yet" : accountsUsed.join(", ")}</span>}
          testId="tile-accounts"
        />
      </div>
      <div className={GRID}>
        <ProjectActivity project={project} split={split} onSplit={setSplit} month={month} series={series} loading={loading} rows={rows} now={now} />
        <WhoDidTheWork project={project} data={data} loading={loading} rows={rows} />
        <OpenSessions projectId={project.id} rows={rows} onAll={onAllSessions} onOpenSession={onOpenSession} className="@min-[1400px]:col-span-2" />
        <CheckoutCallout project={project} sharedBy={sharedBy} />
        {accounts}
        <Travelled project={project} data={data} loading={loading} cut={cut} onOpenSession={onOpenSession} />
        {checkouts}
      </div>
    </div>
  );
}

type Split = "profile" | "tool" | "model";

/** The Activity card: new tokens per day, split by App, tool or model;
 * its legend and chart are skeletons until the month's figures come. */
function ProjectActivity({ project, split, onSplit, month, series, loading, rows, now }: { project: ProjectInfo; split: Split; onSplit: (split: Split) => void; month: ReturnType<typeof useUsageHistory>; series: ReturnType<typeof chartSeries>; loading: boolean; rows: Row[]; now: number }): JSX.Element {
  const cut = month.cut;
  return (
    <Section
      title="Activity"
      icon={<IconChart />}
      sub={`new tokens on ${project.name}, per day`}
      className={SPAN.wide}
      busy={month.loading && month.data !== null}
      loading={loading}
      testId="project-activity"
      actions={
        <Segmented
          label="Split by"
          size="sm"
          segments={[
            { value: "profile", label: "App" },
            { value: "tool", label: "Tool" },
            { value: "model", label: "Model" },
          ]}
          value={split}
          onChange={onSplit}
        />
      }
    >
      {loading ? <LegendSkeleton items={2} /> : <Legend label="Series" items={series.map((entry) => ({ key: entry.key, label: entry.label, color: entry.color, value: short(entry.values.reduce((a, b) => a + b, 0), "tokens") }))} />}
      <ChartBody empty={month.data === null || month.data.totals.messages === 0} emptyWords={activityEmpty(month.data, ranWithin(rows, now, 30))} height={240} table={{ columns: [], rows: [] }} showTable={false} caption="" loading={loading} skeleton={<ChartSkeleton height={240} buckets={cut.edges.length - 1} />}>
        <TimeChart edges={cut.edges} series={series} unit="tokens" height={240} label={`Tokens per day on ${project.name}`} bucketWords={bucketWords(cut.step)} tickWords={tickWords(cut.step)} shade={weekend(cut.step)} />
      </ChartBody>
    </Section>
  );
}

/** The Open sessions tile's line: nothing running and when it last
 * worked, or its apps, who needs you and what works. */
function openNote(count: number, { apps, needs, working, last, now }: { apps: number; needs: number; working: number; last: number; now: number }): string {
  if (count === 0) return `Nothing running here${last > 0 ? ` · last worked ${agoWords(last, now)}` : ""}`;
  return [apps > 0 && `${apps} ${apps === 1 ? "app" : "apps"}`, needs > 0 && `${needs} ${needs === 1 ? "needs" : "need"} you`, working > 0 && `${working} working`].filter(Boolean).join(" · ");
}

/** The activity chart with nothing on it: never "no usage" beside
 * sessions that ran (D-103.9). */
function activityEmpty(data: ReturnType<typeof useUsageHistory>["data"], ran: number): string {
  if (data === null) return "Couldn't read this project's usage.";
  return ran > 0 ? `No token use is recorded in the files of its ${ran === 1 ? "session" : `${ran} sessions`} in the last 30 days` : "No usage here in the last 30 days";
}

/** How the work travelled: who worked here day by day, and each move. */
function Travelled({ project, data, loading, cut, onOpenSession }: { project: ProjectInfo; data: ReturnType<typeof useUsageHistory>["data"]; loading: boolean; cut: ReturnType<typeof useUsageHistory>["cut"]; onOpenSession: (id: string) => void }): JSX.Element {
  const [moved, setMoved] = useState(false);
  useEffect(() => {
    let alive = true;
    // Only whether one moved: a page of one work.
    switchGraphOverview(project.id, { cursor: null, limit: 1 }).then(
      (works) => alive && setMoved(works.items.length > 0),
      () => undefined,
    );
    return () => {
      alive = false;
    };
  }, [project.id]);
  const lanes =
    data && data.group_by === "profile"
      ? data.series.slice(0, 5).map((entry) => ({ key: entry.key, label: entry.label, color: seriesColor("profile", entry.key), values: entry.io }))
      : (data?.by_profile ?? []).slice(0, 5).map((share) => ({ key: share.key, label: share.label, color: seriesColor("profile", share.key), values: [] as number[] }));
  const moves = (data?.switches ?? []).map((move) => ({ at: move.at_ms, from: move.from_profile, to: move.to_profile, words: move.state }));
  const only = lanes[0]?.label;
  return (
    <Section title="How this work travelled" icon={<IconRoute />} sub="who worked here, day by day; arrows are moves between apps" className={SPAN.full} loading={loading} testId="project-switch-graph-card">
      {loading ? (
        <LanesSkeleton lanes={2} days={cut.edges.length - 1} />
      ) : lanes.length === 0 || lanes.every((lane) => lane.values.length === 0) ? (
        // AJ-E3604 (D-117): the empty line without a box (no dashed borders).
        <p className="px-4 py-6 text-center text-meta text-ink-2">
          {data === null ? "Couldn't read this project's usage." : "No work here in the last 30 days. When a session here moves to another app, the move shows on this line."}
        </p>
      ) : (
        <Timeline lanes={lanes} edges={cut.edges} moves={moves} label={`Who worked on ${project.name}, day by day`} bucketWords={bucketWords(cut.step)} tickWords={tickWords(cut.step)} />
      )}
      {data && moves.length === 0 && lanes.length > 0 && (
        <p className="text-label text-muted" data-testid="travelled-none">
          {/* 0.5.1 B3 (32-graph): never "no moves" right above Every move's
              list of them; those are older than this range. */}
          {moved
            ? `No moves in these 30 days; every move, the older ones too, is under Every move below.`
            : lanes.length === 1
              ? `No moves yet: all work here ran on ${only}. A move to another app, with its history and tasks, shows as an arrow.`
              : `No moves between apps in this range: ${lanes.length} apps worked here side by side. A move to another app, with its history and tasks, shows as an arrow.`}
        </p>
      )}
      {moved && (
        // 0.5.1 F78: a fold by its heading alone, never a box round the
        // steps (each step is its own tone card: no box in a box).
        <Disclosure open tone="heading" className="pt-1" summary="Every move, with resume and export">
          <div className="pt-3">
            <SwitchGraph projectId={project.id} onOpenSession={onOpenSession} />
          </div>
        </Disclosure>
      )}
    </Section>
  );
}
