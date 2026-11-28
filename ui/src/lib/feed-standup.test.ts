/**
 * AJ-E3705 (0.5.3 P0) — the guard on the stand-up promise: no post says
 * "<app> worked on <title>". Every kind the feed has is told through the
 * templates (a post's story and its follow-up), from fixtures that carry
 * the facts Part A gives a turn (the request, the agent's words, its
 * calls, tests and diff stat), for an App in a terminal and the Claude
 * app alike, and no line may say "worked on".
 *
 * TODO(AJ-E3705 Part B, the stand-up templates): this fails today: the
 * fallback for a conversation whose transcript can't be read still says
 * "worked on". Part B rewrites the templates; then flip `it.fails` to
 * `it`.
 */
import { describe, expect, it } from "vitest";
import { feedItem } from "../preview/feed";
import { followUp, storyText, templateStory } from "./feed-story";
import type { FeedItemInfo } from "./ipc/feed";

const NOW = new Date(2026, 10, 28, 15, 0).getTime();

/** Every kind the backend writes (`FeedItemInfo.kind`'s list, with
 * `worked`, the honest fallback, and `agent_digest`'s own post). */
const KINDS = [
  "finished", "failed", "crashed", "ended", "restarted", "stopped", "reviewed", "archived", "answered", "worked",
  "switch", "switch_failed", "quota", "reset", "renewal", "credits", "this_mac", "app_started", "keep_alive_paused",
  "update", "found", "import", "watch", "task_done", "task_review", "task_blocked", "message",
];

const TURN: NonNullable<FeedItemInfo["facts"]["turn"]> = {
  request: "Add a mul function to calc",
  excerpt: "Added mul to calc.rs.",
  question: null,
  tools: [{ tool: "Edit", calls: 1 }, { tool: "Bash", calls: 1 }],
  commands: 1,
  commands_failed: 0,
  tests: "passed",
  test_runs: 1,
};

function fixtures(): FeedItemInfo[] {
  const authors: FeedItemInfo["author"][] = [
    { kind: "app", name: null, provider: "claude-code", folder: "acc-lab", folder_label: "Lab", desktop: true, turn_ends: true },
    { kind: "app", name: null, provider: "codex", folder: "acc-lab", folder_label: "Lab", desktop: false },
  ];
  return authors.flatMap((author, n) =>
    KINDS.map((kind) =>
      feedItem({
        id: `c:acc-lab:${n}:${kind}`,
        at_ms: NOW,
        kind,
        category: "other",
        subject: "Calculator",
        author,
        facts: { project: "shop", project_id: "p-shop", turn: TURN, changes: { turn: "t", files: 1, names: ["src/calc.rs"], added: 1, removed: 0 } },
        target: { conversation_id: "conv-1", account_id: "acc-lab" },
      }),
    ),
  );
}

describe("AJ-E3705 — posts read like a stand-up, never a log line", () => {
  // TODO(AJ-E3705 Part B): flip to `it` once the stand-up templates land.
  it.fails("no template says \"worked on\", for any kind or App", () => {
    const said = fixtures().flatMap((item) => [storyText(templateStory(item)), storyText(followUp(item))]);
    expect(said.filter((line) => /\bworked on\b/i.test(line))).toEqual([]);
  });
});
