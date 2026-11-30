/**
 * The app's own update, as the rail footer's mark reads it (0.5.4, the
 * maintainer's ask: a small mark beside the version, not a banner across
 * the page). One read of `update_status`, kept current by its event.
 */
import { useEffect, useState } from "react";
import { onUpdateStatus, updateStatus } from "./ipc/updates";
import type { UpdateStatusInfo } from "../types/generated/UpdateStatusInfo";

export interface UpdateNow {
  /** The version on offer, while one is announced and not yet installed. */
  available: { version: string; channel: string; whatsNew: string | null; security: boolean } | null;
  /** Installed and waiting for a restart the user chooses. */
  ready: { version: string; channel: string } | null;
  /** Downloading now (0–100), while it runs. */
  progress: number | null;
}

/** The notes' first plain line, short: what's new, in one breath. */
function whatsNew(notes: string): string | null {
  // The notes open with one plain sentence (release_notes_check.sh); a
  // heading is never the line (a section's name says nothing new).
  const line = notes
    .split("\n")
    .filter((part) => !part.trimStart().startsWith("#"))
    .map((part) => part.replace(/^[#>*\-\s]+/u, "").replace(/[*_`]/gu, "").trim())
    .find((part) => part.length > 0);
  if (!line) return null;
  return line.length > 120 ? `${line.slice(0, 117).trimEnd()}…` : line;
}

function updateNow(status: UpdateStatusInfo | null): UpdateNow {
  const announced = status?.available ?? null;
  if (!status || !announced) return { available: null, ready: null, progress: null };
  if (status.state === "installed" && !status.restart_wait) return { available: null, ready: { version: announced.version, channel: status.channel }, progress: null };
  if (["available", "backing_up", "downloading", "failed"].includes(status.state)) {
    return {
      available: { version: announced.version, channel: status.channel, whatsNew: whatsNew(announced.notes), security: announced.severity === "security" },
      ready: null,
      progress: status.state === "downloading" ? status.progress : null,
    };
  }
  return { available: null, ready: null, progress: null };
}

export function useUpdate(): UpdateNow {
  const [status, setStatus] = useState<UpdateStatusInfo | null>(null);
  useEffect(() => {
    let alive = true;
    void updateStatus().then((next) => alive && setStatus(next), () => null);
    const stop = onUpdateStatus(setStatus);
    return () => {
      alive = false;
      stop();
    };
  }, []);
  return updateNow(status);
}
