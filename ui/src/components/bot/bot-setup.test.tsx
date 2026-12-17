/**
 * AJ-E3871 — setting AI Juggler up with Bot, the window's side: the offer
 * once on Bot's start screen (Not now skips the walk, and the start
 * screen keeps a quiet entry), a step's card under the newest answer
 * (its button opens the app's own flow and only then is the step done;
 * Skip this; Skip setup; the guide link; a step that can't run yet shows
 * its button disabled with the reason), the line under a newest answer
 * without a card, Set up again, and the walk's ways in asking Bot in the
 * user's own words (Bot's loop answers them, never a keyword route here).
 */
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { BotTurn } from "./BotTurn";
import { BotSetupCard, type SetupCard } from "./BotSetupCard";
import { BotSetupEntry } from "./BotSetupParts";
import { primariesIn } from "../primitives";
import { FIND_APPS } from "../../lib/found-tools";
import { resetSetup, setUpAgain, SETUP_TOPICS, SETUP_WORDS } from "../../lib/bot-setup";
import { SETUP_ORDER, type BotSetupInfo } from "../../lib/ipc/bot-setup";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";

const NOW = 1_800_000_000_000;
const walking = (over: Partial<BotSetupInfo> = {}): BotSetupInfo => ({ state: "walking", next: "add", number: 2, of: 8, done: ["name", "apps"], skipped: [], ...over });
const card = (topic: string, over: Partial<SetupCard> = {}): SetupCard => ({ card: "setup", topic, number: (SETUP_ORDER as readonly string[]).indexOf(topic), of: 8, title: topic, page: "first-run", blocked: null, ...over });
const calls = () => window.__AIJ_BOT_SETUP__?.calls ?? [];
const asked = () => (window.__AIJ_BOT__?.calls ?? []).filter(([name]) => name === "bot_ask").map(([, input]) => String(Reflect.get(Object(input), "question")));

function turn(over: Partial<BotTurnInfo> = {}): BotTurnInfo {
  return {
    id: "t1", cursor: "t1", at_ms: NOW - 60_000, question: SETUP_WORDS.start, lang: "en", outcome: "answered", scope: null, rows: [], total: 0, tallies: [], unknown: null, shortcut: null,
    looked: { reach: "everything", scope: null, memories: 0 }, written: { parts: [{ text: "Hi! What should I call you?", cites: [] }], model_name: "On this computer", on_this_mac: true }, memory: null, used: [], live: true, redacted: false, flagged: false,
    ...over,
  };
}

beforeEach(() => {
  resetSetup();
  window.__AIJ_BOT_SETUP__ = {};
  window.__AIJ_BOT__ = {};
});
afterEach(() => {
  cleanup();
  delete window.__AIJ_BOT_SETUP__;
  delete window.__AIJ_BOT__;
});

describe("the offer, once", () => {
  it("shows on the first visit and is kept as made at once; Set up with Bot asks Bot in the user's words", async () => {
    render(<BotSetupEntry />);
    const offer = await screen.findByTestId("bot-setup-offer");
    expect(offer.textContent).toContain(SETUP_WORDS.offerTitle);
    expect(calls()).toEqual([["bot_setup_offered", {}]]);
    await act(async () => {
      fireEvent.click(screen.getByTestId("bot-setup-offer-start"));
    });
    // The loop answers: no step is picked here.
    expect(asked()).toEqual([SETUP_WORDS.start]);
  });

  it("Not now skips the walk; afterwards only the quiet entry shows, and it starts the walk", async () => {
    render(<BotSetupEntry />);
    await act(async () => {
      fireEvent.click(await screen.findByTestId("bot-setup-offer-later"));
    });
    expect(calls().at(-1)).toEqual(["bot_setup_skip", {}]);
    cleanup();
    render(<BotSetupEntry />);
    const entry = await screen.findByTestId("bot-setup-entry");
    expect(screen.queryByTestId("bot-setup-offer")).toBeNull();
    expect(entry.textContent).toContain(SETUP_WORDS.entryStart);
    expect(calls().filter(([name]) => name === "bot_setup_offered")).toHaveLength(1);
  });

  it("paused part-way, the entry continues where it stopped", async () => {
    window.__AIJ_BOT_SETUP__ = { info: walking({ state: "paused", done: ["name", "apps", "add"], next: "permissions", number: 3 }) };
    render(<BotSetupEntry />);
    const entry = await screen.findByTestId("bot-setup-entry");
    expect(entry.textContent).toContain(SETUP_WORDS.entryResume);
    expect(entry.textContent).toContain("2 of 8 steps done");
    await act(async () => {
      fireEvent.click(entry);
    });
    expect(asked()).toEqual([SETUP_WORDS.resume]);
  });

  it("finished, nothing shows", async () => {
    window.__AIJ_BOT_SETUP__ = { info: walking({ state: "done", next: null, number: 0, done: [...SETUP_ORDER] }) };
    const { container } = render(<BotSetupEntry />);
    await act(async () => undefined);
    expect(container.textContent).toBe("");
  });
});

describe("a step's card", () => {
  it("under the newest answer; its button opens the flow and only then is the step done", async () => {
    window.__AIJ_BOT_SETUP__ = { info: walking() };
    let opened = 0;
    const stop = () => window.removeEventListener("aij:open-settings", count);
    const count = () => (opened += 1);
    window.addEventListener("aij:open-settings", count);
    render(<BotTurn turn={turn({ card: card("reports", { page: "bot" }) })} now={NOW} latest />);
    const shown = screen.getByTestId("bot-setup-card");
    expect(shown.textContent).toContain("Setup · 6 of 8");
    expect(shown.textContent).toContain(SETUP_TOPICS.reports!.does);
    // One look: no filled primary in a card under an answer.
    expect(primariesIn(shown)).toHaveLength(0);
    expect(calls()).toEqual([]);
    await act(async () => {
      fireEvent.click(screen.getByTestId("bot-setup-primary"));
    });
    expect(opened).toBe(1);
    expect(calls()).toEqual([["bot_setup_mark", { topic: "reports", act: "done" }]]);
    expect(screen.getByTestId("bot-setup-step-done").textContent).toContain("Done.");
    await act(async () => {
      fireEvent.click(screen.getByTestId("bot-setup-next"));
    });
    expect(asked()).toEqual([SETUP_WORDS.next]);
    stop();
  });

  it("an older answer's card isn't shown again", () => {
    render(<BotTurn turn={turn({ card: card("reports") })} now={NOW} latest={false} />);
    expect(screen.queryByTestId("bot-setup-card")).toBeNull();
  });

  it("Skip this keeps the skip and asks Bot for the next step; Skip setup skips the walk", async () => {
    window.__AIJ_BOT_SETUP__ = { info: walking() };
    render(<BotSetupCard card={card("add")} onClose={() => undefined} />);
    await act(async () => {
      fireEvent.click(screen.getByTestId("bot-setup-skip-this"));
    });
    expect(calls()).toEqual([["bot_setup_mark", { topic: "add", act: "skip" }]]);
    expect(asked()).toEqual([SETUP_WORDS.next]);
    await act(async () => {
      fireEvent.click(screen.getByTestId("bot-setup-skip-all"));
    });
    expect(calls().at(-1)).toEqual(["bot_setup_skip", {}]);
    expect(screen.getByTestId("bot-setup-skipped").textContent).toContain("Continue setup");
  });

  it("a step that can't run yet shows its button disabled with the reason (D-127)", () => {
    const blocked = "Pools need a project first: work in a project folder in any of your apps, and it shows up here.";
    render(<BotSetupCard card={card("pools", { page: "pools", blocked })} onClose={() => undefined} />);
    expect(screen.getByTestId("bot-setup-primary").hasAttribute("disabled")).toBe(true);
    expect(screen.getByTestId("bot-setup-blocked").textContent).toBe(blocked);
  });

  it("permissions open the setup wizard at its Permissions step, where each prompt is primed first", async () => {
    const opened: unknown[] = [];
    const seen = (event: Event) => opened.push(event instanceof CustomEvent ? event.detail : null);
    window.addEventListener(FIND_APPS, seen);
    render(<BotSetupCard card={card("permissions")} onClose={() => undefined} />);
    await act(async () => {
      fireEvent.click(screen.getByTestId("bot-setup-primary"));
    });
    expect(opened).toEqual([{ at: "access" }]);
    expect(calls()).toEqual([["bot_setup_mark", { topic: "permissions", act: "done" }]]);
    window.removeEventListener(FIND_APPS, seen);
  });

  it("tasks: nothing to click, only Next step (AI Juggler never writes a task)", () => {
    render(<BotSetupCard card={card("tasks", { page: "tasks" })} onClose={() => undefined} />);
    expect(screen.queryByTestId("bot-setup-primary")).toBeNull();
    expect(screen.getByTestId("bot-setup-next")).toBeTruthy();
    expect(screen.getByTestId("bot-setup-card").textContent).toContain("your agents write and run tasks");
  });

  it("every topic has its card's words; none says Mac", () => {
    for (const id of SETUP_ORDER) {
      const words = SETUP_TOPICS[id]!;
      expect(words.does.length).toBeGreaterThan(10);
      expect(`${words.does} ${words.primary ?? ""}`).not.toMatch(/\bMac\b/);
    }
  });
});

describe("under way, without a card", () => {
  it("the newest answer has the walk's line: Next step and Skip setup", async () => {
    window.__AIJ_BOT_SETUP__ = { info: walking() };
    render(<BotTurn turn={turn()} now={NOW} latest />);
    const foot = await screen.findByTestId("bot-setup-foot");
    expect(foot.textContent).toContain("Setting up · 2 of 8");
    await act(async () => {
      fireEvent.click(screen.getByTestId("bot-setup-foot-next"));
    });
    expect(asked()).toEqual([SETUP_WORDS.next]);
  });

  it("not under way, there is no line", async () => {
    window.__AIJ_BOT_SETUP__ = { info: walking({ state: "skipped" }) };
    render(<BotTurn turn={turn()} now={NOW} latest />);
    await act(async () => undefined);
    expect(screen.queryByTestId("bot-setup-foot")).toBeNull();
  });
});

describe("Set up again", () => {
  it("forgets the walk and asks Bot to start it", async () => {
    window.__AIJ_BOT_SETUP__ = { info: walking({ state: "done", next: null, done: [...SETUP_ORDER] }) };
    await act(async () => {
      await setUpAgain();
    });
    expect(calls()).toEqual([["bot_setup_again", {}]]);
    expect(asked()).toEqual([SETUP_WORDS.start]);
  });
});
