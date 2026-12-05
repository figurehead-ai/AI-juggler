/**
 * 0.5.5 J20 proof fixture (docs/design/growing-lists.md §5.6): a long
 * Claude Code conversation, 2,000 turns of asks and replies with runs of
 * work and code in them. Invented, generic text: no real transcript.
 */
import type { FeedFixtureTurn } from "./conversation-feed";

const ASKS = ["Run the tests again and tell me what failed.", "Make the retry wait longer between tries.", "Rename the helper to something clearer.", "Why is the build slower than yesterday?", "Add a test for the empty case."];
const REPLIES = [
  "Ran the suite: **214 passed**, 2 skipped. Nothing failed this time.",
  "Done: the retry now waits 2 s, then 4 s, then 8 s, and gives up after the third try.",
  "Renamed it to `readSettledPage` in the three places that call it.",
  "The type check grew by about 20 %: two new generic helpers are checked in every file that imports them.",
  "Added a test that reads an empty list and expects no rows and no error.",
];

/** `count` turns, alternating, the newest last (`t0` is now). */
export function longConversation(t0: number, count = 2_000): FeedFixtureTurn[] {
  return Array.from({ length: count }, (_, index) => {
    const you = index % 2 === 0;
    const n = Math.floor(index / 2);
    const at_ms = t0 - (count - index) * 60_000;
    if (you) return { speaker: "you", blocks: [{ kind: "text", text: `${ASKS[n % ASKS.length]} (${n + 1})` }], at_ms, model: null };
    const work = n % 3 === 0 ? [{ kind: "steps", steps: ['ran "pnpm vitest run"'], title: "Ran a command", title_running: "Running a command", calls: [{ tool: "Bash", line: 'ran "pnpm vitest run"', failed: false, done: true }] }] : [];
    const code = n % 4 === 0 ? "\n\n```ts\nexport const RETRY_MS = [2_000, 4_000, 8_000];\n```" : "";
    return { speaker: "assistant", blocks: [...work, { kind: "text", text: `${REPLIES[n % REPLIES.length]}${code}` }], at_ms, model: "claude-opus-4-5" };
  });
}
