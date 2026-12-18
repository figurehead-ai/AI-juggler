/**
 * 0.5.11 (the maintainer: "How often do you create bot reports?" came
 * back as one unreadable paragraph): an answer of three or more
 * sentences shows its first as the answer and lists the rest under it;
 * one or two stay one paragraph; the places named stay links; nothing
 * in the words is read as markup.
 */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { BotAnswerLines, answerLines } from "./BotAnswerLines";

vi.mock("./bot-nav", () => ({ useBotNav: () => ({ openSettings: vi.fn(), openRow: vi.fn(), openShortcut: vi.fn() }) }));

afterEach(cleanup);

const REPORTS = [
  "Three times a day: 9 AM, 1 PM and 6 PM.",
  "Each one is written only when something new happened.",
  "You can change the times by telling me, for example “only at 6 PM”.",
  "They are listed in Settings › Advanced › Scheduled work.",
];

describe("BotAnswerLines", () => {
  it("leads with the answer and lists what follows it", () => {
    render(<BotAnswerLines parts={REPORTS} className="text-body" />);
    expect(screen.getByTestId("bot-answer-lead").textContent).toBe(REPORTS[0]);
    const points = screen.getByTestId("bot-answer-points");
    expect(points.tagName).toBe("UL");
    expect(points.querySelectorAll("li")).toHaveLength(3);
    expect(points.textContent).not.toContain(REPORTS[0]);
  });

  it("keeps one or two sentences as one paragraph", () => {
    render(<BotAnswerLines parts={REPORTS.slice(0, 2)} className="text-body" />);
    expect(screen.queryByTestId("bot-answer-points")).toBeNull();
    expect(screen.getByText(/Three times a day/).closest("p")?.textContent).toBe(`${REPORTS[0]} ${REPORTS[1]}`);
  });

  it("keeps the places it names as links", () => {
    render(<BotAnswerLines parts={REPORTS} className="text-body" />);
    expect(screen.getByRole("button", { name: /Scheduled work/ })).toBeTruthy();
  });

  it("never reads the words as markup", () => {
    render(<BotAnswerLines parts={["<b>Hi</b> there.", "One.", "Two."]} className="text-body" />);
    expect(screen.getByTestId("bot-answer-lead").textContent).toBe("<b>Hi</b> there.");
    expect(document.querySelector("b")).toBeNull();
  });

  it("splits a general answer's text at its lines", () => {
    expect(answerLines("One.\nTwo.\n\n Three. ")).toEqual(["One.", "Two.", "Three."]);
    // An answer stored before 0.5.11 is one line.
    expect(answerLines("One. Two.")).toEqual(["One. Two."]);
  });
});
