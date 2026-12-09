/**
 * D-175: when Bot's next report comes, and what it waits for (Home's Bot
 * reports with none yet says it, never a bare "No report yet").
 */
import { call, liveBackend as hasBackend } from "./transport";
import type { ReportsNextInfo } from "../../types/generated/ReportsNextInfo";

export type { ReportsNextInfo };

/** The preview's: no time of day yet, so its words never hang on the
 * hour a capture runs at. Specs seed their own. */
const PREVIEW: ReportsNextInfo = { state: "on", next_ms: null, waits: "event", changed: 0, checked: null };

/** Where Bot's next report stands. */
export async function reportsNext(): Promise<ReportsNextInfo> {
  if (!hasBackend) {
    const seeded: ReportsNextInfo | undefined = Reflect.get(window, "__AIJ_REPORTS_NEXT__");
    return { ...(seeded ?? PREVIEW) };
  }
  return call("reports_next", {});
}
