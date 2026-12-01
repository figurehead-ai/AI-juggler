/**
 * AJ-E3401: a conversation with each typed block (generic names only):
 * your words with a pasted screenshot, a run of work whose calls have an
 * output, a diff, a plan and a subagent, a tool's screenshot, thinking in
 * words, a reply with a code block, a link and a picture on the web, and
 * the turn's tokens and cost.
 */
const shot = (line: number, width = 1440, height = 900) => ({ line, nth: 0, media_type: "image/png", width, height, kind: "inline", url: null });

const call = (extra: Record<string, unknown>) => ({
  tool: "Bash",
  line: 'ran "pnpm test"',
  description: null,
  command: null,
  file_path: null,
  path: null,
  pattern: null,
  query: null,
  subagent_type: null,
  done: true,
  failed: false,
  result_kind: null,
  at_ms: null,
  ...extra,
});

export function typedTurns(t0: number) {
  const MIN = 60_000;
  return [
    {
      speaker: "you",
      at_ms: t0 - 9 * MIN,
      blocks: [
        { kind: "text", text: "The checkout total is off by a cent. Here's what I see:" },
        { kind: "image", image: shot(1200) },
      ],
    },
    {
      speaker: "assistant",
      at_ms: t0 - 6 * MIN,
      model: "claude-opus-5-5",
      usage: { input: 1_840, output: 1_210, cache_read: 48_000, cache_write: 2_200, cost_micros: 61_000 },
      blocks: [
        { kind: "text", text: "I'll find where the total is rounded and check it against the tests." },
        {
          kind: "steps",
          title: "Ran a command, edited a file, updated the plan",
          steps: ['ran "pnpm test totals"', "Edit src/pay.ts", "updated the task list", "ran a subagent", "took a screenshot"],
          thoughts: ["The total sums before rounding; each line item should round first, then the sum."],
          calls: [
            call({ call_id: "c1", line: 'ran "pnpm test totals"', command: "pnpm test totals", description: "Run the totals tests", failed: true, detail: { kind: "output", call_line: 2000, result_line: 2400, added: null, removed: null, lines: 6, exit_code: 1 } }),
            call({ call_id: "c2", tool: "Edit", line: "Edit src/pay.ts", file_path: "src/pay.ts", detail: { kind: "diff", call_line: 2800, result_line: 3100, added: 2, removed: 1, lines: null, exit_code: null } }),
            call({
              call_id: "c3",
              tool: "TodoWrite",
              line: "updated the task list",
              plan: {
                items: [
                  { text: "Find where the total is rounded", done: true, doing: false },
                  { text: "Round each line before summing", done: false, doing: true },
                  { text: "Run the totals tests again", done: false, doing: false },
                ],
                hidden: 0,
                explanation: null,
              },
            }),
            call({ call_id: "c4", tool: "Task", line: "ran a subagent", subagent_type: "Explore", description: "Find every place prices are rounded" }),
            call({ call_id: "c5", tool: "mcp__browser__screenshot", line: "took a screenshot", images: [shot(4200, 1280, 800)] }),
          ],
        },
        {
          kind: "text",
          text: "Fixed: each line rounds to cents before the sum.\n\n```ts\nexport function total(items: Item[]): number {\n  // Round each line first, then add.\n  return items.reduce((sum, item) => sum + round(item.price * item.qty), 0);\n}\n```\n\nThe rounding rule is in [the payments guide](https://docs.example.com/payments/rounding), and a reference chart: ![rounding chart](https://cdn.example.com/chart.png)",
        },
      ],
    },
  ];
}
