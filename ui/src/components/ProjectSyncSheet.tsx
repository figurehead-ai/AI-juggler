/**
 * AJ-E1507: one sheet, diff first, to make a project's rules files and
 * MCP servers the same across tools and accounts.
 *
 * Rules: every rules file the project's tools read, with how it stands
 * beside the master; the user picks the master. The first file that
 * differs shows what applying the master would change, and Apply writes
 * that file only. A tool that can read another file (an import line) can
 * be pointed at the master instead of getting a copy.
 *
 * Servers: each account's MCP servers, and what one could get from
 * another, with the target tool's verdict. Secrets never move.
 *
 * Every change says what it did and can be undone here, or later from
 * Settings › Handovers and keys.
 *
 * AJ-E3619 rank 24 (D-126 batch 4): on the kit.
 * - The master is a choice: RadioCards, each file led by its tool's logo
 *   (32), the master with ring, fill and check; a file that can't be the
 *   master is faded with why (RC-6).
 * - "What changes" is its own Section: how to apply it as a Segmented
 *   (when the tool can read the master), the diff on the inset tone.
 *   Each segment leads with its icon (D-126 rich mode: a choice is never
 *   neutral tokens alone): a file its page, Copy its copy mark, Read the
 *   link the import line makes.
 * - The one primary, "Apply to <file>", is in the sheet's foot (BTN-1,
 *   DLG-1), where it floated inside the panel; with nothing to apply the
 *   foot is Close alone.
 * - Servers: a row per App (its logo at 24, its servers as tags) and a
 *   row per offer with its chip and a secondary Copy.
 */
import { useCallback, useEffect, useLayoutEffect, useRef, useState, type JSX } from "react";
import { createPortal } from "react-dom";
import { Modal } from "./form";
import { Button } from "./primitives";
import { errorText } from "../lib/bridge";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import { agoWords } from "../lib/time-words";
import { projectSyncApply, projectSyncDiff, projectSyncRules, type RulesDiffInfo, type RulesFileInfo, type RulesSyncInfo } from "../lib/ipc/projectSync";
import { ServersSection } from "./ProjectSyncServers";
import { DoneLine, type Done } from "./SyncDoneLine";
import { RadioCard, RadioCards, Segmented } from "./controls";
import { IconConnect } from "./icons-menu";
import { IconCopy, IconPage } from "./icons-actions";
import { Alert } from "./Alert";
import { Section } from "./Section";
import { ToolLogo } from "./ToolLogo";
import { toolIdByName } from "../lib/tools";
import { ListSkeleton } from "./ListSkeleton";

/** A file the master can be applied to that differs from it, or isn't
 * there. */
const canApply = (file: RulesFileInfo) => file.can_apply && (file.standing === "differs" || file.standing === "missing");

/** One the project's summary counts: the sheet opens on the first. A
 * missing file for a tool that hasn't worked here can be applied, but
 * isn't pushed. */
const needsApply = (file: RulesFileInfo) => canApply(file) && file.counts;

/** Sent when the sheet closes, with the project's id: whatever shows the
 * project's rules (its header line) reads them again. */
export const PROJECT_SYNC_EVENT = "aij:project-sync";


/** The foot's one action, set by the open diff. */
/** The sheet's foot holds the open panel's Apply: a slot element of its
 * own, filled through a portal, so the panel never re-renders the sheet. */
function useFootSlot(): HTMLElement {
  const [slot] = useState(() => {
    const el = document.createElement("span");
    el.className = "contents";
    return el;
  });
  return slot;
}

/** Where the foot slot sits in the footer. */
function SlotHost({ slot }: { slot: HTMLElement }): JSX.Element {
  const host = useRef<HTMLSpanElement | null>(null);
  useLayoutEffect(() => {
    host.current?.appendChild(slot);
    return () => slot.remove();
  }, [slot]);
  return <span ref={host} className="contents" />;
}

export function ProjectSyncSheet({ project, onClose }: { project: ProjectInfo; onClose: () => void }): JSX.Element {
  useEffect(() => () => void window.dispatchEvent(new CustomEvent(PROJECT_SYNC_EVENT, { detail: project.id })), [project.id]);
  const slot = useFootSlot();
  return (
    <Modal
      icon={IconConnect}
      title="Rules and MCP servers"
      subtitle={project.name}
      onClose={onClose}
      wide
      testId="project-sync"
      footer={
        <>
          <Button variant="ghost" onClick={onClose}>
            Close
          </Button>
          <SlotHost slot={slot} />
        </>
      }
    >
      <div className="flex flex-col gap-6">
        <RulesSection project={project} slot={slot} />
        <ServersSection project={project} />
      </div>
    </Modal>
  );
}

function RulesSection({ project, slot }: { project: ProjectInfo; slot: HTMLElement }) {
  const [rules, setRules] = useState<RulesSyncInfo | null>(null);
  const [picked, setPicked] = useState<string | null>(null);
  const [open, setOpen] = useState<string | null>(null);
  const [done, setDone] = useState<Done | null>(null);
  const [error, setError] = useState<string | null>(null);
  const load = useCallback(
    async (master: string | null) => {
      const next = await projectSyncRules(project.id, master);
      setRules(next);
      setOpen((current) =>
        current && next.files.some((file) => file.name === current && canApply(file))
          ? current
          : (next.files.find(needsApply)?.name ?? null),
      );
    },
    [project.id],
  );
  useEffect(() => {
    void load(picked).catch((cause) => setError(errorText(cause)));
  }, [load, picked]);
  const master = rules?.files.find((file) => file.name === rules.master) ?? null;
  const target = rules?.files.find((file) => file.name === open && canApply(file)) ?? null;

  if (!rules) {
    return error ? <Alert level="broken" live="alert">{error}</Alert> : (
      // The rules files as they land: one row each (name, line, action).
      <ListSkeleton label="Reading the rules files" rows={3} height="h-12" flat testId="project-sync-rules-loading" />
    );
  }
  const applicable = rules.files.filter(canApply);
  return (
    <div className="flex flex-col gap-5" data-testid="project-sync-rules">
      <Section
        title="Rules"
        titleId="sync-rules-heading"
        help={
          rules.summary ? (
            <>
              <span data-testid="project-sync-summary">{rules.summary}</span>
              {rules.files.length > 0 && ". The master is the copy the others get"}
            </>
          ) : undefined
        }
      >
        {rules.files.length === 0 ? (
          <p className="text-meta text-ink-2">None of your tools reads a rules file in a project.</p>
        ) : (
          <RadioCards label="The master copy" value={rules.master ?? null} onChange={(name) => setPicked(name)} columns={2}>
            {rules.files.map((file) => (
              <RadioCard
                key={file.name}
                value={file.name}
                logo={<ToolLogo tool={toolIdByName(file.tools[0] ?? "")} kind="cli" size={32} />}
                title={<span className="font-mono text-meta">{file.name}</span>}
                sub={[file.tools.join(", "), file.words, file.modified_ms !== null ? `changed ${agoWords(file.modified_ms, Date.now())}` : null].filter(Boolean).join(" · ")}
                disabled={!file.can_be_master}
                reason="It has no rules of its own yet"
                testId={`sync-file-${file.name}`}
              />
            ))}
          </RadioCards>
        )}
        {rules.files.length > 0 && !master && (
          <p className="text-meta text-ink-2">None of these files is here with rules of its own yet, so there's nothing to compare.</p>
        )}
      </Section>
      {/* A file the summary doesn't count (not there yet) can still be
          applied, on request. */}
      {master && !target && applicable.some((file) => file.name !== master.name) && (
        <div className="flex flex-wrap gap-2">
          {applicable
            .filter((file) => file.name !== master.name)
            .map((file) => (
              <Button key={file.name} size="sm" variant="ghost" onClick={() => setOpen(file.name)}>
                Show changes for {file.name}
              </Button>
            ))}
        </div>
      )}
      {master && target && (
        <ApplyPanel
          key={`${target.name}|${master.name}`}
          project={project}
          master={master}
          file={target}
          others={applicable.length > 1 ? applicable.map((file) => file.name) : []}
          onPick={setOpen}
          slot={slot}
          onApplied={(applied) => {
            setDone(applied);
            void load(picked).catch((cause) => setError(errorText(cause)));
          }}
        />
      )}
      {done && (
        <DoneLine
          key={done.record ?? done.message}
          done={done}
          onUndone={() => void load(picked).catch((cause) => setError(errorText(cause)))}
        />
      )}
      {error && (
        <Alert level="broken" live="alert">
          {error}
        </Alert>
      )}
    </div>
  );
}

/** The diff applying the master to one file would make; its Apply is the
 * sheet's primary. */
function ApplyPanel({
  project,
  master,
  file,
  others,
  onPick,
  slot,
  onApplied,
}: {
  project: ProjectInfo;
  master: RulesFileInfo;
  file: RulesFileInfo;
  /** Every file it could be applied to, when more than one. */
  others: string[];
  onPick: (name: string) => void;
  /** The sheet's foot, where its Apply goes (the sheet's one primary). */
  slot: HTMLElement;
  onApplied: (done: Done) => void;
}) {
  const [how, setHow] = useState<"copy" | "read">("copy");
  const [diff, setDiff] = useState<RulesDiffInfo | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let alive = true;
    setDiff(null);
    setError(null);
    projectSyncDiff(project.id, master.name, file.name, how).then(
      (next) => alive && setDiff(next),
      (cause) => alive && setError(errorText(cause)),
    );
    return () => {
      alive = false;
    };
  }, [project.id, master.name, file.name, how]);
  // The latest onApplied (the parent passes a new one each render), so
  // apply keeps one identity.
  const appliedRef = useRef(onApplied);
  useLayoutEffect(() => {
    appliedRef.current = onApplied;
  });
  const apply = useCallback(async () => {
    setBusy(true);
    setError(null);
    try {
      const applied = await projectSyncApply(project.id, master.name, file.name, how, file.sha256, master.sha256 ?? "");
      appliedRef.current({ message: applied.message, record: applied.record });
    } catch (cause) {
      setError(errorText(cause));
      setBusy(false);
    }
  }, [project.id, master.name, master.sha256, file.name, file.sha256, how]);
  const counts = diff && diff.added + diff.removed > 0 ? `${diff.added} ${diff.added === 1 ? "line" : "lines"} added, ${diff.removed} removed` : undefined;
  const primary = createPortal(
    <Button variant="primary" disabled={busy || !diff} onClick={() => void apply()} data-testid="sync-apply-button">
      {busy ? "Applying…" : `Apply to ${file.name}`}
    </Button>,
    slot,
  );
  return (
    <Section title={`What changes in ${file.name}`} help={counts ? `From ${master.name}: ${counts}` : `From ${master.name}`} testId="sync-apply">
      <div className="flex flex-col gap-3">
        {(others.length > 0 || file.import_line) && (
          <div className="flex flex-wrap items-center gap-3">
            {others.length > 0 && <Segmented label="Which file" value={file.name} onChange={onPick} segments={others.map((name) => ({ value: name, label: name, icon: IconPage }))} />}
            {file.import_line && (
              <Segmented
                label="How to apply it"
                value={how}
                onChange={setHow}
                segments={[
                  { value: "copy", label: "Copy the rules", icon: IconCopy },
                  { value: "read", label: `Read ${master.name} instead`, icon: IconConnect },
                ]}
              />
            )}
          </div>
        )}
        {diff ? <DiffView diff={diff} /> : <p className="text-meta text-ink-2">Comparing…</p>}
        {primary}
        {error && (
          <Alert level="broken" live="alert">
            {error}
          </Alert>
        )}
      </div>
    </Section>
  );
}
/** Each change with the lines around it, numbered as the file is now. */
export function DiffView({ diff }: { diff: RulesDiffInfo }) {
  if (diff.groups.length === 0) return <p className="text-meta text-ink-2">Nothing changes.</p>;
  return (
    <div className="overflow-x-auto rounded border border-hairline bg-canvas font-mono text-label leading-relaxed" data-testid="sync-diff">
      {diff.groups.map((group, index) => (
        <div key={index} className={index > 0 ? "border-t border-dashed border-hairline" : ""}>
          {group.map((line, at) => (
            <div
              key={at}
              className={`flex gap-2 px-2 ${line.change === "added" ? "bg-success-soft" : line.change === "removed" ? "bg-danger-soft" : ""}`}
            >
              <span className="w-8 shrink-0 select-none text-right text-muted">{line.old_number ?? ""}</span>
              <span className="w-3 shrink-0 select-none text-muted" aria-hidden="true">
                {line.change === "added" ? "+" : line.change === "removed" ? "−" : ""}
              </span>
              <span className="sr-only">{line.change === "added" ? "Added: " : line.change === "removed" ? "Removed: " : ""}</span>
              <span className="whitespace-pre text-ink">{line.text || " "}</span>
            </div>
          ))}
        </div>
      ))}
    </div>
  );
}
