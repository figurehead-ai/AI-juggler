/**
 * AJ-E2018 — what the shell opens over the work area: the port warning,
 * the prompts that wait for their moment, the palette, first run and Add
 * account, the limit and switch flows, the New session and New project
 * sheets, and the toast a close that hid the window owes (D-112).
 */
import { useCallback, useEffect, useRef, type JSX } from "react";
import { CrashReportPrompt } from "../components/CrashReports";
import { FleetPromptDialog } from "../components/FleetPromptDialog";
import { IdentityMismatchDialog } from "../components/IdentityMismatchDialog";
import { IsolationOfferDialog } from "../components/IsolationOfferDialog";
import { paletteSelection } from "../components/PaletteActions";
import { PoolSheetHost } from "../components/PoolSheetHost";
import { QuickReplyHost } from "../components/QuickReplyHost";
import { QuitSheet } from "../components/QuitSheet";
import { RecoverySummaryDialog } from "../components/RecoverySummaryDialog";
import { ReportBugHost } from "../components/ReportBugSheet";
import { RestartAppHost } from "../components/RestartApp";
import { ToastHost } from "../components/Toast";
import { UsageStatsReconsent } from "../components/UsageStatsReconsent";
import { watchCloseNote } from "../lib/close-note";
import { desktopFocus } from "../lib/ipc/desktop";
import { fleetRemoteFocus } from "../lib/ipc/fleet-remote";
import { goToHotkeySet } from "../lib/ipc/settings";
import { funnelEvent, funnelStep } from "../lib/funnel";
import { lazyNamed, usePartShown } from "../lib/lazy";
import { cliAppId } from "../lib/app-name";
import { openWatches } from "../lib/watches-open";
import { expectArrival } from "../lib/arriving";
import { setCentreOpen } from "../lib/notices-store";
import { TourHost } from "../components/tour/TourHost";
import { useOtherDiskCommand } from "../components/FolderAccess";
import { AddProviderSheet, FirstRun, LimitDialog, SetupWizard, NewProjectSheet, NewSessionModal, PortWarningSheet, ShortcutSheet, SwitchBackFlow, SwitchFlow } from "../lazyParts";
import type { Shell } from "./use-shell";

const GoToPalette = lazyNamed(() => import("../components/GoToPalette"), "GoToPalette", true); // AJ-E2901: out of the first bundle, fetched first after paint (⌘K is the key used soonest)

export function ShellOverlays({ shell }: { shell: Shell }): JSX.Element {
  const { portWarning, recovery, sessions, projects, accounts, refresh, selectSession, inspectRemote, switchFlow, limitFor, newSheet, selection } = shell;
  // F49: New session shows once its code is here, never behind Suspense's 300 ms reveal.
  const newSheetShown = usePartShown(NewSessionModal, newSheet.open);
  // 0.5.8 RC: ⌘K finds "Read projects on Dev" while they wait.
  const otherDisk = useOtherDiskCommand();
  // D-112: the toast the first close that hid the window owes.
  useEffect(() => watchCloseNote(), []);
  // F68: New project hands its folder to New session (flow (b)'s start).
  const fromNewProject = useRef(false);
  const { setNewProjectDir } = shell;
  const showNewSheet = newSheet.show;
  const openOnFolder = useCallback(
    (dir: string) => {
      fromNewProject.current = true;
      setNewProjectDir(null);
      showNewSheet({ dir });
    },
    [setNewProjectDir, showNewSheet],
  );
  return (
    <>
      {portWarning && (
        <div className="pointer-events-auto absolute inset-x-0 top-3 z-40 mx-auto w-fit max-w-[560px]">
          <PortWarningSheet
            warning={portWarning.warning}
            onFreePort={() => shell.setPortWarning(null)}
            onLaunchAnyway={() => {
              const proceed = portWarning.proceed;
              shell.setPortWarning(null);
              proceed();
            }}
          />
        </div>
      )}

      <UsageStatsReconsent />
      <CrashReportPrompt />
      {recovery !== null && (
        <RecoverySummaryDialog
          summary={recovery}
          onDismiss={() => {
            shell.setRecovery(null);
            void import("../lib/ipc/cleanup").then((bridge) => bridge.recoverySummaryDismiss());
          }}
        />
      )}

      {/* AJ-E709: "Ask each time" — a paired machine waits for this Mac's user. */}
      <FleetPromptDialog />
      <IdentityMismatchDialog recipes={shell.profiles} />
      <IsolationOfferDialog />
      <GoToPalette
        open={shell.goToOpen}
        onClose={() => shell.setGoToOpen(false)}
        sessions={sessions}
        onFocusWindow={(instance) => {
          void desktopFocus(instance.id).then(() => {
            void refresh();
            selectSession(instance.id);
          });
        }}
        onOpenSession={selectSession}
        remoteMachines={shell.remoteMachines ?? []}
        onFocusRemote={(machineId, instanceId) => {
          void fleetRemoteFocus(machineId, instanceId).then((outcome) => {
            shell.setRemoteFocusOutcome({ machineId, instanceId, outcome });
            inspectRemote(machineId, instanceId);
          });
        }}
        onOpenRemote={inspectRemote}
        hotkey={shell.goToHotkey}
        onHotkeyChange={async (combo) => (await goToHotkeySet(combo), shell.setGoToHotkey(combo))}
        selected={paletteSelection(shell.selectedSession, shell.selectedProject, shell.selectedAccount, shell.selectedProvider?.id ?? null)}
        selectedConversation={selection.kind === "conversation" ? { accountId: selection.accountId, id: selection.id } : null}
        app={{
          openScreen: (id) => (id === "home" ? shell.openHome() : id === "settings" ? shell.openSettings() : shell.setGlobal(id)),
          newSession: shell.newSessionHere, newProject: shell.newProject, notifications: () => setCentreOpen(true),
          shortcuts: () => shell.setShortcutsOpen(true), toggleRail: shell.toggleRail, searchHistory: (words) => (shell.setHistoryQuery(words), shell.setGlobal("history")), fleet: shell.pairedCount > 0,
          // AJ-E3824: found records open their pages, by id; Watch a session… opens Watches' form.
          openPool: (id) => shell.openPage({ kind: "pool", id }), openAccount: (id) => shell.openPage({ kind: "app", id: cliAppId(id) }), watchSession: () => openWatches({ kind: "new" }),
          // F19 (0.5.1): ⌘K's add is Find my apps, as Accounts' and Usage's.
          findApps: () => shell.setFirstRun(true),
          otherDisk,
        }}
        projects={projects} accounts={accounts}
        onChanged={() => void refresh()}
      />

      {/* AJ-E1545: a new install, and the Welcome's Get started, open the setup wizard. */}
      {shell.firstRun && (
        <SetupWizard
          resumeAtAccess={shell.firstRunAtAccess}
          openLoginTerminal={shell.openLoginTerminal}
          onClose={() => {
            localStorage.setItem("aij.onboarding.dismissed", "1");
            shell.setFirstRunAtAccess(false);
            shell.setFirstRun(false);
            void refresh();
          }}
          onAccountsChanged={shell.accountsChanged}
        />
      )}
      {/* AJ-E1546: the tour, and after an update the once-only "New in". */}
      <TourHost offerAllowed={accounts.length > 0 && !shell.firstRun} />

      {shell.chooseTool && (
        <AddProviderSheet
          onClose={() => shell.setChooseTool(false)}
          onChoose={(provider) => {
            shell.setChooseTool(false);
            shell.setAddAccounts(provider);
          }}
          onServiceAdded={() => (shell.setChooseTool(false), shell.setAccountsNonce((n) => n + 1), shell.accountsChanged())}
        />
      )}

      {shell.addAccounts !== null && (
        <FirstRun
          mode="add"
          provider={shell.addAccounts}
          startAt={shell.addFresh ? "fresh" : "found"}
          openLoginTerminal={shell.openLoginTerminal}
          // AJ-E3619: a fresh App's Change tool goes back to the chooser.
          onChangeTool={() => (shell.setAddAccounts(null), shell.setChooseTool(true))}
          onDone={() => {
            shell.setAddAccounts(null);
            shell.setAccountsNonce((n) => n + 1);
            shell.accountsChanged();
          }}
          onAccountsChanged={shell.accountsChanged}
        />
      )}

      {limitFor && sessions.some((s) => s.id === limitFor) && (
        <LimitDialog
          session={sessions.find((s) => s.id === limitFor)!}
          sessions={sessions}
          now={shell.now}
          onClose={() => shell.setLimitFor(null)}
          onParked={() => void refresh()}
          onChooseAnother={() => {
            shell.setLimitFor(null);
            selectSession(limitFor);
          }}
          onContinue={(target) => {
            shell.setLimitFor(null);
            shell.setSwitchFlow({ sessionId: limitFor, targetProfileId: target.recipe_id, targetLabel: target.account_label, targetPlaceId: target.place_id ?? null });
          }}
        />
      )}
      {switchFlow && (
        <SwitchFlow
          sessionId={switchFlow.sessionId}
          targetProfileId={switchFlow.targetProfileId}
          targetLabel={switchFlow.targetLabel}
          targetPlaceId={switchFlow.targetPlaceId ?? null}
          onClose={() => shell.setSwitchFlow(null)}
          onSwitched={(sessionId, undo) => {
            // 0.5.1 F74: its page says where it went until the list has it.
            const original = sessions.find((s) => s.id === switchFlow.sessionId);
            expectArrival(sessionId, switchFlow.targetLabel, original ? (original.label ?? original.title ?? null) : null);
            const done = () => {
              shell.setSwitchFlow(null);
              void refresh();
              selectSession(sessionId);
            };
            if (!undo) {
              done();
              return;
            }
            // AJ-E206: a completed 1-click switch leaves the 10s undo
            // window open (the graph keeps the edge as the handle). Its
            // toast shows before the dialog closes, so the close hands its
            // Undo the focus (lib/inert), never by which ran first.
            const targetLabel = switchFlow.targetLabel;
            void import("../components/SwitchFlow")
              .then((module) =>
                module.showSwitchUndoToast({
                  edgeId: undo.edgeId,
                  targetLabel,
                  onUndone: (undoneId) => {
                    void refresh();
                    selectSession(undoneId);
                  },
                }),
              )
              .finally(done);
          }}
        />
      )}
      {shell.switchBack && (
        <SwitchBackFlow
          sessionId={shell.switchBack}
          onClose={() => shell.setSwitchBack(null)}
          onSwitched={(sessionId) => {
            shell.setSwitchBack(null);
            void refresh();
            selectSession(sessionId);
          }}
        />
      )}
      {/* AJ-E1503: the one feedback system, and the quit warning. */}
      <ToastHost />
      <RestartAppHost />
      {shell.shortcutsOpen && <ShortcutSheet fleet={shell.pairedCount > 0} onClose={() => shell.setShortcutsOpen(false)} />}
      <QuitSheet />
      <PoolSheetHost sessions={shell.railSessions} projects={projects} />
      {/* AJ-E3405: the quick-reply sheet, by a session's id. */}
      <QuickReplyHost sessions={sessions} onOpenSession={selectSession} />
      <ReportBugHost />
      {newSheetShown && (
        <NewSessionModal
          // Start another opens it afresh on the next project (D-96 F);
          // another App's Start, on that App (AJ-E2314 L6).
          key={`${newSheet.dir ?? ""}|${newSheet.account ?? ""}|${newSheet.after?.roots.join("|") ?? ""}`}
          projects={shell.shownProjects}
          accounts={accounts}
          sessions={sessions}
          initialDirectory={newSheet.dir}
          initialAccount={newSheet.account} recipes={shell.profiles}
          after={newSheet.after}
          onStartAnother={(at) => newSheet.show(at)}
          openLoginTerminal={shell.openLoginTerminal}
          onProjectsChanged={() => void refresh()}
          // F68: New project's flow (b) ends on New session's start.
          onStarting={() => fromNewProject.current && funnelStep("b-new-project", "launch")}
          onClose={() => {
            fromNewProject.current = false;
            newSheet.close();
          }}
          onLaunched={(sessionId) => {
            // AJ-E309 Req.6: once per install (the backend dedupes and
            // computes seconds_since_install itself).
            funnelEvent("first_launch");
            fromNewProject.current = false;
            newSheet.close();
            void refresh();
            selectSession(sessionId);
          }}
          onManageLaunchSettings={() => {
            newSheet.close();
            shell.setGlobal("accounts");
          }}
        />
      )}

      {/* AJ-E305 flow (b): New project, ≤ 3 clicks, no typed paths; an
          empty preset means "no directory yet". F68: it chooses where,
          then New session opens on that folder and chooses the App. */}
      {shell.newProjectDir !== null && (
        <NewProjectSheet
          projects={shell.shownProjects}
          accounts={accounts}
          initialDirectory={shell.newProjectDir === "" ? null : shell.newProjectDir}
          onClose={() => shell.setNewProjectDir(null)}
          onFolder={openOnFolder}
          openLoginTerminal={shell.openLoginTerminal}
          onAccountsChanged={shell.accountsChanged}
        />
      )}
    </>
  );
}
