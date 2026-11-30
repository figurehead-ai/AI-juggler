// This process's CPU time (user + system) around synchronous work, for
// timing budgets in tests: other programs' turns on a busy machine don't
// count against it, as wall time does. Wall time is returned beside it.
// Tests run under Node; the app's types don't include Node's, so the one
// call is typed here.
// It counts the whole process: right with vitest's default `forks` pool
// (one process per file); under `pool: "threads"` it would count the
// other workers too.

interface CpuUsage {
  user: number;
  system: number;
}

const node = (globalThis as unknown as { process: { cpuUsage(previous?: CpuUsage): CpuUsage; env: Record<string, string | undefined> } }).process;

/** CI's shared runners are slower than the reference Mac (0.5.3: Home's
 * first render 41 ms here, 169 ms on a runner), so a budget is checked at
 * a runner factor there, as gyrus's exact budgets are (ADR-0038 §3): it
 * still catches a regression, while the reference Mac (and the preflight
 * on it) holds the budget itself. `AIJ_TIMING_FACTOR` overrides it. */
export const RUNNER_FACTOR = Number(node.env.AIJ_TIMING_FACTOR ?? "") || (node.env.CI ? 4 : 1);

/** A timing budget in ms, at this machine's runner factor. */
export function budgetMs(ms: number): number {
  return ms * RUNNER_FACTOR;
}

/** Runs `work` and returns its result with the CPU and wall time it took, in ms. */
export function cpuTimed<T>(work: () => T): { result: T; cpuMs: number; wallMs: number } {
  const wall = performance.now();
  const start = node.cpuUsage();
  const result = work();
  const used = node.cpuUsage(start);
  return { result, cpuMs: (used.user + used.system) / 1000, wallMs: performance.now() - wall };
}
