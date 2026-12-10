/**
 * 0.5.8 Settings copy (AI › Models): the words match what happens.
 * - #10: with nothing downloaded, the Installed legend never says a
 *   downloaded model covers the jobs;
 * - each job row says what the job does, under its name;
 * - Bot's AI failures shown on this page point at the page ("above"),
 *   never back to it, and never at a check the page doesn't offer.
 */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { InstalledSection } from "./ModelsInstalled";
import { INSTALLED, JOB_HINTS } from "./models-words";
import { JOB_ROWS } from "./models-view";
import { failureWords } from "../../../lib/bot-engine-words";

afterEach(cleanup);

describe("AI › Models words, 0.5.8", () => {
  it("nothing downloaded and no built-in model: the legend says how a download shows, not that one covers every job", () => {
    render(
      <InstalledSection
        info={{ installed: [], total_bytes: 0, download: null, declined: [] }}
        builtIn={null}
        jobs={null}
        automaticName={null}
        free={null}
        offline={false}
        onRemove={() => undefined}
      />,
    );
    const section = screen.getByTestId("models-installed").textContent ?? "";
    expect(section).toContain(INSTALLED.legendNone);
    expect(section).not.toContain(INSTALLED.legendOne);
  });

  it("every job row has a line saying what it does", () => {
    for (const job of JOB_ROWS) expect(JOB_HINTS[job].length, job).toBeGreaterThan(10);
  });

  it("a failure on this page points above, never back to Settings › AI › Models or at a check it lacks", () => {
    for (const kind of ["not_downloaded", "helper_didnt_start", "not_this_mac"] as const) {
      const words = failureWords(kind, "Qwen3 1.7B", true);
      expect(words.fix, kind).not.toContain("Settings › AI › Models");
      expect(`${words.line} ${words.fix}`, kind).not.toMatch(/this computer|check this/i);
    }
    expect(failureWords("not_this_mac", "Qwen3 1.7B", true).fix).toBe("Choose another model above.");
    expect(failureWords("not_this_mac", "Qwen3 1.7B").fix).toBe("Choose another model in Settings › AI › Models.");
  });
});
