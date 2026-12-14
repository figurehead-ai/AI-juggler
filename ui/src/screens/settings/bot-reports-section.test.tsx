/**
 * D-196 (bot-briefings §6) vitest — Settings › AI › Bot reports: "Ask
 * each agent for a progress note" is on by default, its hint says what on
 * does and what it costs (one short turn of that session's account
 * usage; skipped near the limit), and it turns off.
 */
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { BotReportsSection, PROGRESS_NOTES, PROGRESS_NOTES_KEY } from "./ai/BotReportsSection";
import { appSettingGet, appSettingSet } from "../../lib/ipc/settings";

afterEach(cleanup);

describe("Settings › AI › Bot reports", () => {
  afterEach(() => appSettingSet(PROGRESS_NOTES_KEY, ""));

  it("asking each agent for a progress note is on by default, says what on does and costs, and turns off", async () => {
    render(<BotReportsSection />);
    const row = await screen.findByTestId("report-progress-notes");
    expect(row.textContent).toContain(PROGRESS_NOTES.title);
    expect(row.textContent).toContain(
      "Before a report, Bot asks each agent that worked in the window for a short progress note, and only when the agent is idle. The question and the agent's answer are added to that session, and they use a little of that session's account usage (one short turn).",
    );
    expect(row.textContent).toContain("It's skipped for an account near its limit.");
    expect(row.textContent).toContain("Turn this off and Bot writes from what the agents already said.");
    expect(row.textContent).not.toMatch(/started by|launched by/i);
    const box = row.querySelector<HTMLInputElement>("input[type=checkbox], [role=switch]")!;
    await vi.waitFor(() => expect(box.getAttribute("aria-checked") ?? String(box.checked)).toBe("true"));
    fireEvent.click(box);
    await vi.waitFor(async () => expect(await appSettingGet(PROGRESS_NOTES_KEY)).toBe("off"));
  });
});
