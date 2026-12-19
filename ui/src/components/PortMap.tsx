import { toolSpec } from "../lib/tools";
import { useCallback, useMemo, useState } from "react";
import type { PortInventoryInfo, PortRowInfo } from "../lib/ipc/kill";
import { useWindowedPages, type PageRequest } from "../lib/paged";
import { WindowedRows } from "./WindowedRows";
import { Button } from "./primitives";
import { errorText } from "../lib/bridge";
import { TableSkeleton } from "./skeleton";

/**
 * AJ-E505: the port occupancy map — "users think in ports, so the
 * port is the headline and the PID is evidence" (Nielsen H2). Rows
 * read `port → PID → Instance → Provider · Account · Project ·
 * listener age`; `Not managed by Juggler` rows are visually muted
 * with icon+text (WCAG 1.4.1 — never colour alone) and carry no
 * actions (Apple HIG: don't offer actions that cannot be taken
 * safely).
 */

const CLASS_LABELS: Record<string, string> = {
  "managed-orphan": "Left running",
  "managed-running": "Running in a session",
  "re-adopted": "Picked up after restart",
  "not-managed": "Not in a session",
};

function ageText(ms: number | null): string {
  if (ms === null) return "age unknown";
  const secs = Math.max(0, Math.floor(ms / 1000));
  if (secs < 60) return `${secs}s`;
  if (secs < 3_600) return `${Math.floor(secs / 60)}m`;
  if (secs < 86_400) return `${Math.floor(secs / 3_600)}h`;
  return `${Math.floor(secs / 86_400)}d`;
}

function PortRow({ row, rowKey }: { row: PortRowInfo; rowKey: string }) {
  const notManaged = row.class === "not-managed";
  return (
    <li
      data-row-key={rowKey}
      className={`flex flex-col gap-[3px] border-t border-hairline py-2 first:border-t-0 ${
        notManaged ? "text-muted" : ""
      }`}
      data-testid={`port-row-${row.port}`}
    >
      <div className="flex items-center gap-2">
        <span className="font-mono text-meta font-medium text-ink">:{row.port}</span>
        <span className="text-label tabular-nums text-muted">PID {row.pid}</span>
        <span
          className={`ml-auto inline-flex items-center gap-1 rounded-full border px-1.5 py-[1px] text-label ${
            notManaged
              ? "border-hairline text-muted"
              : row.class === "managed-orphan"
                ? "border-transparent bg-accent-soft text-accent-hi"
                : "border-hairline text-ink"
          }`}
          data-testid={`port-class-${row.port}`}
        >
          {/* Icon+text, never colour alone (WCAG 1.4.1). */}
          <span aria-hidden="true">{notManaged ? "○" : row.class === "managed-orphan" ? "⚑" : "●"}</span>
          {CLASS_LABELS[row.class] ?? row.class}
        </span>
      </div>
      <div className="flex items-center gap-2 text-label text-muted">
        {row.provider !== null ? (
          <span className="truncate">
            {toolSpec(row.provider).display_name}
            {row.account !== null ? ` · ${row.account}` : ""}
            {row.project !== null ? ` · ${row.project}` : ""}
          </span>
        ) : (
          <span>Shown only: not verified safe to stop</span>
        )}
        <span className="ml-auto whitespace-nowrap">
          {ageText(row.listener_age_ms)}
          {row.hint !== null ? ` · ${row.hint}` : ""}
        </span>
      </div>
    </li>
  );
}

export type PortsBridge = {
  /** A page of the inventory (`page` none: the first). */
  load: (page: PageRequest | null) => Promise<PortInventoryInfo>;
};

// Dynamic import (the vi.mock TDZ rule): components statically
// value-importing the bridge break test-module hoisting.
export const defaultPortsBridge: PortsBridge = {
  load: (page) => import("../lib/ipc/kill").then((bridge) => bridge.portInventory(page)),
};

/**
 * The port inventory list (read-only in this task — kill affordances
 * arrive with the AJ-E507 verified sheet).
 */
export function PortInventoryList(props: { bridge?: PortsBridge }) {
  const bridge = props.bridge ?? defaultPortsBridge;
  // The probe's honest note rides on the first page.
  const [note, setNote] = useState<string | null>(null);
  const fetchPage = useCallback(
    (request: PageRequest) =>
      bridge.load(request).then((info) => {
        if (request.cursor === null) setNote(info.note);
        return info.rows;
      }),
    [bridge],
  );
  // 0.5.5 J20 (W16): a page at a time, the rows around the view drawn.
  const key = useMemo(() => `ports:${bridgeId(bridge)}`, [bridge]);
  const list = useWindowedPages<PortRowInfo>(key, fetchPage, { pageSize: PORTS_PAGE, keyOf: portKey });

  if (list.error !== null && list.items.length === 0) {
    return (
      <p className="text-label text-muted" role="alert" data-testid="port-inventory-error">
        Port inventory unavailable: {errorText(list.error)}
      </p>
    );
  }
  if (list.loading && list.items.length === 0) {
    return (
      // The listener table as it lands: port, process, address, how long.
      <div aria-busy="true" data-testid="port-inventory-loading">
        <span className="sr-only">Reading the listener table</span>
        <TableSkeleton columns={[{ width: "w-20", numeric: true }, {}, { width: "w-32" }, { width: "w-20", numeric: true }]} rows={4} py="py-1.5" />
      </div>
    );
  }
  if (note !== null) {
    return (
      <p className="text-label text-muted" data-testid="port-inventory-note">
        {note}
      </p>
    );
  }
  if (list.items.length === 0) {
    return (
      <p className="text-label text-muted" data-testid="port-inventory-empty">
        Nothing is listening on a port.
      </p>
    );
  }
  return (
    <section className="flex flex-col" data-testid="port-inventory">
      <h4 className="text-label font-medium text-ink">Port inventory</h4>
      <WindowedRows list={list} keyOf={portKey} rowHeight={PORT_ROW_HEIGHT} className="mt-1" label="Port inventory" testId="port-inventory-rows" render={(row, rowKey) => <PortRow key={rowKey} row={row} rowKey={rowKey} />} />
    </section>
  );
}

/** Rows a page holds. */
const PORTS_PAGE = 50;
/** A row's height before it's drawn (two lines, px). */
const PORT_ROW_HEIGHT = 56;
const portKey = (row: PortRowInfo) => `${row.port}-${row.pid}`;

/** Each bridge its own list (a test's, the Processes page's). */
const bridgeIds = new WeakMap<PortsBridge, number>();
let bridgesSeen = 0;
function bridgeId(bridge: PortsBridge): number {
  let id = bridgeIds.get(bridge);
  if (id === undefined) {
    bridgesSeen += 1;
    id = bridgesSeen;
    bridgeIds.set(bridge, id);
  }
  return id;
}

/**
 * The pre-launch collision sheet (Req.4): advisor informs, never
 * blocks — `Launch anyway` always proceeds; `Free this port` routes
 * to the AJ-E507 verified sheet (the Processes tab until it ships).
 */
export function PortWarningSheet(props: {
  warning: { message: string; port: number; pid: number };
  onFreePort: () => void;
  onLaunchAnyway: () => void;
}) {
  return (
    <div
      className="flex flex-col gap-3 rounded-xl border border-hairline bg-overlay p-4 shadow-popover"
      role="alertdialog"
      aria-label="Port already held"
      data-testid="port-warning-sheet"
    >
      <p className="text-label text-ink" data-testid="port-warning-copy">
        {props.warning.message}
      </p>
      <div className="flex items-center gap-2">
        <Button size="sm" onClick={props.onFreePort}>
          Free this port
        </Button>
        <Button size="sm" variant="secondary" onClick={props.onLaunchAnyway}>
          Launch anyway
        </Button>
      </div>
    </div>
  );
}
