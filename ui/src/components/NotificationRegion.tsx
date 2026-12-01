/**
 * AJ-E611, AJ-E2504 — the band of banners above a screen, one polite live
 * region, every banner the shared §2 Banner: only what concerns the whole
 * app — this computer's alerts, another computer's, and the notices of the
 * signed remote configuration (AJ-E2023: a known problem with a tool
 * update, say). Plain words, real actions; nothing here launches by itself. (0.5.4: the app's own update
 * is the mark beside the version at the foot of the rail, `UpdateMark`,
 * not a banner across the page.)
 *
 * D-87 (2026-11-06; the maintainer's finding from 0.3, again in 0.4): no
 * account's or session's notice is ever here. A band over one session's
 * page about another session's account was nearly clicked for the page's
 * own session. Those are in the bell and the notification centre; on a
 * session's page its own account's notice, its due reminder and its
 * parked offer show inline under its header (`SessionNotices`).
 *
 * 0.3.2 (the maintainer's 0.3.0 walk: stacked banners pushed the page
 * down and cut it off): one banner shows, the most pressing, with "N
 * more" opening the rest in place.
 *
 * The alert pass still runs here on its 30 s poll: it feeds the
 * notification model (and the paired consoles).
 */
import { keepIfSame } from "../lib/same";
import { everyWhileShown } from "../lib/shown-window";
import { useEffect, useState, type JSX } from "react";
import { alertsTick } from "../lib/ipc/alerts";
import { fleetRemote } from "../lib/ipc/fleet-remote";
import { usePairedMacs } from "../lib/paired-macs";
import { statsEvent } from "../lib/ipc/usage-stats";
import { trustOpen } from "../lib/ipc/trust";
import type { RemoteNoticeInfo } from "../lib/ipc/remote";
import { useNotices } from "../lib/remote-notices";
import { NOTICE_TONE, noticeCloseLabel, noticeLinkLabel } from "../lib/remote-notice-words";
import type { RemoteMachineInfo } from "../types/generated/RemoteMachineInfo";
import { Banner } from "./Banner";

/** AJ-E1103: an alert kind as the schema names it. */
function alertKind(kind: string): string {
  if (kind === "tray-amber" || kind === "actionable") return "quota_warning";
  if (kind === "exhausted") return "quota_wall";
  return "other";
}

function notification(kind: string, action: "shown" | "clicked" | "dismissed"): void {
  statsEvent("ui.notification", { kind, action });
}

/** The 30 s pass: the alert pass (into the model). (D-87: no banner
 * across the page for an account, a session or this computer: a
 * reminder that's due and a parked session's offer are on that
 * session's own page, `SessionNotices`; what This Mac told is in the
 * notification centre, and what's on now in Needs you.) */
function usePoll(): void {
  useEffect(() => {
    const poll = () => {
      alertsTick().then((emitted) => emitted.forEach((event) => notification(alertKind(event.kind), "shown")), () => null);
    };
    poll();
    const timer = window.setInterval(poll, 30_000); // ≥30 s — never a busy loop
    return () => window.clearInterval(timer);
  }, []);
}

/** No other Mac reports anything (none is paired). */
const NO_MACHINES: RemoteMachineInfo[] = [];

export function NotificationRegion({
  onOpenRemote,
}: {
  /** AJ-E709: open the machine a Fleet alert came from. */
  onOpenRemote?: (machineId: string) => void;
}): JSX.Element {
  const [remote, setRemote] = useState<RemoteMachineInfo[]>([]);
  const [dismissed, setDismissed] = useState<Set<string>>(() => new Set());
  const [more, setMore] = useState(false);
  // AJ-E709 Req.3: Fleet alerts — a local read of what peers reported.
  // AJ-E805 R3: only while another Mac is paired (none reports anything
  // else).
  const paired = usePairedMacs() > 0;
  useEffect(() => {
    if (!paired) return undefined;
    let alive = true;
    const poll = () => void fleetRemote().then((machines) => alive && setRemote((was) => keepIfSame(was, machines)), () => null);
    // while the window is shown (0.4.1, idle CPU)
    const stop = everyWhileShown(poll, 2_000, { now: true });
    return () => {
      alive = false;
      stop();
    };
  }, [paired]);
  usePoll();
  const remoteAlerts = (paired ? remote : NO_MACHINES).flatMap((machine) =>
    (machine.alerts ?? [])
      .map((alert) => ({ machine, alert, key: `${machine.machine_id}-${alert.kind}-${alert.at_ms}-${alert.account}` }))
      .filter((entry) => !dismissed.has(entry.key))
      .slice(0, 3),
  );
  // AJ-E2023 R2: the signed file's notices (D-117: calm, one line and
  // its body quieter, dismissible unless the app says it must stay; the
  // link opened by the app from the notice's id, never from the page).
  const { notices, dismiss } = useNotices();
  const [noticeError, setNoticeError] = useState<{ id: string; words: string } | null>(null);
  const noticeItem = (notice: RemoteNoticeInfo) => ({
    key: `remote-notice-${notice.id}`,
    node: (
      <Banner
        key={`remote-notice-${notice.id}`}
        tone={NOTICE_TONE[notice.level]}
        title={notice.title}
        detail={notice.body ?? undefined}
        actions={notice.link ? [{ label: noticeLinkLabel(notice), onClick: () => void trustOpen({ kind: "notice", id: notice.id }).catch(() => setNoticeError({ id: notice.id, words: "That page couldn't be opened." })), testId: "remote-notice-link" }] : []}
        onDismiss={notice.dismissable ? () => void dismiss(notice.id).catch(() => setNoticeError({ id: notice.id, words: "That notice couldn't be hidden." })) : undefined}
        dismissLabel={noticeCloseLabel(notice)}
        testId={`remote-notice-${notice.level}`}
      >
        {noticeError?.id === notice.id && <span className="mt-1 block text-meta text-muted">{noticeError.words}</span>}
      </Banner>
    ),
  });
  // The band's banners, the most pressing first: what stops work, then
  // what's due, then news.
  const items: Array<{ key: string; node: JSX.Element }> = [];
  for (const notice of notices ?? []) if (notice.level !== "info") items.push(noticeItem(notice));
  for (const { machine, alert, key } of remoteAlerts)
    items.push({
      key,
      node: (
        <Banner
          key={key}
          tone={alert.kind === "exhausted" || alert.kind === "actionable" || alert.kind === "peer-offline" ? "warning" : "neutral"}
          title={`${machine.label} · ${alert.text}`}
          actions={onOpenRemote ? [{ label: "Open", onClick: () => (notification("fleet", "clicked"), onOpenRemote(machine.machine_id)) }] : []}
          onDismiss={() => (notification("fleet", "dismissed"), setDismissed((prior) => new Set(prior).add(key)))}
          testId={`remote-alert-${alert.kind}`}
        />
      ),
    });
  for (const notice of notices ?? []) if (notice.level === "info") items.push(noticeItem(notice));
  const rest = items.length - 1;
  return (
    <div aria-live="polite" role="status" data-testid="notification-region" className="flex shrink-0 flex-col gap-2 [&:not(:empty)]:mb-3">
      {(more ? items : items.slice(0, 1)).map((item) => item.node)}
      {rest > 0 && (
        <button type="button" onClick={() => setMore((open) => !open)} aria-expanded={more} data-testid="banners-more" className="-mt-1 self-end rounded-md px-2 py-0.5 text-meta text-muted hover:bg-surface-2 hover:text-ink">
          {more ? "Show fewer" : rest === 1 ? "1 more notice" : `${rest} more notices`}
        </button>
      )}
    </div>
  );
}
