/**
 * D-117 (AJ-E3604, Projects, calm): the Projects screen's and a project
 * page's reference world, shared by the attention budget
 * (`attention-budget.spec.ts` (xviii)) and the review page's captures
 * (`calm-captures.spec.ts`). Generic names only.
 *
 * Twelve projects (the task's user story), two days:
 * - **typical**: one project with a stuck session (L2: the one loud row),
 *   one with work done to review (L1, a note), two with something
 *   working, the rest quiet with their history;
 * - **busy**: the gallery's every-status sessions (ai-juggler with a
 *   stuck session, one that stopped with an error and one to review;
 *   storefront asking and at its limit; sacrificial's desktop app
 *   crashed) beside nine quiet projects, one whose folder moved.
 * ai-juggler's checkout has files not committed and a rules file that
 * differs (its Overview's notes); two of its sessions share it.
 */
import { allStatuses, type FixtureSet } from "../fixtures";
import { EXAMPLE_PROJECT_SYNC } from "../../../src/preview/project-sync";

const MIN = 60_000;
const H = 60 * MIN;
const T0 = allStatuses.now_ms ?? 0;

const project = (n: number, name: string, swatch: number, agoMin: number, over: Record<string, unknown> = {}) => ({
  id: `proj-${n}`,
  root: `/Users/you/code/${name}`,
  name,
  last_activity_ms: T0 - agoMin * MIN,
  active_instance: null,
  accounts_used: ["Work Max"],
  instance_count: 0,
  history_sessions: 6 + n,
  history_last_used_ms: T0 - agoMin * MIN,
  repo: null,
  missing: false,
  mark: { letters: name.slice(0, 2).toUpperCase(), swatch, shows: "letters" },
  ...over,
});

/** The three the every-status sessions run in, then nine quiet ones. */
const PROJECTS = [
  project(1, "ai-juggler", 4, 1),
  project(2, "storefront", 2, 60, { accounts_used: ["Personal"] }),
  project(3, "sacrificial", 9, 10, { accounts_used: ["Fake Desk"] }),
  project(4, "billing-api", 0, 3 * H / MIN),
  project(5, "docs-site", 6, 5 * H / MIN, { accounts_used: ["Personal"] }),
  project(6, "data-pipeline", 1, 26 * H / MIN),
  project(7, "mobile-app", 3, 30 * H / MIN, { accounts_used: ["Work Max", "Personal"] }),
  project(8, "design-tokens", 7, 2 * 24 * H / MIN),
  project(9, "infra", 10, 3 * 24 * H / MIN),
  project(10, "blog", 5, 4 * 24 * H / MIN, { accounts_used: ["Personal"] }),
  project(11, "photo-exports", 8, 6 * 24 * H / MIN),
  project(12, "old-prototype", 11, 9 * 24 * H / MIN),
];

const session = (id: string) => allStatuses.sessions.find((s) => s.id === id)!;

/** One stuck session among twelve projects (the user story): billing-api
 * holds it; ai-juggler has one working and one done to review;
 * sacrificial's desktop app works. */
export const PROJECTS_TYPICAL: FixtureSet = {
  ...allStatuses,
  projects: PROJECTS,
  sessions: [
    session("sess-2"),
    { ...session("sess-4"), project_id: "proj-4", git_branch: "fix/retries", title: "Retry failed webhooks" },
    session("sess-6"),
    session("sess-7"),
    session("sess-desktop-1"),
  ],
};

/** The every-status sessions beside nine quiet projects; old-prototype's
 * folder moved. Two of ai-juggler's live sessions share its checkout. */
export const PROJECTS_BUSY: FixtureSet = {
  ...allStatuses,
  projects: PROJECTS.map((p) => (p.id === "proj-12" ? { ...p, missing: true } : p)),
};

/** ai-juggler's checkout: files not committed, ahead of its upstream. */
const PROJECT_GIT = {
  "proj-1": { branch: "feat/read-model", changed: 12, untracked: 3, ahead: 2, behind: 0, worktree: false, created_by_juggler: false, path: "/Users/you/code/ai-juggler" },
};

export type ProjectsDay = "typical" | "busy";

/** Each day's seams on window: the world, the checkout and its rules. */
export function projectsSeams(day: ProjectsDay): Record<string, unknown> {
  return { __AIJ_FIXTURE__: day === "busy" ? PROJECTS_BUSY : PROJECTS_TYPICAL, __AIJ_PROJECT_GIT__: PROJECT_GIT, __AIJ_PROJECT_SYNC__: EXAMPLE_PROJECT_SYNC };
}
