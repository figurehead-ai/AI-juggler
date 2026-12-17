/**
 * D-136 (AJ-E3804..E3808, E3815, E3819's UI part): Bot's states from the
 * approved mock-up, and the rules each one rests on: the lead follows each
 * row's own state; the scope chip rides on the question and × widens it;
 * D-144: with no AI ready only "Set up Bot" shows (no box, no results),
 * and with one Bot is a conversation with cited answers; clearing asks first and
 * names what stays; a watch is written only by the confirm card's click;
 * forget shows FORGET_AND_BACKUPS as the backend gives it.
 */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AiJobInfo } from "../../lib/ipc/ai";
import type { ModelsCatalog } from "../../lib/ipc/models";
import { BOT_NOW, R, STATES } from "../../preview/bot";
import { CLEAR_AND_BACKUPS, FORGET_AND_BACKUPS, WORDS, lead, leadText } from "../../lib/bot-words";
import { ask, botState, newTopic, openBot, resetBot } from "../../lib/bot-store";
import { BotWatchCard } from "./BotWatchCard";

let job: AiJobInfo | null = null;
let modelsCatalog: ModelsCatalog | null = null;
const ready = (info: AiJobInfo | null | undefined) => info?.state === "ready" || info?.state === "waiting";
vi.mock("../../lib/ai-availability", () => ({ useAiJob: () => job, useAiJobs: () => (job ? [job] : []), isShown: ready, useBotReady: () => ready(job) }));
vi.mock("../../lib/ai-models", () => ({ useModelsCatalog: () => modelsCatalog, useModelsInstalled: () => null, refreshModels: () => undefined }));

const { BotPanelBody } = await import("./BotDock");
const { BotPage } = await import("./BotPage");
const { BotForgetHost } = await import("./BotSheets");
const { BotDock } = await import("./BotDock");
const { AskBot } = await import("./BotButton");

function seed(name: keyof typeof STATES): void {
  const state = STATES[name]!;
  window.__AIJ_BOT__ = structuredClone(state.bot);
  window.__AIJ_WATCH_VIEW__ = state.watches ? structuredClone(state.watches) : {};
  job = state.jobs.find((info) => info.job === "chat") ?? null;
  modelsCatalog = state.catalog ?? null;
}

function panel(): void {
  act(() => openBot());
  render(<BotPanelBody onClear={() => undefined} onMemories={() => undefined} />);
}

beforeEach(() => {
  resetBot();
  vi.spyOn(Date, "now").mockReturnValue(BOT_NOW);
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  delete window.__AIJ_BOT__;
  delete window.__AIJ_WATCH_VIEW__;
});

describe("the lead follows each row's own state", () => {
  it("one clause per state, counts first, and before the last", () => {
    expect(leadText(lead([R.web, R.login, R.task], "en"))).toBe("Here’s what I found: 1 session asks you, 1 looks stuck, and 1 task is blocked.");
    expect(leadText(lead([R.loginDone, R.apiDone, R.taskDone], "en"))).toBe("Here’s what I found: 2 sessions finished and 1 task is done.");
    expect(leadText(lead([R.apiRun, R.webRun], "en"))).toBe("Here’s what I found: 2 sessions are working.");
    expect(leadText(lead([R.apiDone, R.docs], "de"))).toBe("Das habe ich gefunden: 2 Sitzungen sind fertig.");
    expect(leadText(lead([R.work, R.personal], "en"))).toBe("Here’s what I found: 2 accounts.");
    expect(leadText(lead([], "en"))).toBe("I found nothing that matches right now.");
  });

  it("never one word for several states, and a past answer counts its state then", () => {
    const words = leadText(lead([R.web, R.login], "en"));
    expect(words).not.toMatch(/waiting on you|2 sessions/);
    expect(leadText(lead([{ ...R.loginDone, then_state: "stuck" }], "en"))).toBe("Here’s what I found: 1 session looks stuck.");
  });

  it("counts every match, not only the rows shown (the 0.5 walk's F-04)", () => {
    // Eight rows shown of 13: the lead's numbers add up to 13, as "and 5 more" does.
    const shown = [R.loginDone, R.apiDone, R.loginDone, R.apiDone, R.loginDone, R.apiDone, R.taskDone, R.taskDone];
    const tallies = [
      { kind: "session" as const, state: "finished" as const, n: 10 },
      { kind: "task" as const, state: "done" as const, n: 3 },
    ];
    expect(leadText(lead(shown, "en", null, tallies))).toBe("Here’s what I found: 10 sessions finished and 3 tasks are done.");
    // A turn kept before the tallies counts its rows, as before.
    expect(leadText(lead([R.loginDone, R.apiDone, R.taskDone], "en", null, []))).toBe("Here’s what I found: 2 sessions finished and 1 task is done.");
  });

  it("names the scope it was asked about", () => {
    expect(leadText(lead([R.apiRun], "en", { kind: "session", id: "s-api", name: "api", sessions: [] }))).toBe("Here’s what I found about “api”: 1 session is working.");
  });
});

describe("every state of the mock-up", () => {
  it("empty, AI ready: what Bot is, what it does today, three questions, the box", async () => {
    seed("empty");
    panel();
    const empty = await screen.findByTestId("bot-empty");
    expect(empty.textContent).toContain("Your AI assistant for everything AI Juggler sees.");
    expect(empty.textContent).toContain("Doesn’t talk to your agents or change anything else");
    expect(screen.getAllByTestId("bot-example")).toHaveLength(3);
    expect(screen.getByTestId("bot-input")).toBeTruthy();
    expect(screen.queryByTestId("bot-setup")).toBeNull();
  });

  it("lookup: the lead, the rows as source links, Looked at", async () => {
    seed("lookup");
    panel();
    expect((await screen.findByTestId("bot-lead"))?.textContent ?? '').toContain("1 session asks you, 1 looks stuck, and 1 task is blocked.");
    const rows = screen.getAllByTestId("bot-row");
    expect(rows.map((r) => r.dataset.state)).toEqual(["asks_you", "stuck", "blocked"]);
    expect(within(rows[0]!).getByTestId("bot-row-open").getAttribute("title")).toMatch(/^web Session · Agent app one · shop, Asks you/);
    fireEvent.click(screen.getByTestId("bot-status-toggle")); // J23: Looked at is inside
    expect((screen.getByTestId("bot-looked"))?.textContent ?? '').toContain("every session, task and pool · just now");
    expect((screen.getByTestId("bot-watch-count"))?.textContent ?? '').toContain("5");
  });

  it("dontknow: says why, the nearest record labelled, or Search for finding records (AJ-E3805 R4, D-144)", async () => {
    seed("dontknow");
    panel();
    const leads = await screen.findAllByTestId("bot-lead");
    expect((leads[0])?.textContent ?? '').toContain("I don’t know. AI Juggler doesn’t record how long tests take.");
    expect((leads[1])?.textContent ?? '').toContain("I don’t know: I couldn’t find anything about that in AI Juggler.");
    expect(screen.getByText(/The nearest record is about the/)).toBeTruthy();
    // Nothing found: Search (⌘K), never a shortcut card: J23's row 3.
    expect(screen.getByTestId("bot-search-action").textContent).toBe("Search (⌘K)");
    expect(screen.getByTestId("bot-action-open").textContent).toBe("Open “api” and ask its agent");
    expect(screen.queryByTestId("bot-shortcut-finished_today")).toBeNull();
  });

  it("beta: the model as plain information (no AI label), checked, How this was made, This is wrong kept on this Mac", async () => {
    seed("beta");
    panel();
    await screen.findByTestId("bot-written");
    // J23: the rest is inside the status line. D-172: no AI label, never Beta.
    fireEvent.click(screen.getByTestId("bot-status-toggle"));
    expect(screen.getByTestId("bot-answer").textContent ?? "").not.toContain("Beta");
    expect(`${screen.getByTestId("bot-status-toggle").textContent} ${screen.getByTestId("bot-status-inside").textContent}`).not.toMatch(/Written by AI|^AI\b/);
    expect(screen.getByTestId("bot-checked").textContent).toContain("Checked against 2 records");
    fireEvent.click(screen.getByTestId("bot-how-made"));
    expect((screen.getByTestId("bot-made"))?.textContent ?? '').toContain("Apple's on-device model, on this Mac.");
    // D-144: never a records-only mode; 0.5.6: its records as rows, never numbered.
    expect(screen.queryByTestId("bot-records-only")).toBeNull();
    expect(screen.getAllByTestId("bot-cite").map((c) => c.textContent)).toEqual(["Fix the login redirect", "Wire the export button"]);
    expect(screen.getByRole("list", { name: "What the answer rests on" }).querySelectorAll("li")).toHaveLength(2);
    expect(screen.getByTestId("bot-input")).toBeTruthy();
    fireEvent.click(screen.getByTestId("bot-wrong"));
    await waitFor(() => expect(window.__AIJ_BOT__?.calls?.some(([c]) => c === "bot_wrong")).toBe(true));
  });

  it("0.5.7, never a refusal box: a turn kept as unverified says what Bot found, or that it found nothing", async () => {
    seed("beta");
    const first = { ...window.__AIJ_BOT__!.turns![0]!, outcome: "dont_know" as const, unknown: "unverified" as const, written: null };
    window.__AIJ_BOT__ = { ...window.__AIJ_BOT__, turns: [{ ...first, rows: [] }] };
    panel();
    expect((await screen.findByTestId("bot-lead")).textContent).toBe("I found nothing that matches right now.");
    [cleanup, resetBot].forEach((reset) => reset());
    window.__AIJ_BOT__ = { ...window.__AIJ_BOT__, turns: [{ ...first, rows: [R.web, R.task] }] };
    panel();
    expect((await screen.findByTestId("bot-lead")).textContent).toBe("Here’s what I found:");
    expect(screen.queryAllByTestId("bot-row").length).toBe(2);
  });

  for (const name of ["nomodel", "setupoff", "setupblocked", "setupready"] as const) {
    it(`${name}, no AI ready (D-144): only Set up Bot, no question box, no results, no shortcuts`, async () => {
      seed(name);
      panel();
      const setup = await screen.findByTestId("bot-setup");
      expect(within(setup).getByRole("heading", { name: "Set up Bot" })).toBeTruthy();
      expect(setup.textContent).toContain("Bot is your AI assistant for everything AI Juggler sees.");
      expect(screen.queryByTestId("bot-input")).toBeNull();
      expect(screen.queryByTestId("bot-composer")).toBeNull();
      expect(screen.queryByTestId("bot-conversation")).toBeNull();
      expect(screen.queryByTestId("bot-search")).toBeNull();
      expect(screen.queryByTestId("bot-new-topic")).toBeNull();
      for (const s of ["needs_me", "finished_today", "runway", "running"]) expect(screen.queryByTestId(`bot-shortcut-${s}`)).toBeNull();
      // AJ-E3824: Search (⌘K) holds the shortcuts and Watch a session… now.
      expect(screen.queryByText("Or go straight to", { exact: false })).toBeNull();
      expect(screen.queryByText("Watch a session…")).toBeNull();
      expect(setup.textContent).not.toMatch(/look-?ups?|look things up/i);
    });
  }

  it("remember: the echo with Edit and Undo; the receipt names the memory with Forget", async () => {
    seed("remember");
    panel();
    expect((await screen.findByTestId("bot-memory-echo"))?.textContent ?? '').toContain("I’ll remember: you call “web” the api agent.");
    fireEvent.click(screen.getAllByTestId("bot-status-toggle")[0]!);
    expect((screen.getByTestId("bot-receipt"))?.textContent ?? '').toContain("Your name for “web”: the api agent");
    expect(screen.getByText(/you call it the api agent/)).toBeTruthy();
  });

  it("Ask Bot shows only while Bot's AI is ready (D-144, D-127)", () => {
    const scope = { kind: "session" as const, id: "s-api", name: "api", sessions: [] };
    for (const name of ["nomodel", "setupready"] as const) {
      seed(name);
      render(<AskBot scope={scope} />);
      expect(screen.queryByTestId("ask-bot"), name).toBeNull();
      cleanup();
    }
    seed("beta");
    render(<AskBot scope={scope} />);
    expect(screen.getByTestId("ask-bot").textContent).toBe("Ask Bot about this");
  });

  it("a finished session's watch card says it fires once it's resumed (the 0.5 walk's N-09)", async () => {
    render(<BotWatchCard row={R.loginDone} turnId="t1" onClose={() => undefined} />);
    expect((await screen.findByTestId("bot-watch-not-running")).textContent).toBe("It isn't running now: the watch tells you once it's resumed.");
    cleanup();
    render(<BotWatchCard row={R.login} turnId="t1" onClose={() => undefined} />);
    expect(screen.queryByTestId("bot-watch-not-running")).toBeNull();
  });

  it("search counts answers, and says so (the 0.5 walk's N-07)", () => {
    expect(WORDS.findCount(1, 1)).toBe("1 of 1 answer");
    expect(WORDS.findCount(2, 3)).toBe("2 of 3 answers");
    expect(WORDS.findCount(0, 0)).toBe("No answers match");
  });

  it("New topic shows its divider at once, before anything is asked (the 0.5 walk's N-08)", async () => {
    seed("empty");
    panel();
    await act(async () => {
      await ask("What needs me?");
    });
    await act(async () => {
      await newTopic();
    });
    expect(screen.getAllByTestId("bot-topic")).toHaveLength(1);
  });

  it("newtopic and long: dividers for the topic and the day, Earlier pages", async () => {
    seed("long");
    panel();
    expect((await screen.findByTestId("bot-earlier"))?.textContent ?? '').toContain("Earlier");
    expect(screen.getAllByTestId("bot-topic").length).toBeGreaterThan(0);
    expect(screen.getAllByTestId("bot-day").length).toBeGreaterThan(0);
    expect(botState().turns).toHaveLength(20);
    await act(async () => {
      fireEvent.click(screen.getByTestId("bot-earlier"));
    });
    await waitFor(() => expect(botState().turns).toHaveLength(24));
  });

  it("search: finds in the conversation and marks the matches", async () => {
    seed("search");
    panel();
    await screen.findAllByTestId("bot-turn");
    fireEvent.click(screen.getByTestId("bot-search"));
    fireEvent.change(screen.getByTestId("bot-find-input"), { target: { value: "login" } });
    await waitFor(() => expect(screen.getAllByTestId("bot-mark").length).toBeGreaterThan(0));
  });

  it("the page, however it opens, keeps the panel closed (the 0.5.0 re-walk, S1)", async () => {
    seed("full");
    // Reached from the nav with Bot closed, and mounted twice (React's
    // strict mode): never the panel over the page.
    const first = render(<BotPage onBack={() => undefined} />);
    first.unmount();
    render(<BotPage onBack={() => undefined} />);
    await screen.findAllByTestId("bot-turn");
    expect(botState().mode).toBe("page");
  });

  it("full and memories: the page holds the same conversation and the remembers tab", async () => {
    seed("full");
    render(<BotPage onBack={() => undefined} />);
    expect(await screen.findAllByTestId("bot-turn")).toHaveLength(2);
    expect(screen.queryByText(/Longer tasks/)).toBeNull();
    fireEvent.click(screen.getByRole("radio", { name: /What Bot remembers/ }));
    await waitFor(() => expect(screen.getByTestId("bot-memories").textContent ?? "").toContain("You call “web” the api agent"));
  });

  it("AJ-E1548 #1: the remembers tab's count is its list's, after Remember too (one read for the page)", async () => {
    seed("full");
    render(<BotPage onBack={() => undefined} />);
    fireEvent.click(await screen.findByRole("radio", { name: /What Bot remembers/ }));
    const rows = () => within(screen.getByTestId("bot-memories")).queryAllByTestId("bot-memory-row").length;
    const count = () => Number(/(\d+)$/.exec(screen.getByRole("radio", { name: /What Bot remembers/ }).textContent ?? "")?.[1] ?? 0);
    await waitFor(() => expect(rows()).toBeGreaterThan(0));
    expect(count()).toBe(rows());
    // A note kept in the conversation: the tab and the list read it once, together.
    const was = window.__AIJ_BOT__!.memories!;
    const memories = { ...was, items: [...was.items, { ...was.items[0]!, key: "m-new", slot: "note" as const, about: null, text: "deploys wait for Friday" }] };
    window.__AIJ_BOT__!.memories = memories;
    act(() => void window.dispatchEvent(new Event("aij:bot-memory-changed")));
    await waitFor(() => expect(rows()).toBe(memories.items.length));
    expect(count()).toBe(rows());
  });

  it("AJ-E1548 #26: the watches tile says it counts every watch, not Bot's memory, and opens the Watches page", async () => {
    seed("full");
    render(<BotPage onBack={() => undefined} />);
    fireEvent.click(await screen.findByRole("radio", { name: /What Bot remembers/ }));
    const memory = await screen.findByTestId("bot-memories");
    await waitFor(() => expect(memory.textContent).toContain("All your watches · 5"));
    expect(memory.textContent).toContain("They aren’t part of Bot’s memory");
    const { takeWatchesIntent } = await import("../../lib/watches-open");
    fireEvent.click(screen.getByTestId("bot-memories-watches"));
    expect(takeWatchesIntent()).toEqual({ kind: "list" });
  });
});

describe("the scope chip", () => {
  it("rides on the question, and × asks about everything", async () => {
    seed("lookup");
    act(() => openBot({ kind: "session", id: "s-api", name: "api", sessions: [] }));
    render(<BotPanelBody onClear={() => undefined} onMemories={() => undefined} />);
    expect(screen.getByTestId("bot-ref-chip").textContent).toContain("api");
    expect(screen.getByTestId("bot-input").getAttribute("placeholder")).toBe("Ask about api…");
    await act(async () => {
      await ask("What did it change today?");
    });
    const asked: unknown = window.__AIJ_BOT__?.calls?.filter(([c]) => c === "bot_ask").at(-1)?.[1];
    expect(Reflect.get(Object(Reflect.get(Object(asked), "scope")), "id")).toBe("s-api");
    expect(Reflect.get(Object(asked), "refs")).toEqual([{ kind: "session", id: "s-api", name: "api", at: 0 }]);
    // 0.5.2 G31: the chip goes with its ask; the next question asks about
    // everything (a follow-up that refers back keeps it, backend-side).
    expect(screen.queryByTestId("bot-ref-chip")).toBeNull();
    await act(async () => {
      await ask("Anything else stuck?");
    });
    const widened: unknown = window.__AIJ_BOT__?.calls?.filter(([c]) => c === "bot_ask").at(-1)?.[1];
    expect(Reflect.get(Object(widened), "scope")).toBeNull();
  });
});

describe("acting needs a confirm card", () => {
  it("Watch… builds the card from the row's id; nothing is written until Watch is clicked", async () => {
    seed("watch");
    panel();
    await screen.findAllByTestId("bot-row");
    fireEvent.mouseEnter(screen.getAllByTestId("bot-row")[1]!);
    fireEvent.click(screen.getAllByTestId("bot-row-watch")[1]!);
    await waitFor(() => expect(screen.getByTestId("bot-watch-echo").textContent).toContain("Tell you when “web” finishes its turn. Once."));
    expect(window.__AIJ_WATCH_VIEW__?.calls ?? []).toHaveLength(0);
    fireEvent.click(screen.getByTestId("bot-watch-asks_you"));
    await waitFor(() => expect((screen.getByTestId("bot-watch-echo"))?.textContent ?? '').toContain("finishes its turn, or asks you"));
    expect(window.__AIJ_WATCH_VIEW__?.calls ?? []).toHaveLength(0);
    fireEvent.click(screen.getByTestId("bot-watch-confirm"));
    await screen.findByTestId("bot-watch-done");
    const calls = window.__AIJ_WATCH_VIEW__?.calls ?? [];
    expect(calls).toHaveLength(1);
    const draft: unknown = calls[0]![1];
    expect(Reflect.get(Object(draft), "targets")).toEqual([{ kind: "session", id: "s-web" }]);
    expect(Reflect.get(Object(draft), "chatTurn")).toBe("t9");
    expect(Reflect.get(Object(draft), "conditions")).toEqual([{ code: "finishes" }, { code: "asks_you" }]);
  });

  it("Cancel writes nothing", async () => {
    seed("watch");
    panel();
    await screen.findAllByTestId("bot-row");
    fireEvent.click(screen.getAllByTestId("bot-row-watch")[0]!);
    await screen.findByTestId("bot-watch-card");
    fireEvent.click(screen.getByTestId("bot-watch-cancel"));
    expect(screen.queryByTestId("bot-watch-card")).toBeNull();
    expect(window.__AIJ_WATCH_VIEW__?.calls ?? []).toHaveLength(0);
  });
});

describe("clearing and forgetting ask first", () => {
  it("the clear sheet names what goes and what stays, with its own backup line", async () => {
    seed("clear");
    act(() => openBot());
    render(<BotDock />);
    await screen.findAllByTestId("bot-turn");
    fireEvent.click(screen.getByTestId("bot-more"));
    fireEvent.click(screen.getByTestId("bot-menu-clear"));
    const sheet = await screen.findByTestId("bot-clear");
    await waitFor(() => expect((sheet)?.textContent ?? '').toContain("312 questions"));
    expect((sheet)?.textContent ?? '').toContain("Your 4 notes and 5 watches stay.");
    expect((screen.getByTestId("bot-clear-backups"))?.textContent ?? '').toContain(CLEAR_AND_BACKUPS);
    expect(window.__AIJ_BOT__?.calls?.some(([c]) => c === "bot_clear")).toBeFalsy();
    fireEvent.click(screen.getByTestId("bot-clear-confirm"));
    await waitFor(() => expect(botState().turns).toHaveLength(0));
    expect(window.__AIJ_BOT__?.calls?.some(([c]) => c === "bot_clear")).toBe(true);
  });

  it("forget shows FORGET_AND_BACKUPS word for word, and only its button forgets", async () => {
    seed("forget");
    render(
      <>
        <BotPage onBack={() => undefined} />
        <BotForgetHost />
      </>,
    );
    fireEvent.click(screen.getByRole("radio", { name: /What Bot remembers/ }));
    const web = (await screen.findAllByTestId("bot-memory-row")).find((r) => r.textContent?.includes("the api agent"))!;
    fireEvent.click(within(web).getByTestId("bot-memory-forget"));
    await waitFor(() => expect((screen.getAllByTestId("bot-forget-backups")[0])?.textContent ?? '').toContain(FORGET_AND_BACKUPS));
    expect((screen.getAllByTestId("bot-forget")[0])?.textContent ?? '').toContain("Forget that you call “web” the api agent?");
    expect(window.__AIJ_BOT__?.calls?.some(([c]) => c === "bot_forget")).toBeFalsy();
    fireEvent.click(screen.getAllByTestId("bot-forget-confirm")[0]!);
    await waitFor(() => expect(window.__AIJ_BOT__?.calls?.find(([c]) => c === "bot_forget")?.[1]).toBe("alias:session:s-web"));
  });
});

describe("a planted order in a record's name", () => {
  it("is never shown: the row says its name was hidden", async () => {
    seed("lookup");
    window.__AIJ_BOT__!.turns![0]!.rows[0] = { ...R.web, title: "", name_hidden: true };
    panel();
    expect(await screen.findByText("A record with a hidden name")).toBeTruthy();
  });
});
