/**
 * AJ-E2328: Settings › Desktop apps › Moving conversations. Each app
 * whose conversations move says its version and whether moves were
 * checked on it (req 9 c); a conversation an older move left split (its
 * worktree still belonging to the App it left) is a row with Repair…,
 * whose sheet names the Apps it quits and says the worktree's files are
 * never touched (req 7); a worktree another App's cleanup may remove is
 * an info line. AJ-E2329 R9/R10: a conversation an older move took to
 * another account that still watches that account's Artifacts is a row
 * that says what Repair… stops, with the move screen's "Stays" sentence
 * and the guide link; its sheet names the App it quits and that one line
 * is added at the end of the history (Undo puts it back). Nothing found:
 * only the version rows.
 */
import { useCallback, useEffect, useState, type JSX, type ReactNode } from "react";
import { Modal } from "../../components/form";
import { Button, Chip } from "../../components/primitives";
import { AppIcon } from "../../components/AppIcon";
import { errorText } from "../../lib/bridge";
import { ownershipCheck, ownershipRepair, type OwnershipInfo } from "../../lib/ipc/ownership";
import { refreshKnownPlaces, useKnownPlaces } from "../../lib/places";
import type { OwnershipFindingInfo } from "../../types/generated/OwnershipFindingInfo";
import type { RepairAppInfo } from "../../types/generated/RepairAppInfo";
import type { WatchFindingInfo } from "../../types/generated/WatchFindingInfo";
import { trustOpen } from "../../lib/ipc/trust";
import { knownMs, minutes } from "../../lib/time-words";
import { GUIDE } from "../../lib/switch-words";
import { IconPage } from "../../components/icons-actions";
import { PaneSection, RowNote, SettingRow } from "./parts";
import { IconDone } from "../../components/icons-menu";
import { IconGitBranch } from "../../components/icons";
import { TextLines } from "../../components/skeleton";

/** "Claude app 18.35363.2 · moves ready" (D-179: what a move relies on,
 * checked on disk now, on whatever version runs). */
export function checkedWords(app: string, version: string | null, checked: boolean): string {
  return `${app}${version ? ` ${version}` : ""} · ${checked ? "moves ready" : "moves paused"}`;
}

/** When the app's formats were last checked, as a sentence ("Formats
 * checked just now."); nothing before the first check. */
export function checkedWhen(atMs: number | null, now: number = Date.now()): string {
  if (!knownMs(atMs)) return "";
  const when = minutes(atMs, now);
  return when === "just now" ? " Checked just now." : ` Checked ${when} ago.`;
}

/** Names in words: "a", "a and b", "a, b and c". */
function andList(names: string[]): string {
  if (names.length < 2) return names[0] ?? "";
  return `${names.slice(0, -1).join(", ")} and ${names[names.length - 1]}`;
}

/** What Repair quits and starts again, in words: the running Apps of
 * `names`; none: nothing. */
export function quitsWords(names: string[]): string {
  if (names.length === 0) return "Nothing: neither App is open now.";
  const one = names.length === 1;
  return `${andList(names)}: AI Juggler quits ${one ? "it" : "them"} first and starts ${one ? "it" : "them"} again after.`;
}

/** 0.5.1 F90: which of the repair's Apps run, read when the sheet opens
 * and kept current while it is open: the remembered places, the live
 * source the rail shows (an App started or quit is heard at once). Before,
 * the sheet said the check's snapshot from when Settings opened ("neither
 * App is open" while both ran). `null` until the first read since it
 * opened. */
function useRunningNow(finding: { apps: RepairAppInfo[] }): string[] | null {
  const known = useKnownPlaces();
  const [read, setRead] = useState(false);
  useEffect(() => {
    let live = true;
    void refreshKnownPlaces().finally(() => live && setRead(true));
    return () => {
      live = false;
    };
  }, []);
  if (!read || !known) return null;
  return finding.apps.filter((app) => known.some((place) => place.id === app.place_id && place.app_pid !== null)).map((app) => app.name);
}

type SheetIcon = typeof IconPage;

/** A repair's sheet: what it does, the Apps it quits and starts again
 * (read live, F90), what else to know (`children`), and the confirm. */
function Sheet({ icon, title, subtitle, apps, ids, busy, onCancel, onConfirm, children }: { icon: SheetIcon; title: string; subtitle: string; apps: RepairAppInfo[]; ids: string; busy: boolean; onCancel: () => void; onConfirm: () => void; children: ReactNode }): JSX.Element {
  const running = useRunningNow({ apps });
  // While the open Apps are read, the line as it lands (the standing
  // loading rule): two lines of a sentence as bones.
  const quits =
    running === null ? (
      <span className="flex flex-col" aria-busy="true">
        <span className="sr-only">Looking at which Apps are open</span>
        <TextLines lines={2} size="body" last="w-2/5" />
      </span>
    ) : (
      quitsWords(running)
    );
  return (
    <Modal icon={icon}
      title={title}
      subtitle={subtitle}
      onClose={onCancel}
      testId={`${ids}-sheet`}
      footer={
        <>
          <Button size="sm" variant="secondary" onClick={onCancel} data-autofocus>
            Cancel
          </Button>
          <Button size="sm" variant="primary" disabled={busy || running === null} onClick={onConfirm} data-testid={`${ids}-confirm`}>
            {busy ? "Repairing…" : "Repair"}
          </Button>
        </>
      }
    >
      <dl className="flex flex-col gap-3 text-body" data-modal-body>
        <div className="flex flex-col gap-0.5">
          <dt className="text-meta font-semibold text-ink">Quits and starts again</dt>
          <dd className="text-ink-2" data-testid={`${ids}-quits`}>
            {quits}
          </dd>
        </div>
        {children}
      </dl>
    </Modal>
  );
}

function RepairSheet({ finding, busy, onCancel, onConfirm }: { finding: OwnershipFindingInfo; busy: boolean; onCancel: () => void; onConfirm: () => void }): JSX.Element {
  return (
    <Sheet icon={IconGitBranch} title={`Repair “${finding.title}”?`} subtitle={`Hands the worktree ${finding.worktree} over to ${finding.holder}, which now has the conversation.`} apps={finding.apps} ids="ownership-repair" busy={busy} onCancel={onCancel} onConfirm={onConfirm}>
      <div className="flex flex-col gap-0.5">
        <dt className="text-meta font-semibold text-ink">Never touched</dt>
        <dd className="text-ink-2" data-testid="ownership-repair-files">
          The worktree's files: AI Juggler changes only which App it belongs to, and can undo that.
        </dd>
      </div>
      {finding.notes.length > 0 && (
        <div className="flex flex-col gap-0.5">
          <dt className="text-meta font-semibold text-ink">Also</dt>
          {finding.notes.map((note) => (
            <dd key={note} className="text-ink-2">
              {note}.
            </dd>
          ))}
        </div>
      )}
    </Sheet>
  );
}

/** AJ-E2329 R10: the sheet before an older move's watched Artifacts are
 * stopped: the App it quits, what it changes, and Undo. */
function WatchSheet({ finding, busy, onCancel, onConfirm }: { finding: WatchFindingInfo; busy: boolean; onCancel: () => void; onConfirm: () => void }): JSX.Element {
  return (
    <Sheet icon={IconPage} title={`Repair “${finding.title}”?`} subtitle={`${finding.words}.`} apps={finding.apps} ids="watch-repair" busy={busy} onCancel={onCancel} onConfirm={onConfirm}>
      <div className="flex flex-col gap-0.5">
        <dt className="text-meta font-semibold text-ink">Changes</dt>
        <dd className="text-ink-2" data-testid="watch-repair-changes">
          One line at the end of the conversation's history, so {finding.holder} stops trying to answer those Artifacts' comments. Nothing else, and Undo puts it back exactly.
        </dd>
      </div>
    </Sheet>
  );
}

export function MovingSection(): JSX.Element | null {
  const [info, setInfo] = useState<OwnershipInfo | null>(null);
  const [asking, setAsking] = useState<OwnershipFindingInfo | null>(null);
  const [stopping, setStopping] = useState<WatchFindingInfo | null>(null);
  const [busy, setBusy] = useState(false);
  const [said, setSaid] = useState<{ key: string; words: string; failed: boolean } | null>(null);
  const load = useCallback(() => {
    void ownershipCheck().then(setInfo, () => setInfo(null));
  }, []);
  useEffect(load, [load]);
  if (!info || (info.apps.length === 0 && info.findings.length === 0 && info.tidied.length === 0 && info.watches.length === 0 && !info.unreadable)) return null;
  const repair = (key: string) => {
    setBusy(true);
    ownershipRepair(key).then(
      (done) => setSaid({ key, words: [done.words, ...done.notes.map((n) => `${n}.`)].join(" "), failed: false }),
      (cause) => setSaid({ key, words: errorText(cause), failed: true }),
    ).finally(() => {
      setBusy(false);
      setAsking(null);
      setStopping(null);
      load();
    });
  };
  const done = said && !said.failed && !info.findings.some((f) => f.key === said.key) && !info.watches.some((w) => w.key === said.key) ? said : null;
  return (
    <PaneSection
      id="moving"
      title="Moving conversations"
      footer="Move takes a conversation to another App with its history and worktree. AI Juggler checks each app's conversation format at start, after app updates and before each move, and flags worktrees still tied to the App a conversation left."
    >
      {info.apps.map((app) => (
        <SettingRow
          key={app.app_id}
          title={checkedWords(app.app, app.version, app.checked)}
          description={`${app.checked ? "Move and Repair are available." : "This app now keeps its conversations in a way AI Juggler doesn't know yet, so Move and Repair wait for an AI Juggler update. Copy still works, and Move anyway… on the switch screen takes a backup first."}${checkedWhen(app.checked_at_ms)}`}
          icon={<AppIcon appId={app.app_id} name={app.app} size={24} />}
          testId={`moving-app-${app.app_id}`}
          // AJ-E3612 (D-117 L1): checked is a fact, its ✓ quiet in the
          // success hue beside neutral words.
          control={
            <Chip tone="neutral">
              {app.checked && <span aria-hidden="true" className="text-success">✓</span>}
              {app.checked ? "Ready" : "Not yet"}
            </Chip>
          }
        />
      ))}
      {info.unreadable && (
        <SettingRow icon={IconGitBranch} title="Worktrees couldn't be checked" testId="moving-unreadable">
          <RowNote tone="warning">{info.unreadable}</RowNote>
        </SettingRow>
      )}
      {info.findings.map((finding) => (
        <SettingRow icon={IconGitBranch}
          key={finding.key}
          title={finding.title}
          description={finding.words}
          testId="moving-finding"
          control={
            <Button size="sm" variant="secondary" onClick={() => (setSaid(null), setAsking(finding))} data-testid="moving-finding-repair">
              Repair…
            </Button>
          }
        >
          {finding.notes.map((note) => (
            <RowNote key={note}>{`${note}.`}</RowNote>
          ))}
          {said?.key === finding.key && <RowNote tone={said.failed ? "warning" : "info"}>{said.words}</RowNote>}
        </SettingRow>
      ))}
      {info.watches.map((finding) => (
        <SettingRow icon={IconPage}
          key={finding.key}
          title={finding.title}
          description={`${finding.words}.`}
          testId="moving-watches"
          control={
            finding.unknown ? undefined : (
              <Button size="sm" variant="secondary" onClick={() => (setSaid(null), setStopping(finding))} data-testid="moving-watches-repair">
                Repair…
              </Button>
            )
          }
        >
          <RowNote>{`${finding.stays}.`}</RowNote>
          <button
            type="button"
            onClick={() => void trustOpen({ kind: "guide", id: GUIDE.stays })}
            className="inline-flex min-h-6 w-fit items-center rounded text-meta text-accent-hi outline-none hover:underline focus-visible:ring-1 focus-visible:ring-accent/60"
            data-testid="moving-watches-more"
          >
            What this means for its comments ↗
          </button>
          {said?.key === finding.key && <RowNote tone={said.failed ? "warning" : "info"}>{said.words}</RowNote>}
        </SettingRow>
      ))}
      {done && (
        <SettingRow icon={IconDone} title="Repaired" testId="moving-repaired">
          <RowNote>{done.words}</RowNote>
        </SettingRow>
      )}
      {info.tidied.map((one) => (
        <SettingRow icon={IconGitBranch} key={`${one.worktree}-${one.words}`} title={`Worktree ${one.worktree}`} testId="moving-tidied">
          <RowNote>{`${one.words}.`}</RowNote>
        </SettingRow>
      ))}
      {asking && <RepairSheet finding={asking} busy={busy} onCancel={() => setAsking(null)} onConfirm={() => repair(asking.key)} />}
      {stopping && <WatchSheet finding={stopping} busy={busy} onCancel={() => setStopping(null)} onConfirm={() => repair(stopping.key)} />}
    </PaneSection>
  );
}
