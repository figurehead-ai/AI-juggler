/**
 * AJ-E3872 R4 — a teaching answer's named places are links, and a click
 * carries the target's key end to end: through Bot's links
 * (`BotNav.openPlace`, the shell's `BotNavProvider`) to Settings' own
 * link event, or to the guide route (`trust_open`, recorded by the
 * preview). Unknown places stay words.
 */
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import type { JSX } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { BotGeneralAnswer } from "./BotAnswerParts";
import { BotWrittenText } from "./BotWritten";
import { BotNavProvider } from "./BotHost";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";
import type { BotWritten } from "../../types/generated/BotWritten";

afterEach(() => {
  cleanup();
  Reflect.deleteProperty(window, "__AIJ_OPENED__");
});

const TURN: BotTurnInfo = {
  id: "t1", cursor: "t1", at_ms: 0, question: "How do I add another Claude profile?", lang: "en", outcome: "general", scope: null, rows: [], total: 0, tallies: [], unknown: null, shortcut: null,
  looked: { reach: "everything", scope: null, memories: 0 }, written: null, memory: null, used: [], live: true, redacted: false, flagged: false,
};
const opened = () => Reflect.get(window, "__AIJ_OPENED__");

function shell(children: JSX.Element) {
  return render(
    <BotNavProvider sessions={[]} openSession={vi.fn()} openPool={vi.fn()} openAccount={vi.fn()} openHome={vi.fn()} openUsage={vi.fn()}>
      {children}
    </BotNavProvider>,
  );
}

describe("AJ-E3872 R4 — places in Bot's answers open by id", () => {
  it("a Settings path opens Settings at that section, by its key", () => {
    const general = { text: "You can turn it off in Settings › Accounts › Usage readings.", off_topic: false, model_name: "Apple’s on-device model" };
    shell(<BotGeneralAnswer turn={{ ...TURN, general }} />);
    const answer = screen.getByTestId("bot-general");
    // The words stay the model's own.
    expect(answer.textContent).toContain(general.text);
    const link = within(answer).getByTestId("bot-place-link");
    expect(link.textContent).toBe("Settings › Accounts › Usage readings");
    expect(link.getAttribute("data-place")).toBe("settings:usage-readings");
    const sections = vi.fn();
    const listen = (event: Event) => sections(event instanceof CustomEvent ? Reflect.get(event.detail ?? {}, "section") : undefined);
    window.addEventListener("aij:open-settings", listen);
    fireEvent.click(link);
    window.removeEventListener("aij:open-settings", listen);
    expect(sections).toHaveBeenCalledWith("usage-readings");
  });

  it("a guide section in a written answer opens through the guide route, by page and anchor", () => {
    const written: BotWritten = {
      parts: [
        { text: "The guide covers it.", cites: [] },
        { text: "Its “Accounts and apps” › Add an app section says to choose Add an app on the Accounts page.", cites: [] },
      ],
      model_name: "Apple's on-device model",
      on_this_mac: true,
    };
    shell(<BotWrittenText written={written} turn={TURN} said={false} onUndo={vi.fn()} />);
    const link = screen.getByTestId("bot-place-link");
    expect(link.textContent).toBe("“Accounts and apps” › Add an app");
    expect(link.getAttribute("title")).toMatch(/browser/);
    fireEvent.click(link);
    expect(opened()).toEqual([{ kind: "guide", id: "accounts#add-an-app" }]);
  });

  it("an answer naming nothing the app has links nothing", () => {
    const general = { text: "Open System Settings › Privacy & Security, then Settings › Nowhere.", off_topic: false, model_name: "Apple’s on-device model" };
    shell(<BotGeneralAnswer turn={{ ...TURN, general }} />);
    expect(screen.queryByTestId("bot-place-link")).toBeNull();
    expect(screen.getByTestId("bot-general").textContent).toContain(general.text);
  });
});
