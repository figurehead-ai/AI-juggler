/**
 * Helpers the design preview's mock calls share.
 */


/** AJ-E1503 seam: `__AIJ_LOAD_HANG__` keeps the first lists loading, so
 * the captures can show the placeholders. */
export function loadHang(): Promise<never> | null {
  return (window as unknown as { __AIJ_LOAD_HANG__?: boolean }).__AIJ_LOAD_HANG__ ? new Promise<never>(() => {}) : null;
}

/** The standing loading rule's gallery seam (2026-12-18):
 * `__AIJ_USAGE_HANG__` keeps Usage's reads loading, so the captures can
 * show its skeletons (the tiles, the charts, the cost cuts). */
export function usageHang(): Promise<never> | null {
  return Reflect.get(window, "__AIJ_USAGE_HANG__") === true ? new Promise<never>(() => {}) : null;
}
