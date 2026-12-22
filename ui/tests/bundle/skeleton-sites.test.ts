// @vitest-environment node
/**
 * AJ-E1552 — no skeleton outside a read's loading state. A component that
 * draws a skeleton (`bg-skeleton`, a `…Skeleton` or `Placeholder`
 * component, `AppRowPending`) does it through `LoadingState`
 * (components/LoadingState.tsx), which draws it only while its read
 * loads, with "Still loading…" and a deadline (lib/loading). The
 * skeletons themselves, and the boundaries that draw one only while code
 * loads, are listed with why. Sites from before the primitive are a
 * ratchet: each may only lose skeletons, and leaves the list once it is
 * on the primitive; a new site can't be added to it.
 */
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const SRC = fileURLToPath(new URL("../../src", import.meta.url));
const MARKER = /bg-skeleton|skeleton-bone|<(Bone|TextBone|TextLines|NumberBone|IconBone|ButtonBone|RingBone|GaugeBones|StatTileBones|RowBones)\b|<[A-Z][A-Za-z]*Skeleton\b|<AppRowPending|<Placeholder\b|<RowPlaceholders/g;

/** Skeletons themselves, and boundaries that draw one only while code loads. */
const BY_DESIGN: Record<string, string> = {
  "components/AppIcon.tsx": "an icon's pulse while its picture is read; at the deadline (useLoadDeadline) it shows its letters instead: an icon's slot has no room for words or Retry (AJ-E1552)",
  "components/ListSkeleton.tsx": "the list skeleton itself",
  "components/skeleton/Bones.tsx": "the skeleton kit's bones themselves",
  "components/skeleton/Blocks.tsx": "the skeleton kit's blocks themselves",
  "components/skeleton/Charts.tsx": "the skeleton kit's chart shapes themselves",
  "components/skeleton/Region.tsx": "the skeleton kit's region itself",
  "components/skeleton/index.ts": "the skeleton kit's index",
  "pages/PageSkeleton.tsx": "an object page's frame, a pool's page and Continue on's apps while they are read: the shapes themselves (drawn by AppPage, SubscriptionPage, PoolPage, ContinueOn)",
  "pages/PoolPage.tsx": "the pool page's frame while the pool is read (the shell's read; the page's own reads have their states)",
  "screens/settings/parts.tsx": "a setting row's line and switch bones, the shapes themselves",
  "components/charts/ChartCard.tsx": "ChartBody's skeleton, drawn only while its owner says its read loads (Usage's dashboard keeps the clock)",
  "components/usage/Activity.tsx": "When you work's and Sessions' skeletons, drawn only while Usage's read loads (the dashboard keeps its clock)",
  "components/usage/TopLists.tsx": "the top lists' row skeletons, drawn only while Usage's read loads (the dashboard keeps its clock)",
  "components/usage/CostCuts.tsx": "Cost by account's table skeleton, drawn only while the cost cuts' read loads (Usage keeps its clock)",
  "components/usage/CostReview.tsx": "the costliest sessions' rows while the week is read (a dialog over Usage)",
  "components/usage/Runway.tsx": "a runway card's gauges and week while its limits' first read loads (RunwayCards' kept read)",
  "pages/project/WhoDidTheWork.tsx": "its donut's skeleton, drawn only while the project's usage read loads (the Overview keeps it)",
  "pages/project/Overview.tsx": "the project's usage charts while their read loads (useUsageHistory's kept read)",
  "pages/session-usage/SessionUsage.tsx": "the session's usage charts while its read loads (its kept read, which says when it failed)",
  "components/bot/memory/MemoryMap.tsx": "the map's ghost nodes while the map is drawn (its list beside it holds the same items)",
  "components/TerminalView.tsx": "the terminal's replay rows while what it printed is read back (SK-23)",
  "components/RailFolded.tsx": "the folded rail's icons while the sessions' first read loads (the shell's read has the deadline, as the rail's)",
  "pages/session/ConversationImage.tsx": "a picture's box at its own size while the picture is read; a failed read says so with Try again",
  "components/Placeholder.tsx": "the row placeholders themselves",
  "components/HomeFeedSkeleton.tsx": "the feed's row skeleton itself (HomeFeed draws it through LoadingState while its first page is read) and, at most FEED_HOLD_MS, while Needs you now above it settles (FeedHold, 0.5.11)",
  "components/ScreenBoundary.tsx": "AreaSkeleton, drawn only as a lazy part's Suspense fallback (AJ-E1549)",
  "shell/screens.tsx": "the Privacy redirect's one frame (AJ-E1549)",
  "screens/projects/ProjectRow.tsx": "ProjectRowSkeleton, the row skeleton itself (drawn by ProjectsScreen through LoadingState)",
  "components/SignInCard.tsx": "the sign-in terminal's list skeleton, drawn only as the lazy TerminalView's fallback while its code loads, so the frame is never blank (AJ-E1549 R3, F13)",
  "pages/pool/PoolPanel.tsx": "the Tasks and Messages tabs' list skeletons, drawn only as a lazy part's fallback while its code loads (AJ-E1552)",
  "components/bot/BotPage.tsx": "What Bot remembers' list skeleton, drawn only as the lazy memory screen's fallback while its code loads (0.5.6)",
  "components/bot/BotMemories.tsx": "the Map and Upkeep views' skeletons, drawn only as their lazy parts' fallbacks while their code loads (0.5.6)",
};

/** Before the primitive (AJ-E1552): the skeletons each draws today. Only
 * falls; a file moved onto LoadingState leaves this list. The standing
 * loading rule (2026-12-18) put these on the skeleton kit where each
 * said "Loading…" or "Reading…" in words before; their reads keep no
 * deadline of their own yet, so each still owes a move onto
 * LoadingState (with its Retry), and may only shrink meanwhile. */
const LEGACY: Record<string, number> = {
  "components/AccountRunway.tsx": 1,
  "components/AgentTools.tsx": 7,
  "components/BetaMatrix.tsx": 3,
  "components/EnvOverlayEditor.tsx": 1,
  "components/ExpertSetup.tsx": 4,
  "components/FigureheadCloudCard.tsx": 2,
  "components/PortMap.tsx": 1,
  "components/ProjectSyncSheet.tsx": 1,
  "components/RecipeOptions.tsx": 1,
  "components/SwitchBackFlow.tsx": 4,
  "components/SwitchGraph.tsx": 1,
  "components/bot/BotReports.tsx": 3,
  "components/bot/BotStatus.tsx": 1,
  "pages/AccountPage.tsx": 5,
  "pages/app/AppLaunchSettings.tsx": 6,
  "pages/app/AppPage.tsx": 1,
  "pages/app/FindProfiles.tsx": 1,
  "pages/floor/FloorList.tsx": 1,
  "pages/pool/setup/PoolSentences.tsx": 1,
  "pages/session/ContinueFold.tsx": 1,
  "pages/session/ContinueOn.tsx": 1,
  "pages/subscription/SubscriptionPage.tsx": 1,
  "screens/AddProviderSheet.tsx": 3,
  "screens/FirstRunFoundRow.tsx": 1,
  "screens/FleetScreen.tsx": 5,
  "screens/FreshAppParts.tsx": 1,
  "screens/accounts/AppsSection.tsx": 1,
  "screens/accounts/ServiceAccountSheet.tsx": 7,
  "screens/new-session/StatedChoice.tsx": 1,
  "screens/pools/NewPoolReview.tsx": 1,
  "screens/settings/AgentAccessPane.tsx": 2,
  "screens/settings/MovingSection.tsx": 1,
  "shell/pages.tsx": 3,
};

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return sources(path);
    return path.endsWith(".tsx") && !/\.test\.tsx$/.test(path) ? [path] : [];
  });
}

const sites = sources(SRC)
  .map((path) => ({ file: relative(SRC, path).split("\\").join("/"), text: readFileSync(path, "utf8") }))
  // On the primitive: drawn through LoadingState, or on the same clock
  // (lib/loading's useLoadDeadline / useReadState: Still loading after
  // 3 s, an error at the deadline).
  .map(({ file, text }) => ({ file, count: text.match(MARKER)?.length ?? 0, onPrimitive: /from "[./]+(components\/)?LoadingState"/.test(text) || /\b(useLoadDeadline|useReadState|useRetriedRead)\(/.test(text) }))
  .filter((site) => site.count > 0);

describe("skeletons are drawn only while a read loads (AJ-E1552)", () => {
  it("every skeleton site is on LoadingState, a skeleton by design, or a legacy site that only shrinks", () => {
    const problems: string[] = [];
    for (const site of sites) {
      if (site.onPrimitive || BY_DESIGN[site.file]) continue;
      const allowed = LEGACY[site.file];
      if (allowed === undefined) problems.push(`${site.file}: draws ${site.count} skeleton(s) outside LoadingState; draw it through LoadingState (components/LoadingState.tsx)`);
      else if (site.count > allowed) problems.push(`${site.file}: ${site.count} skeletons, was ${allowed}; a new one goes through LoadingState`);
    }
    expect(problems).toEqual([]);
  });

  it("the legacy list only shrinks: a site that left it, or lost skeletons, is taken off or lowered", () => {
    const now = new Map(sites.map((site) => [site.file, site]));
    const stale = Object.entries(LEGACY).flatMap(([file, allowed]) => {
      const site = now.get(file);
      if (!site || site.onPrimitive) return [`${file}: no longer a legacy site; take it off LEGACY`];
      return site.count < allowed ? [`${file}: ${site.count} skeletons now, lower LEGACY from ${allowed}`] : [];
    });
    expect(stale).toEqual([]);
  });

  it("the Account card, the 0.5.0 Nightly's stuck skeleton, is on the primitive", () => {
    expect(sites.find((site) => site.file === "screens/accounts/AccountCard.tsx")?.onPrimitive).toBe(true);
  });
});
