/**
 * ADR-0042 §10.5–§10.6 vitest — What Bot noticed: each observed
 * preference with its confidence words and why; Forget says it won't be
 * learned again for 90 days; Forget all asks once; turning learning off
 * asks with "Also forget what Bot learned" ticked; How Bot reports lists
 * what the user set, each forgettable.
 */
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { BotNoticed, NOTICED } from "./BotNoticed";
import { seedLearning } from "../../lib/ipc/learning";

afterEach(cleanup);

const items = [
  { key: "observed:group:usage:usage", label: "You skip usage posts", why: "You asked for less like 6 in the last 2 weeks", band: "clear", stance: "dislikes", at_ms: 1 },
  { key: "observed:project:p-web:failure", label: "You follow web-app", why: "You pinned 3 and opened 9 in the last 3 weeks", band: "early", stance: "cares_about", at_ms: 2 },
];

describe("What Bot noticed", () => {
  it("shows each with its why and confidence words; Forget says it isn't learned again", async () => {
    seedLearning({ on: true, items }, [{ key: "report:scope_only:p-web", label: "Reports only about web-app" }]);
    render(<BotNoticed />);
    const rows = await screen.findAllByTestId("noticed-row");
    expect(rows).toHaveLength(2);
    expect(rows[0]!.textContent).toContain("Clear pattern · You asked for less like 6");
    expect(rows[1]!.textContent).toContain("Early sign");
    fireEvent.click(within(rows[0]!).getByRole("button", { name: `${NOTICED.forget}: You skip usage posts` }));
    expect(await screen.findByRole("status")).toHaveProperty("textContent", NOTICED.forgotten);
    expect(screen.getAllByTestId("noticed-row")).toHaveLength(1);
    expect(screen.getByTestId("report-pref-row").textContent).toContain("Reports only about web-app");
  });

  it("Forget all asks once, then forgets everything", async () => {
    seedLearning({ on: true, items });
    render(<BotNoticed />);
    const all = await screen.findByTestId("learning-forget-all");
    fireEvent.click(all);
    expect(all.textContent).toBe(NOTICED.forgetAllConfirm);
    expect(screen.getAllByTestId("noticed-row")).toHaveLength(2);
    fireEvent.click(all);
    await screen.findByTestId("learning-switch");
    await new Promise((r) => setTimeout(r, 0));
    expect(screen.queryAllByTestId("noticed-row")).toHaveLength(0);
  });

  it("turning learning off asks, the forget box ticked", async () => {
    seedLearning({ on: true, items });
    render(<BotNoticed />);
    fireEvent.click(await screen.findByTestId("learning-switch"));
    const ask = screen.getByTestId("learning-off");
    expect(within(ask).getByRole("checkbox")).toHaveProperty("checked", true);
    fireEvent.click(within(ask).getByRole("button", { name: NOTICED.offConfirm }));
    await new Promise((r) => setTimeout(r, 0));
    expect(screen.getByTestId("learning-switch").getAttribute("aria-checked")).toBe("false");
    expect(screen.queryAllByTestId("noticed-row")).toHaveLength(0);
  });
});
