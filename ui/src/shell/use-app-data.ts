/**
 * The app's working set (AJ-E2018: moved out of App): projects, sessions,
 * accounts and launch settings, read together and again on every change
 * the backend tells of, with each session's freshness.
 */
import { PROMPT_CHANGED } from "../lib/ipc/os-prompts";
import { useCallback, useEffect, useMemo, useState } from "react";
import { accountsList } from "../lib/ipc/accounts";
import { publishAgentTools } from "../lib/agent-tools";
import { fetchAppInfo, onAppReady } from "../lib/ipc/app-lifecycle";
import { setReservedKeys } from "../lib/shortcut-bindings";
import { onConversationsChanged } from "../lib/ipc/conversations";
import { instancesList, onSessionsUpdated } from "../lib/ipc/instances";
import { launchRecipesList } from "../lib/ipc/launch";
import { projectsBackfill, projectsList } from "../lib/ipc/project-folders";
import { onTerminalExit, terminalSpawnLogin } from "../lib/ipc/terminal-io";
import { SIGN_IN_FOLDER, type SignInFolder } from "../lib/sign-in-folder";
import { showToast } from "../components/Toast";
import { errorText } from "../lib/bridge";
import { statsEvent } from "../lib/ipc/usage-stats";
import { switchBackSuggestions, type SwitchBackSuggestionData } from "../lib/ipc/switchBack";
import { backendAnswered, backendFailed } from "../lib/backend-health";
import { singleFlight, useLiveDeltas, type Freshness } from "../lib/live-deltas";
import { withMarks } from "../lib/palette";
import { withFolderMarks } from "../lib/marks";
import { keepIfSame } from "../lib/same";
import { withDeadline } from "../lib/loading";
import { coalesced } from "../lib/shown-window";
import { useWithSelected } from "../lib/session-lookup";
import { useLoginTerminals } from "./use-login-terminals";
import { staleSubscriptions } from "../lib/subscriptions";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { AppInfo } from "../types/generated/AppInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { LaunchRecipeInfo } from "../types/generated/LaunchRecipeInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import type { Selection } from "./selection";

/** AJ-E1103: the board became interactive once, after launch. */
let boardInteractiveCounted = false;

/** How a sign-in's terminal joins: shown at once or not, and its App. */
export type LoginTerminalOptions = { select?: boolean; account?: string };

export function useAppData(selection: Selection, openPage: (next: Selection) => void) {
  // Freshness per Instance id: when each value class was last sampled.
  // Seeded at list load and refreshed by the resource/quota ticks; the
  // `__AIJ_SAMPLED_AT__` hook exists for the visual fixtures (stale-row
  // captures) exactly like `__AIJ_FIXTURE__`.
  const [freshness, setFreshness] = useState<Freshness>({});
  const baselineFreshness = useCallback((ids: string[]): Freshness => {
    const forced = (window as unknown as { __AIJ_SAMPLED_AT__?: Record<string, number> })
      .__AIJ_SAMPLED_AT__;
    const at = Date.now();
    const map: Freshness = {};
    for (const id of ids) {
      map[id] = {
        resources: forced?.[id] ?? at,
        quota: forced?.[id] ?? at,
      };
    }
    return map;
  }, []);
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [projects, setProjects] = useState<ProjectInfo[]>([]);
  // The working set; a session past it joins while selected (session-lookup).
  const [workingSessions, setSessions] = useState<InstanceInfo[]>([]);
  const sessions = useWithSelected(workingSessions, selection.kind === "session" ? selection.id : null);
  // AJ-E1007/E1502: archived Instances, and a forgotten project and its (ended)
  // sessions, leave the rail and New session until it's used again; History keeps them.
  const shownProjects = useMemo(() => projects.filter((project) => !project.forgotten), [projects]);
  const railSessions = useMemo(() => {
    const forgotten = new Set(projects.filter((project) => project.forgotten).map((project) => project.id));
    return sessions.filter((row) => row.lifecycle !== "archived" && !(row.project_id !== null && forgotten.has(row.project_id)));
  }, [sessions, projects]);
  const [accounts, setAccounts] = useState<AccountInfo[]>([]);
  const [profiles, setProfiles] = useState<LaunchRecipeInfo[]>([]);
  // AJ-E1503 Req.4: until the first load answers, lists show row-shaped
  // placeholders, never a false "nothing here".
  const [loaded, setLoaded] = useState(false);
  // AJ-E207: the suggested returns (reset-trigger cards).
  const [switchBackCards, setSwitchBackCards] = useState<SwitchBackSuggestionData[]>([]);

  useEffect(() => {
    // AJ-E2905 R7: the system's reserved keys come with the app info.
    const take = (next: AppInfo | null): void => {
      if (next) setReservedKeys(next.reserved_keys);
      setInfo(next);
    };
    void fetchAppInfo().then(take);
    return onAppReady(take);
  }, []);

  const refresh = useMemo(() => singleFlight(async () => {
    try {
      // AJ-E1552: within the read deadline, or it failed (logged): the
      // window's first skeleton never waits for ever.
      const [projectRows, sessionRows, accountRows, profileRows, backSuggestions] = await withDeadline(
        "the app's lists",
        Promise.all([
          projectsList(),
          instancesList(),
          accountsList(),
          launchRecipesList(),
          switchBackSuggestions().catch(() => []),
        ]),
      );
      // AJ-E805: an equal answer keeps its identity, so the shell doesn't
      // draw again (with sessions at work this read runs every few seconds).
      const projectsNow = withMarks(projectRows); // AJ-E1532: each project its mark
      const accountsNow = withFolderMarks(accountRows); // AJ-E3206: each App's and Account's colour, each folder its initials
      setProjects((was) => keepIfSame(was, projectsNow));
      setSessions((was) => keepIfSame(was, sessionRows));
      setAccounts((was) => keepIfSame(was, accountsNow));
      publishAgentTools(accountRows); // AJ-E3002 R3: which Apps' sessions get the agent tools
      setProfiles((was) => keepIfSame(was, profileRows));
      setSwitchBackCards((was) => keepIfSame(was, backSuggestions));
      if (!boardInteractiveCounted) {
        boardInteractiveCounted = true;
        statsEvent("perf.board_interactive_ms", {}, performance.now());
      }
      setFreshness((current) => {
        // Keep known sample times; new rows get the load baseline.
        const baseline = baselineFreshness(sessionRows.map((row) => row.id));
        const next: Freshness = { ...baseline };
        for (const [id, sampled] of Object.entries(current)) {
          if (next[id]) next[id] = sampled;
        }
        return keepIfSame(current, next);
      });
      backendAnswered();
    } catch (cause) {
      // AJ-E2504 (§3, §8): never swallowed — the last data stays, the window
      // says the service stopped answering, and the cause goes to the console.
      console.warn("AI Juggler: the refresh failed", cause);
      backendFailed();
    } finally {
      setLoaded(true);
    }
  }), [baselineFreshness]);

  // An account added, renamed, signed in or removed: the app's lists now,
  // and the accounts' sign-ins on the next view of them.
  const accountsChanged = useCallback(() => {
    staleSubscriptions();
    void refresh();
  }, [refresh]);

  // Day one: the REAL project history from imported transcripts (an idempotent
  // scan); AJ-E1529: again when the files change (not when only what's open
  // did), and when sessions change. AJ-E805: a burst of either reads the
  // lists at once, then at most once a second.
  // AJ-E805 R3 (idle CPU, 0.5.3): a change of the conversation index reads
  // the projects alone (what it can change: a project's last use, a new
  // one); the sessions, Accounts, setups and switch-backs come with their
  // own events. It read all five lists every time: about 49 reads a minute
  // with ten sessions at work, nearly all with the answer shown already.
  const refreshProjects = useMemo(() => singleFlight(async () => {
    try {
      const projectsNow = withMarks(await withDeadline("the projects", projectsList()));
      setProjects((was) => keepIfSame(was, projectsNow));
    } catch (cause) {
      console.warn("AI Juggler: the projects' refresh failed", cause);
    }
  }), []);
  useEffect(() => {
    void projectsBackfill().then(() => void refresh());
    void refresh();
    const reads = coalesced(() => void refresh());
    const projectReads = coalesced(() => void refreshProjects());
    const stops = [onConversationsChanged((change) => change === "index" && projectReads.ask()), onSessionsUpdated(reads.ask)];
    // 0.5.8 RC: a folder or disk just allowed (or asked about) fills in
    // what was held, without a restart: the projects' repositories again,
    // then the lists with their branches, changes and icons.
    const allowed = () => void projectsBackfill().then(() => reads.ask());
    window.addEventListener(PROMPT_CHANGED, allowed);
    return () => {
      reads.stop();
      projectReads.stop();
      stops.forEach((stop) => stop());
      window.removeEventListener(PROMPT_CHANGED, allowed);
    };
  }, [refresh, refreshProjects]);

  // AJ-E402/E401: the 5 s resource and 30 s quota ticks, merged by id.
  useLiveDeltas(setSessions, setFreshness);

  // AJ-E1553: the sign-ins, from the backend (a finished one leaves the
  // rail; its App reads ready: the lists are read again).
  const { loginTerminals, opened } = useLoginTerminals(accountsChanged);
  // A terminal ended: what it changed (a sign-in, a session) is read again.
  useEffect(() => onTerminalExit(() => void refresh()), [refresh]);

  // Login flows (Accounts screen) hand their terminal here; it joins the
  // Sessions rail list and gets selected.
  const openLoginTerminal = useCallback((id: string, title: string, options?: LoginTerminalOptions) => {
    // A sign-in may change what the accounts read says: the next view of
    // them reads it again.
    staleSubscriptions();
    opened({ id, title, ended: false, account: options?.account, state: "running" });
    if (options?.select === false) return; // Add account shows it in its own step
    openPage({ kind: "login", id }); // the panel must show the terminal, not stay on Accounts
  }, [openPage, opened]);

  // D-181: a folder's CLI signed in again from where its ended sign-in
  // shows (the limits probe's card), as Home's Sign in does.
  useEffect(() => {
    const signIn = (event: Event) => {
      if (!(event instanceof CustomEvent)) return;
      const folder: Partial<SignInFolder> | null = event.detail;
      if (!folder?.id) return;
      void terminalSpawnLogin(folder.id).then(
        (terminal) => openLoginTerminal(terminal.id, `Sign in · ${folder.label}`, { account: folder.id }),
        (cause) => showToast({ tone: "warning", message: `Couldn't start the sign-in: ${errorText(cause)}` }),
      );
    };
    window.addEventListener(SIGN_IN_FOLDER, signIn);
    return () => window.removeEventListener(SIGN_IN_FOLDER, signIn);
  }, [openLoginTerminal]);

  return {
    info, projects, sessions, shownProjects, railSessions, accounts, profiles, loaded, freshness,
    loginTerminals, switchBackCards, refresh, accountsChanged, openLoginTerminal,
  };
}
