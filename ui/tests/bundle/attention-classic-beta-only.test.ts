// @vitest-environment node
/**
 * D-117 (AJ-E3601 R5, AJ-E3617): the 0.5 beta's hidden classic look was
 * removed before 0.5 goes Stable, and one calm look is all there is. This
 * keeps it gone: its files, its localStorage key and the root attribute it
 * set never come back into the window's source.
 */
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, it } from "vitest";

const root = (path: string) => fileURLToPath(new URL(`../../../${path}`, import.meta.url));
const FLAG_FILES = ["ui/src/lib/attention-classic.ts", "ui/src/attention-classic.css"];
// What the flag read and set: `localStorage["aij.attention"]` and
// `<html data-attention="classic">`.
const TRACES = [/aij\.attention(?![-\w])/, /data-attention(?![-\w])/, /dataset\.attention(?![-\w])/];

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return sources(path);
    return /\.(tsx?|css)$/.test(name) ? [path] : [];
  });
}

it("the classic look is gone, its files and every trace of the flag", () => {
  expect(FLAG_FILES.filter((path) => existsSync(root(path))), "remove the classic flag's files (AJ-E3617)").toEqual([]);
  const src = root("ui/src");
  const traces = sources(src).flatMap((path) => {
    const text = readFileSync(path, "utf8");
    return TRACES.filter((trace) => trace.test(text)).map((trace) => `${path.slice(src.length + 1)}: ${trace.source}`);
  });
  expect(traces, "one calm look (D-117): no classic flag in the window's source").toEqual([]);
});
