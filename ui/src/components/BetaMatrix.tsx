/**
 * AJ-E210 — which switches are ready (Accounts, disclosure only): the
 * same ordered-pair table the switch badges derive from (D-04 — one
 * source, no drift). A REAL table (row headers, scoped columns, status
 * in TEXT) so a user can tell exactly which switches are ready; the rest
 * read "Beta". Never "lossless" (D-11). Plain words (AJ-E1535): no pair,
 * CI row, dogfood cell or ceiling. D-168: nothing says how, where or
 * whether a switch was tested; what isn't ready is Beta without a why.
 * No interaction: the matrix is release data, never set from here.
 */
import { useEffect, useState, type JSX } from "react";
import { Card } from "./primitives";
import { providerDisplayName } from "../lib/providers";
import { useTools } from "../lib/tools";
import { validationMatrix, type ValidationCellData } from "../lib/ipc/validation";
import { TableSkeleton, TextBone, TextLines } from "./skeleton";

/** One side of a switch: its tool, or (AJ-E1601) its tool through another
 * service. */
function sideName(tool: string, throughService?: boolean): string {
  return throughService ? `${providerDisplayName(tool)} through another service` : providerDisplayName(tool);
}

export function BetaMatrix(): JSX.Element {
  const [cells, setRows] = useState<ValidationCellData[] | null>(null);
  // Only switches between tools AI Juggler has: a researched pair for a
  // tool it can't run yet is nothing the user can do (AJ-E1535).
  const known = new Set(useTools().map((tool) => tool.id));
  const rows = cells?.filter((row) => known.has(row.from_tool ?? row.from) && known.has(row.to_tool ?? row.to)) ?? null;
  useEffect(() => {
    let alive = true;
    validationMatrix()
      .then((cells) => {
        if (alive) setRows(cells);
      })
      .catch(() => {
        if (alive) setRows([]);
      });
    return () => {
      alive = false;
    };
  }, []);

  if (rows === null) {
    return (
      // The card as it lands: its title and summary, then the table.
      <Card className="flex flex-col gap-3 p-4" aria-busy="true" data-testid="beta-matrix-loading">
        <span className="sr-only">Loading the switches</span>
        <span aria-hidden="true" className="flex flex-col gap-1">
          <TextBone size="section" width="w-48" />
          <TextLines lines={2} size="label" last="w-1/2" />
        </span>
        <TableSkeleton columns={[{ width: "w-1/3" }, {}, { width: "w-20" }]} rows={4} py="py-1.5" />
      </Card>
    );
  }
  const ready = rows.filter((row) => row.validated).length;
  return (
    <Card className="flex flex-col gap-3 p-4" data-testid="beta-matrix">
      <div>
        <p className="text-section font-semibold text-ink">Switches between apps</p>
        <p className="mt-1 text-xs text-ink-2" data-testid="beta-matrix-summary">
          {ready === 0
            ? `All ${rows.length} switches are in beta. `
            : `${ready} of ${rows.length} switches ready; ${rows.length - ready} in beta. `}
          Each says what carries, never more. Only ready switches are offered; the others show when you turn
          on switches still in beta in Settings › Switching.
        </p>
      </div>
      <div className="overflow-x-auto" tabIndex={0} role="region" aria-label="Switches between apps">
        <table className="w-full text-left text-label" data-testid="beta-matrix-table">
          <thead>
            <tr className="border-b border-hairline text-muted">
              <th scope="col" className="py-1.5 pr-3 font-medium">Switch</th>
              <th scope="col" className="py-1.5 pr-3 font-medium">What carries</th>
              <th scope="col" className="py-1.5 font-medium">Status</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => (
              <tr
                key={`${row.from}-${row.to}`}
                className="border-b border-hairline/50 align-top"
                data-testid="beta-matrix-row"
                data-validated={row.validated ? "true" : "false"}
              >
                <th scope="row" className="py-1.5 pr-3 font-normal text-ink">
                  {sideName(row.from_tool ?? row.from, row.from_service)} → {sideName(row.to_tool ?? row.to, row.to_service)}
                </th>
                <td className="py-1.5 pr-3">
                  {/* 0.5.1 B2 critique: what a switch carries is a fact, in ink; amber
                      is only for what the user must act on (PAT-COLOR), and
                      the Status column already says Beta. */}
                  <span className="text-ink">{row.badge}</span>
                  {row.advertised !== row.researched_ceiling && (
                    <span className="block text-label text-danger">one level less until a known problem is fixed</span>
                  )}
                </td>
                <td className="py-1.5 text-muted">
                  <span className="block">{row.validated ? "Ready ✓" : "Beta"}</span>
                  {row.notes.length > 0 && (
                    <span className="block text-label text-muted">{row.notes.join(" · ")}</span>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </Card>
  );
}
