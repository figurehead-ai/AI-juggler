/**
 * AJ-E3812's performance budget, measured in jsdom: Settings › AI › Models
 * opens in 150 ms or less from the cache (the last answer painted in the
 * first render, the rest read lazily). Times are this process's CPU time
 * (`cpuTimed`, as `screens/home-timing.test.tsx` measures Home), so
 * another program's turn on a busy shared Mac doesn't count; jsdom is
 * slower than the app's WebKit, so a pass here is a pass there. Each
 * prints a `[perf]` line. The first open's reads are IPC and are timed in
 * the walk batch.
 */
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { forgetSharedReads } from "../../../lib/shared-read";
import { resetEngineView } from "../../../lib/bot-engine";
import { STATES, seedModels } from "../../../preview/ai-models";
import { cpuTimed } from "../../../test/cpuTime";
import { ModelsPane } from "./ModelsPane";

afterEach(() => {
  cleanup();
  forgetSharedReads();
  resetEngineView();
  for (const key of ["__AIJ_AI_CATALOG__", "__AIJ_AI_MODELS__", "__AIJ_AI_JOBS__", "__AIJ_AI_START__", "__AIJ_AI_ENGINE__", "__AIJ_OPENED__"]) Reflect.deleteProperty(window, key);
});

describe("AJ-E3812: the Models screen opens in 150 ms or less from the cache", () => {
  it("a later open paints Recommended and Installed in its first render (best of three)", async () => {
    seedModels(structuredClone(STATES.models!));
    render(<ModelsPane />);
    await waitFor(() => expect(screen.getByTestId("models-installed")).toBeTruthy());
    cleanup();
    const opens = [0, 1, 2].map(() => {
      const again = cpuTimed(() => render(<ModelsPane />));
      console.info(`[perf] Models opened again (cached), first render: ${again.cpuMs.toFixed(1)} ms CPU (${again.wallMs.toFixed(1)} ms wall)`);
      expect(screen.getByTestId("models-recommended")).toBeTruthy();
      expect(screen.queryByTestId("models-skeleton")).toBeNull();
      again.result.unmount();
      return again.cpuMs;
    });
    expect(Math.min(...opens)).toBeLessThanOrEqual(150);
  });
});
