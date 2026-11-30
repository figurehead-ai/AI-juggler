/**
 * AJ-E1507: the sync sheet's MCP servers: each account's, and what one
 * could get from another, with the target tool's verdict. Secrets never
 * move.
 */
import { useCallback, useEffect, useState } from "react";
import { errorText } from "../lib/bridge";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import { projectSyncServers, projectSyncServersApply, type ServerCopyInfo, type ServersSyncInfo } from "../lib/ipc/projectSync";
import { DoneLine, type Done } from "./SyncDoneLine";
import { RowChip, RowList } from "./controls";
import { IconConnect } from "./icons-menu";
// AJ-E3619 rank 24 (D-126 batch 4): the servers on the kit.
import { Alert } from "./Alert";
import { Section } from "./Section";
import { ToolLogo } from "./ToolLogo";
import { Pill } from "./Pill";
import { Button } from "./primitives";
import { toolIdByName } from "../lib/tools";

export function ServersSection({ project }: { project: ProjectInfo }) {
  const [servers, setServers] = useState<ServersSyncInfo | null>(null);
  const [done, setDone] = useState<Done | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const load = useCallback(async () => setServers(await projectSyncServers(project.id)), [project.id]);
  useEffect(() => {
    void load().catch((cause) => setError(errorText(cause)));
  }, [load]);
  const copy = async (offer: ServerCopyInfo) => {
    setBusy(`${offer.offer}|${offer.to}`);
    setError(null);
    setDone(null);
    try {
      const applied = await projectSyncServersApply(project.id, offer);
      // Nothing set up (it's there now, or it went from the source): say
      // why, as a problem, not as a done line.
      if (applied.record === null) setError(applied.message);
      else setDone({ message: applied.message, record: applied.record });
      await load();
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(null);
    }
  };
  if (!servers) {
    return error ? (
      <p className="text-xs text-danger" role="alert">
        {error}
      </p>
    ) : null;
  }
  // AJ-E3619 rank 24 (D-126 batch 4): a Section; each App a row led by
  // its tool's logo (24) with its servers as tags; each offer a row with
  // its chip, what it is, its note, and a secondary Copy (the sheet's one
  // primary is Apply).
  return (
    <Section title="MCP servers" titleId="sync-servers-heading" help="Secrets never move: a key stays where it is" testId="project-sync-servers">
      {servers.accounts.length === 0 ? (
        <p className="text-meta text-ink-2">No app to compare yet.</p>
      ) : (
        <RowList label="Each app's servers">
          {servers.accounts.map((account) => (
            <div key={account.account} className="flex min-w-0 items-center gap-3 rounded-[10px] px-3 py-2">
              <ToolLogo tool={toolIdByName(account.tool)} kind="cli" size={24} />
              <span className="min-w-0 flex-1 text-body text-ink">
                {account.tool} <span className="text-ink-2">· {account.label}</span>
              </span>
              <span className="flex flex-wrap justify-end gap-1.5">
                {account.servers.length > 0 ? (
                  account.servers.map((server) => (
                    <Pill key={server} tone="neutral">
                      {server}
                    </Pill>
                  ))
                ) : (
                  <span className="text-meta text-muted">None</span>
                )}
              </span>
            </div>
          ))}
        </RowList>
      )}
      {servers.copies.length > 0 && (
        <div className="mt-2 flex flex-col gap-2">
          {servers.copies.map((offer) => (
            <div key={`${offer.offer}|${offer.to}`} className="flex min-w-0 items-start gap-3 rounded-card bg-surface-2 px-3.5 py-3">
              <RowChip icon={IconConnect} on />
              <span className="flex min-w-0 flex-1 flex-col gap-0.5">
                <span className="text-body text-ink">
                  <span className="font-medium">{offer.server}</span> for {offer.to_label}
                  <span className="text-ink-2"> · from {offer.from_label}</span>
                </span>
                {offer.note && <span className="text-meta text-ink-2">{offer.note}</span>}
              </span>
              {offer.verdict !== "impossible" && (
                <Button size="sm" variant="secondary" disabled={busy !== null} onClick={() => void copy(offer)} aria-label={`Copy ${offer.server} to ${offer.to_label}`}>
                  {busy === `${offer.offer}|${offer.to}` ? "Copying…" : "Copy"}
                </Button>
              )}
            </div>
          ))}
        </div>
      )}
      {servers.accounts.length > 1 && servers.copies.length === 0 && <p className="mt-2 text-meta text-ink-2">Every app has the same servers.</p>}
      {done && <DoneLine done={done} onUndone={() => void load()} />}
      {error && (
        <Alert level="broken" live="alert">
          {error}
        </Alert>
      )}
    </Section>
  );
}
