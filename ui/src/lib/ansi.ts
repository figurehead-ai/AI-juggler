/**
 * AJ-E3401 — a command's output with its colours, as runs of text and a
 * class each: a small hand-written SGR reader (no HTML is ever made from
 * the output, so nothing in it can run or style the page). Colours map to
 * the app's calm tones; every other escape sequence is dropped.
 */

export type AnsiRun = { text: string; className: string };

const COLOUR: Record<number, string> = {
  31: "text-danger",
  32: "text-success",
  33: "text-warning",
  34: "text-accent-hi",
  35: "text-accent-hi",
  36: "text-accent-hi",
  91: "text-danger",
  92: "text-success",
  93: "text-warning",
  94: "text-accent-hi",
  95: "text-accent-hi",
  96: "text-accent-hi",
};

// CSI sequences (ESC [ … final byte) and OSC sequences (ESC ] … BEL/ST).
// eslint-disable-next-line no-control-regex
const ESCAPE = /\u001b\[([0-9;?]*)([@-~])|\u001b\][^\u0007\u001b]*(?:\u0007|\u001b\\)|\u001b[@-Z\\-_]/g;

/** `text`'s runs, each with the class its SGR codes set. */
export function ansiRuns(text: string): AnsiRun[] {
  const runs: AnsiRun[] = [];
  let colour = "";
  let bold = false;
  let dim = false;
  let last = 0;
  const push = (piece: string) => {
    if (!piece) return;
    const className = [colour, bold ? "font-semibold" : "", dim && !colour ? "text-muted" : ""].filter(Boolean).join(" ");
    const prev = runs[runs.length - 1];
    if (prev && prev.className === className) prev.text += piece;
    else runs.push({ text: piece, className });
  };
  for (const match of text.matchAll(ESCAPE)) {
    const at = match.index ?? 0;
    push(text.slice(last, at));
    last = at + match[0].length;
    if (match[2] !== "m") continue;
    const codes = (match[1] ?? "").split(";").map((code) => (code === "" ? 0 : Number(code)));
    for (let index = 0; index < codes.length; index += 1) {
      const code = codes[index]!;
      if (code === 0) {
        colour = "";
        bold = false;
        dim = false;
      } else if (code === 1) bold = true;
      else if (code === 2) dim = true;
      else if (code === 22) {
        bold = false;
        dim = false;
      } else if (code === 39) colour = "";
      else if (COLOUR[code]) colour = COLOUR[code]!;
      else if (code === 38 || code === 48) {
        // 256-colour and true-colour forms: their arguments are skipped.
        index += codes[index + 1] === 5 ? 2 : 4;
      }
    }
  }
  push(text.slice(last));
  return runs;
}
