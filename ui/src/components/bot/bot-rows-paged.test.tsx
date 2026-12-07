/**
 * 0.5.6: an answer's records are linked rows: the first five, then
 * "Show all N", then twenty more at a time; never numbered.
 */
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { BOT_NOW, R } from "../../preview/bot";
import { BotRowsPaged } from "./BotRows";
import type { BotRowInfo } from "../../types/generated/BotRowInfo";

const rows: BotRowInfo[] = Array.from({ length: 30 }, (_, i) => ({ ...R.web, id: `s-${i}`, title: `session ${i}` }));
const shown = () => screen.getByRole("list", { name: "Found" }).querySelectorAll("li").length;

afterEach(cleanup);

describe("BotRowsPaged", () => {
  it("shows five, then all by twenty", () => {
    render(<BotRowsPaged rows={rows} now={BOT_NOW} label="Found" />);
    expect(shown()).toBe(5);
    expect(screen.getByTestId("bot-rows-more").textContent).toBe("Show all 30");
    fireEvent.click(screen.getByTestId("bot-rows-more"));
    expect(shown()).toBe(25);
    expect(screen.getByTestId("bot-rows-more").textContent).toBe("Show 5 more");
    fireEvent.click(screen.getByTestId("bot-rows-more"));
    expect(shown()).toBe(30);
    expect(screen.queryByTestId("bot-rows-more")).toBeNull();
    expect(screen.getByRole("list", { name: "Found" }).textContent).not.toMatch(/^1/);
  });

  it("D-181: an account's figure from an old reading says so (about, and its age)", () => {
    const estimated = { ...R.work, id: "a-est", used_percent: 100, used_note: "estimated; last reading 71% used, yesterday" };
    const old = { ...R.personal, id: "a-old", used_percent: 29, used_note: "as of yesterday" };
    render(<BotRowsPaged rows={[estimated, old, R.work]} now={BOT_NOW} label="Found" />);
    const [first = "", second = "", third = ""] = Array.from(screen.getByRole("list", { name: "Found" }).querySelectorAll("li"), (li) => li.textContent ?? "");
    expect(first).toContain("about 100 % used");
    expect(first).toContain("estimated; last reading 71% used, yesterday");
    expect(second).toContain("29 % used");
    expect(second).not.toContain("about");
    expect(second).toContain("as of yesterday");
    expect(third).toContain("54 % used");
    expect(third).not.toMatch(/about|as of|estimated/);
  });

  it("shows nothing for no records, and no button for five or fewer", () => {
    const { container } = render(<BotRowsPaged rows={[]} now={BOT_NOW} label="Found" />);
    expect(container.textContent).toBe("");
    render(<BotRowsPaged rows={rows.slice(0, 5)} now={BOT_NOW} label="Found" />);
    expect(shown()).toBe(5);
    expect(screen.queryByTestId("bot-rows-more")).toBeNull();
  });
});
