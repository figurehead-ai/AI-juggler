/**
 * AJ-E3401 vitest — the typed conversation on fixtures: a call's detail
 * one click deeper (R1), pictures lazy and checked with a viewer (R2),
 * links only after a confirmation showing the whole address (R3), code
 * blocks with Copy, a language and colours loaded in view (R4), a driven
 * session on the same renderer (R5); never HTML from agent text.
 */
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { TurnBlockInfo, TurnCallInfo, TurnInfo, TurnImageInfo } from "../../lib/ipc/conversations";

type Answer = { state: string; media_type: string | null; data: string | null };

type Calls = {
  image: Array<{ line: number; nth: number }>;
  detail: Array<{ kind: string; callLine: number | null; resultLine: number | null; callId: string; generation: number }>;
  opened: string[];
  imageAnswer: (line: number) => Answer;
  hold: Promise<void> | null;
};

const calls = vi.hoisted(
  (): Calls => ({
    image: [],
    detail: [],
    opened: [],
    imageAnswer: (line: number): Answer => ({ state: "shown", media_type: "image/png", data: `iVBORw0KGgo${line}` }),
    hold: null,
  }),
);

vi.mock("../../lib/ipc/conversations", async (importOriginal) => {
  const real = await importOriginal<typeof import("../../lib/ipc/conversations")>();
  return {
    ...real,
    conversationsImage: async (_ref: unknown, picture: TurnImageInfo) => {
      calls.image.push({ line: picture.line, nth: picture.nth });
      if (calls.hold) await calls.hold;
      return calls.imageAnswer(picture.line);
    },
    conversationsCallDetail: async (ref: { generation: number }, kind: string, callLine: number | null, resultLine: number | null, callId: string) => {
      calls.detail.push({ kind, callLine, resultLine, callId, generation: ref.generation });
      const output = Array.from({ length: 200 }, (_, n) => `line ${n + 1}`).join("\n") + "\n";
      const text = kind === "diff" ? "--- a.ts\n+++ a.ts\n@@ -1,2 +1,2 @@\n keep\n-old\n+new\n" : kind === "plan" ? "# Plan\n\n1. Fix" : "\u001b[31mred\u001b[0m\n" + output;
      return { state: "shown", kind, text, lines: text.split("\n").length - 1, cut_lines: 0, exit_code: null, redacted: kind === "output" ? 1 : 0 };
    },
    conversationsOpenLink: async (url: string) => {
      calls.opened.push(url);
    },
  };
});

import { Turn } from "./ConversationTurn";
import { FeedRefContext } from "./feed-ref";
import { forgetImages, THUMB_HEIGHT } from "./ConversationImage";
import { Markdown } from "./Markdown";

/** IntersectionObserver as a test drives it: nothing is in view until
 * `showAll` says so. */
class Seen implements IntersectionObserver {
  static all: Seen[] = [];
  readonly root = null;
  readonly rootMargin = "";
  readonly scrollMargin = "";
  readonly thresholds: readonly number[] = [];
  nodes: Element[] = [];
  constructor(private readonly callback: IntersectionObserverCallback) {
    Seen.all.push(this);
  }
  observe(node: Element): void {
    this.nodes.push(node);
  }
  disconnect(): void {
    this.nodes = [];
  }
  unobserve(): void {}
  takeRecords(): IntersectionObserverEntry[] {
    return [];
  }
  static showAll(): void {
    for (const seen of [...Seen.all]) {
      if (seen.nodes.length === 0) continue;
      const entries: IntersectionObserverEntry[] = seen.nodes.map((target) => ({
        isIntersecting: true,
        target,
        time: 0,
        intersectionRatio: 1,
        boundingClientRect: target.getBoundingClientRect(),
        intersectionRect: target.getBoundingClientRect(),
        rootBounds: null,
      }));
      seen.callback(entries, seen);
    }
  }
}

beforeEach(() => {
  Seen.all = [];
  vi.stubGlobal("IntersectionObserver", Seen);
  calls.image = [];
  calls.detail = [];
  calls.opened = [];
  calls.hold = null;
  forgetImages();
});

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const REF = { subscription: 3, generation: 7 };

function block(kind: string, extra: Partial<TurnBlockInfo> = {}): TurnBlockInfo {
  return { kind, text: "", steps: [], hidden: 0, calls: [], thoughts: [], title: null, title_running: null, after_thinking: false, message_id: null, at_ms: null, final_answer: false, ...extra };
}

function call(extra: Partial<TurnCallInfo>): TurnCallInfo {
  return { tool: "Bash", line: 'ran "make"', description: null, command: "make", file_path: null, path: null, pattern: null, query: null, subagent_type: null, done: true, failed: false, result_kind: null, at_ms: null, ...extra };
}

function image(line: number, extra: Partial<TurnImageInfo> = {}): TurnImageInfo {
  return { line, nth: 0, media_type: "image/png", width: 1600, height: 1000, kind: "inline", url: null, ...extra };
}

function turn(speaker: string, blocks: TurnBlockInfo[], extra: Partial<TurnInfo> = {}): TurnInfo {
  return { id: `7:${speaker}`, revision: 1, offset: 0, open: false, speaker, blocks, blocks_hidden: 0, at_ms: null, model: null, redacted: 0, ...extra };
}

function show(t: TurnInfo, layout = "stretches") {
  return render(
    <FeedRefContext.Provider value={REF}>
      <ol>
        <Turn turn={t} tool="claude-code" speaker="Claude" layout={layout} asks={false} startedMs={null} working={false} />
      </ol>
    </FeedRefContext.Provider>,
  );
}

const run = block("steps", {
  steps: ['ran "make test"', "Edit a.ts", "updated the task list", "ran a subagent"],
  title: "Ran a command, edited a file",
  thoughts: ["I should check the tests first."],
  calls: [
    call({ call_id: "t1", line: 'ran "make test"', detail: { kind: "output", call_line: 10, result_line: 20, added: null, removed: null, lines: 200, exit_code: null } }),
    call({ call_id: "t2", tool: "Edit", line: "Edit a.ts", detail: { kind: "diff", call_line: 30, result_line: 40, added: 1, removed: 1, lines: null, exit_code: null } }),
    call({ call_id: "t3", tool: "TodoWrite", line: "updated the task list", plan: { items: [{ text: "Read", done: true, doing: false }, { text: "Fix", done: false, doing: true }, { text: "Ship", done: false, doing: false }], hidden: 0, explanation: null } }),
    call({ call_id: "t4", tool: "Task", line: "ran a subagent", subagent_type: "Explore", description: "Find the payment code", images: [image(50)] }),
  ],
});

describe("AJ-E3401 R1: details one click deeper", () => {
  it("a step says what it has; opening it reads the detail by its offsets", async () => {
    show(turn("assistant", [run, block("text", { text: "Done." })], { usage: { input: 1200, output: 340, cache_read: 0, cache_write: 0, cost_micros: 21_000 } }));
    // Tokens and cost, muted in the head, the breakdown in its title.
    expect(screen.getByTestId("turn-usage").textContent).toContain("1.5k tokens · $0.02");
    // Plan and subagent at the default depth.
    expect(screen.getByTestId("plan-card").textContent).toContain("Plan · 1 of 3 done");
    expect(screen.getByTestId("subagent-card").textContent).toContain("Explore");
    expect(screen.getByTestId("subagent-card").textContent).toContain("Find the payment code");
    // Nothing read until asked.
    fireEvent.click(screen.getByTestId("last-turn-fold-toggle"));
    expect(calls.detail).toEqual([]);
    const toggles = screen.getAllByTestId("step-detail-toggle");
    expect(toggles.map((t) => t.textContent)).toEqual(["Output · 200 lines", "Diff +1 −1"]);
    fireEvent.click(toggles[0]!);
    await screen.findByTestId("output-block");
    expect(calls.detail[0]).toEqual({ kind: "output", callLine: 10, resultLine: 20, callId: "t1", generation: 7 });
    // Head and tail, the colours as classes (never HTML), a key taken out.
    expect(screen.getByTestId("output-cut").textContent).toContain("lines");
    expect(screen.getByText("red").className).toContain("text-danger");
    expect(screen.getByTestId("step-detail").textContent).toContain("1 key taken out");
    fireEvent.click(screen.getByTestId("output-show-all"));
    expect(screen.queryByTestId("output-cut")).toBeNull();
    fireEvent.click(toggles[1]!);
    const diff = await screen.findByTestId("diff-view");
    expect(diff.querySelectorAll("[data-diff='add']")).toHaveLength(1);
    expect(diff.querySelectorAll("[data-diff='del']")).toHaveLength(1);
    // Thinking behind its own toggle.
    expect(screen.queryByTestId("thought")).toBeNull();
    fireEvent.click(screen.getByTestId("thinking-toggle"));
    expect(screen.getByTestId("thought").textContent).toBe("I should check the tests first.");
  });

  it("a step with nothing recorded has no button", () => {
    show(turn("assistant", [block("steps", { steps: ['ran "ls"'], calls: [call({ call_id: "t9" })] })]));
    fireEvent.click(screen.getByTestId("last-turn-fold-toggle"));
    expect(screen.queryByTestId("step-detail-toggle")).toBeNull();
  });
});

describe("AJ-E3401 R2: pictures", () => {
  it("your pasted picture holds its space and loads only in view", async () => {
    show(turn("you", [block("text", { text: "look" }), block("image", { image: image(5) })]));
    const thumb = screen.getByTestId("conversation-image");
    expect(thumb.dataset.state).toBe("waiting");
    expect(thumb.style.height).toBe(`${THUMB_HEIGHT}px`);
    // 0.5.7 (item 1e): a definite width, capped by the column (WebKit sized
    // `min(100%, W)` inside your turn from nothing).
    expect(thumb.style.width).toBe("256px");
    expect(thumb.style.maxWidth).toBe("100%");
    expect(calls.image).toEqual([]);
    act(() => Seen.showAll());
    await waitFor(() => expect(screen.getByTestId("conversation-image").dataset.state).toBe("shown"));
    expect(calls.image).toEqual([{ line: 5, nth: 0 }]);
    const img = screen.getByTestId("conversation-image").querySelector("img")!;
    expect(img.getAttribute("src")).toMatch(/^data:image\/png;base64,/);
    // The viewer: Fit and 100 %, Copy, Save…, Close (Esc).
    fireEvent.click(screen.getByTestId("conversation-image"));
    expect(screen.getByTestId("image-viewer")).toBeTruthy();
    fireEvent.click(screen.getByTestId("image-viewer-zoom"));
    expect(screen.getByTestId("image-viewer-zoom").textContent).toBe("Fit");
    expect(screen.getByTestId("image-viewer-copy")).toBeTruthy();
    expect(screen.getByTestId("image-viewer-save")).toBeTruthy();
    fireEvent.keyDown(window, { key: "Escape" });
    expect(screen.queryByTestId("image-viewer")).toBeNull();
  });

  it("a refused picture says why; a web picture is a link, never loaded", async () => {
    calls.imageAnswer = () => ({ state: "too_large", media_type: null, data: null });
    show(turn("you", [block("image", { image: image(5) }), block("image", { image: image(6, { kind: "web", url: "https://evil.example/x.png", width: null, height: null }) })]));
    act(() => Seen.showAll());
    await waitFor(() => expect(screen.getByTestId("conversation-image").dataset.state).toBe("too_large"));
    expect(screen.getByTestId("conversation-image").textContent).toContain("Too large to show here");
    expect(calls.image).toEqual([{ line: 5, nth: 0 }]);
    expect(screen.getByTestId("conversation-image-link").textContent).toBe("Image on evil.example");
    expect(document.querySelectorAll("img")).toHaveLength(0);
    calls.imageAnswer = (line: number) => ({ state: "shown", media_type: "image/png", data: `iVBORw0KGgo${line}` });
  });

  it("a type the backend didn't tell from the bytes is never drawn", async () => {
    calls.imageAnswer = () => ({ state: "shown", media_type: "image/svg+xml", data: "PHN2Zy8+" });
    show(turn("you", [block("image", { image: image(8) })]));
    act(() => Seen.showAll());
    await waitFor(() => expect(screen.getByTestId("conversation-image").dataset.state).toBe("not_a_picture"));
    expect(document.querySelectorAll("img")).toHaveLength(0);
    calls.imageAnswer = (line: number) => ({ state: "shown", media_type: "image/png", data: `iVBORw0KGgo${line}` });
  });

  it("twenty screenshots paint at once with placeholders, decoded four at a time", async () => {
    let release: () => void = () => {};
    calls.hold = new Promise<void>((resolve) => (release = resolve));
    const blocks = Array.from({ length: 20 }, (_, n) => block("image", { image: image(100 + n) }));
    const started = performance.now();
    show(turn("you", blocks));
    const painted = performance.now() - started;
    expect(screen.getAllByTestId("conversation-image")).toHaveLength(20);
    expect(screen.getAllByTestId("conversation-image").every((thumb) => thumb.dataset.state === "waiting")).toBe(true);
    // The budget is 150 ms in the app; jsdom on a shared Mac is slower,
    // so the test holds a looser bound and the manifest records the time.
    expect(painted).toBeLessThan(600);
    act(() => Seen.showAll());
    await waitFor(() => expect(calls.image.length).toBe(4));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(calls.image.length).toBe(4);
    release();
    calls.hold = null;
    await waitFor(() => expect(calls.image.length).toBe(20));
    await waitFor(() => expect(screen.getAllByTestId("conversation-image").every((thumb) => thumb.dataset.state === "shown")).toBe(true));
  });
});

describe("AJ-E3401 R3: links behind a confirmation", () => {
  it("opens only after the whole address is shown and confirmed", async () => {
    render(<Markdown text={"See [the docs](https://docs.example.com/a?b=c) and https://example.org/page."} />);
    const links = screen.getAllByTestId("md-link");
    expect(links.map((l) => l.textContent)).toEqual(["the docs", "https://example.org/page"]);
    fireEvent.click(links[0]!);
    expect(screen.getByTestId("open-link-address").textContent).toBe("https://docs.example.com/a?b=c");
    expect(calls.opened).toEqual([]);
    // Cancel opens nothing.
    fireEvent.click(screen.getByText("Cancel"));
    expect(screen.queryByTestId("open-link")).toBeNull();
    expect(calls.opened).toEqual([]);
    fireEvent.click(links[0]!);
    fireEvent.click(screen.getByTestId("open-link-go"));
    await waitFor(() => expect(calls.opened).toEqual(["https://docs.example.com/a?b=c"]));
    await waitFor(() => expect(screen.queryByTestId("open-link")).toBeNull());
  });

  it("a script or file address stays words; a picture on the web is a link, never an image", () => {
    render(<Markdown text={"[click](javascript:alert(1)) [local](file:///etc/passwd) ![cat](https://cats.example/c.png)"} />);
    const inert = screen.getAllByTestId("md-link");
    expect(inert.every((l) => l.dataset.inert === "true" && l.tagName === "SPAN")).toBe(true);
    fireEvent.click(inert[0]!);
    expect(screen.queryByTestId("open-link")).toBeNull();
    expect(screen.getByTestId("md-image-link").textContent).toBe("Image: cat on cats.example");
    expect(document.querySelectorAll("img, a, script")).toHaveLength(0);
  });
});

describe("AJ-E3401 R4: code blocks", () => {
  it("have their language and Copy, and colours only once in view", async () => {
    const write = vi.fn(() => Promise.resolve());
    Object.defineProperty(navigator, "clipboard", { value: { writeText: write }, configurable: true });
    render(<Markdown text={"```ts\nconst answer = 42; // why\n```\n\n```\nplain words\n```"} />);
    const [ts, plain] = screen.getAllByTestId("md-code");
    expect(screen.getAllByTestId("md-code-lang").map((l) => l.textContent)).toEqual(["ts", "Code"]);
    expect(ts!.dataset.highlighted).toBeUndefined();
    act(() => Seen.showAll());
    await waitFor(() => expect(ts!.dataset.highlighted).toBe("true"));
    expect(ts!.querySelector(".text-accent-hi")?.textContent).toBe("const");
    expect(ts!.querySelector(".italic")?.textContent).toBe("// why");
    expect(plain!.dataset.highlighted).toBeUndefined();
    fireEvent.click(screen.getAllByTestId("md-code-copy")[0]!);
    await waitFor(() => expect(screen.getAllByTestId("md-code-copy")[0]!.textContent).toBe("Copied"));
    expect(write).toHaveBeenCalledWith("const answer = 42; // why");
  });
});
