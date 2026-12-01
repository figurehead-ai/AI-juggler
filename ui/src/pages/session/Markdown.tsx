/**
 * AJ-E2108 — an agent's words as its own app shows them: headings, lists,
 * quotes, tables, inline code, fenced code in monospace, bold and italic.
 * Built as React elements from the text (never HTML from it, so nothing
 * in a transcript can run or style the page). AJ-E3401: a link (and a
 * bare web address) opens only after a confirmation that shows its whole
 * address (`LinkConfirm`); a picture on the web is a link, never loaded; a
 * code block has its language and Copy, its colours loaded once it scrolls
 * into view (`lib/highlight`, imported on demand).
 */
import { Fragment, type JSX, type ReactNode, memo, useEffect, useMemo, useRef, useState } from "react";
import { showToast } from "../../components/Toast";
import type { Token } from "../../lib/highlight";
import { hostOf, LinkText } from "./LinkConfirm";

type Block =
  | { kind: "code"; lang: string; text: string }
  | { kind: "heading"; level: number; text: string }
  | { kind: "list"; ordered: boolean; start: number; items: string[] }
  | { kind: "quote"; text: string }
  | { kind: "table"; head: string[]; rows: string[][] }
  | { kind: "rule" }
  | { kind: "para"; text: string };

const FENCE = /^\s*(```|~~~)\s*([\w+-]*)\s*$/;
const HEADING = /^(#{1,6})\s+(.*)$/;
const BULLET = /^\s*[-*+]\s+(.*)$/;
const NUMBERED = /^\s*(\d+)[.)]\s+(.*)$/;
const RULE = /^\s*([-*_])(\s*\1){2,}\s*$/;
const TABLE_SEP = /^\s*\|?\s*:?-{2,}:?\s*(\|\s*:?-{2,}:?\s*)*\|?\s*$/;

function cells(line: string): string[] {
  return line
    .trim()
    .replace(/^\|/, "")
    .replace(/\|$/, "")
    .split("|")
    .map((cell) => cell.trim());
}

/** The text's blocks, in order. */
export function blocksOf(text: string): Block[] {
  const lines = text.replace(/\r\n?/g, "\n").split("\n");
  const blocks: Block[] = [];
  let index = 0;
  while (index < lines.length) {
    const line = lines[index]!;
    const fence = FENCE.exec(line);
    if (fence) {
      const close = fence[1]!;
      const body: string[] = [];
      index += 1;
      while (index < lines.length && !lines[index]!.trim().startsWith(close)) {
        body.push(lines[index]!);
        index += 1;
      }
      index += 1; // the closing fence (or the end: an unclosed block)
      blocks.push({ kind: "code", lang: fence[2] ?? "", text: body.join("\n") });
      continue;
    }
    if (line.trim() === "") {
      index += 1;
      continue;
    }
    const heading = HEADING.exec(line);
    if (heading) {
      blocks.push({ kind: "heading", level: heading[1]!.length, text: heading[2]!.trim() });
      index += 1;
      continue;
    }
    if (RULE.test(line)) {
      blocks.push({ kind: "rule" });
      index += 1;
      continue;
    }
    if (line.includes("|") && index + 1 < lines.length && TABLE_SEP.test(lines[index + 1]!)) {
      const head = cells(line);
      const rows: string[][] = [];
      index += 2;
      while (index < lines.length && lines[index]!.includes("|") && lines[index]!.trim() !== "") {
        rows.push(cells(lines[index]!));
        index += 1;
      }
      blocks.push({ kind: "table", head, rows });
      continue;
    }
    if (line.trimStart().startsWith(">")) {
      const body: string[] = [];
      while (index < lines.length && lines[index]!.trimStart().startsWith(">")) {
        body.push(lines[index]!.trimStart().replace(/^>\s?/, ""));
        index += 1;
      }
      blocks.push({ kind: "quote", text: body.join("\n") });
      continue;
    }
    const bullet = BULLET.exec(line);
    const numbered = NUMBERED.exec(line);
    if (bullet || numbered) {
      const ordered = !bullet;
      const items: string[] = [];
      const start = numbered ? Number(numbered[1]) : 1;
      while (index < lines.length) {
        const current = lines[index]!;
        const item = ordered ? NUMBERED.exec(current) : BULLET.exec(current);
        if (item) {
          items.push((ordered ? item[2] : item[1])!.trim());
        } else if (current.trim() !== "" && /^\s{2,}\S/.test(current) && items.length > 0) {
          // A wrapped line of the item above.
          items[items.length - 1] += ` ${current.trim()}`;
        } else {
          break;
        }
        index += 1;
      }
      blocks.push({ kind: "list", ordered, start, items });
      continue;
    }
    const body: string[] = [];
    while (
      index < lines.length &&
      lines[index]!.trim() !== "" &&
      !FENCE.test(lines[index]!) &&
      !HEADING.test(lines[index]!) &&
      !BULLET.test(lines[index]!) &&
      !NUMBERED.test(lines[index]!) &&
      !lines[index]!.trimStart().startsWith(">")
    ) {
      body.push(lines[index]!);
      index += 1;
    }
    blocks.push({ kind: "para", text: body.join("\n") });
  }
  return blocks;
}

const INLINE = /(`[^`\n]+`)|(\*\*[^*\n]+\*\*|__[^_\n]+__)|(\*[^*\s][^*\n]*\*|_[^_\s][^_\n]*_)|(!?\[[^\]\n]*\]\([^)\s]+\))|(https?:\/\/[^\s<>()`]*[^\s<>()`.,;:!?'"*_])/g;

/** Inline marks: `code`, **bold**, *italic*, [a link](opened after a
 * confirmation), ![a picture](a link, never loaded), a bare address. */
export function inline(text: string, keyBase = "i"): ReactNode[] {
  const out: ReactNode[] = [];
  let last = 0;
  let n = 0;
  for (const match of text.matchAll(INLINE)) {
    const at = match.index ?? 0;
    if (at > last) out.push(text.slice(last, at));
    const [whole, code, bold, italic, link, bare] = match;
    const key = `${keyBase}-${n++}`;
    if (code) {
      out.push(
        <code key={key} className="rounded-md border border-frame bg-surface-2 px-1.5 py-px font-mono text-[0.86em] text-ink">
          {code.slice(1, -1)}
        </code>,
      );
    } else if (bold) {
      out.push(
        <strong key={key} className="font-semibold text-ink">
          {inline(bold.slice(2, -2), key)}
        </strong>,
      );
    } else if (italic) {
      out.push(<em key={key}>{inline(italic.slice(1, -1), key)}</em>);
    } else if (link) {
      const picture = link.startsWith("!");
      const words = link.slice(picture ? 2 : 1, link.indexOf("]("));
      const href = link.slice(link.indexOf("](") + 2, -1);
      out.push(
        picture ? (
          <LinkText key={key} href={href} testId="md-image-link">
            {`Image${words ? `: ${words}` : ""} on ${hostOf(href)}`}
          </LinkText>
        ) : (
          <LinkText key={key} href={href}>
            {inline(words, key)}
          </LinkText>
        ),
      );
    } else if (bare) {
      out.push(
        <LinkText key={key} href={bare}>
          {bare}
        </LinkText>,
      );
    } else {
      out.push(whole);
    }
    last = at + whole.length;
  }
  if (last < text.length) out.push(text.slice(last));
  return out;
}

/** Lines kept as written inside a paragraph. */
function withBreaks(text: string, key: string): ReactNode[] {
  return text.split("\n").flatMap((line, index) => (index === 0 ? inline(line, `${key}-${index}`) : [<br key={`${key}-br-${index}`} />, ...inline(line, `${key}-${index}`)]));
}

/** 0.3.5: memoized (a conversation re-renders as it grows; text that
 * didn't change isn't parsed again). */
export const Markdown = memo(function Markdown({ text }: { text: string }): JSX.Element {
  const blocks = useMemo(() => blocksOf(text), [text]);
  return (
    <div className="flex min-w-0 flex-col gap-3 text-body leading-[1.6] text-ink" data-testid="md" data-find>
      {blocks.map((block, index) => {
        const key = `b${index}`;
        switch (block.kind) {
          case "code":
            return <CodeBlock key={key} lang={block.lang} text={block.text} />;
          case "heading":
            return (
              <p key={key} className={"font-semibold text-ink " + (block.level <= 2 ? "text-[16px]" : "text-section")}>
                {inline(block.text, key)}
              </p>
            );
          case "list": {
            const items = block.items.map((item, i) => (
              <li key={`${key}-${i}`} className="pl-1">
                {inline(item, `${key}-${i}`)}
              </li>
            ));
            return block.ordered ? (
              <ol key={key} start={block.start} className="flex list-decimal flex-col gap-1 pl-6 marker:text-muted">
                {items}
              </ol>
            ) : (
              <ul key={key} className="flex list-disc flex-col gap-1 pl-6 marker:text-muted">
                {items}
              </ul>
            );
          }
          case "quote":
            return (
              <blockquote key={key} className="rounded-lg bg-surface-2 px-3.5 py-2 text-ink/85">
                {withBreaks(block.text, key)}
              </blockquote>
            );
          case "table":
            return (
              <div key={key} className="min-w-0 overflow-x-auto rounded-xl border border-hairline" tabIndex={0} role="region" aria-label="Table">
                <table className="w-full border-collapse text-meta tabular-nums">
                  <thead className="bg-surface-2 text-left">
                    <tr>
                      {block.head.map((cell, i) => (
                        <th key={i} scope="col" className="px-3 py-1.5 font-semibold text-ink">
                          {inline(cell, `${key}-h${i}`)}
                        </th>
                      ))}
                    </tr>
                  </thead>
                  <tbody>
                    {block.rows.map((row, r) => (
                      <tr key={r} className="border-t border-hairline">
                        {row.map((cell, i) => (
                          <td key={i} className="px-3 py-1.5 text-ink">
                            {inline(cell, `${key}-${r}-${i}`)}
                          </td>
                        ))}
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            );
          case "rule":
            return <hr key={key} className="border-hairline" />;
          case "para":
            return (
              <p key={key} className="break-words">
                {withBreaks(block.text, key)}
              </p>
            );
        }
        return <Fragment key={key} />;
      })}
    </div>
  );
});

/** The tokens of a block once it is in view (its colours loaded then). */
function useHighlight(node: HTMLElement | null, text: string, lang: string): Token[] | null {
  const [made, setMade] = useState<{ text: string; lang: string; tokens: Token[] } | null>(null);
  useEffect(() => {
    if (!node || !lang) return undefined;
    let live = true;
    const colour = () => {
      void import("../../lib/highlight").then(({ highlight }) => {
        if (live) setMade({ text, lang, tokens: highlight(text, lang) });
      });
    };
    if (typeof IntersectionObserver === "undefined") {
      colour();
      return () => {
        live = false;
      };
    }
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) {
        observer.disconnect();
        colour();
      }
    });
    observer.observe(node);
    return () => {
      live = false;
      observer.disconnect();
    };
  }, [node, text, lang]);
  // Tokens of other words (the block grew) aren't drawn.
  return made && made.text === text && made.lang === lang ? made.tokens : null;
}

/** The colours each token kind is drawn with (as `lib/highlight`'s
 * TOKEN_CLASS, kept here so the page needn't load it to draw). */
const TOKEN: Record<Token["kind"], string> = {
  keyword: "text-accent-hi",
  string: "text-success",
  comment: "italic text-muted",
  number: "text-warning",
  plain: "",
};

/** A fenced code block: its language (or "Code"), Copy, and its colours
 * once it scrolls into view. */
const CodeBlock = memo(function CodeBlock({ lang, text }: { lang: string; text: string }): JSX.Element {
  const [node, setNode] = useState<HTMLElement | null>(null);
  const tokens = useHighlight(node, text, lang);
  const [copied, setCopied] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  useEffect(() => () => {
    if (timer.current) clearTimeout(timer.current);
  }, []);
  const copy = () => {
    navigator.clipboard.writeText(text).then(
      () => {
        setCopied(true);
        if (timer.current) clearTimeout(timer.current);
        timer.current = setTimeout(() => setCopied(false), 1500);
      },
      () => showToast({ id: "copied", message: "Couldn't copy the code" }),
    );
  };
  return (
    <figure ref={setNode} className="min-w-0 overflow-hidden rounded-xl border border-frame bg-surface-2" data-testid="md-code" data-highlighted={tokens ? "true" : undefined}>
      <figcaption className="flex items-center justify-between gap-2 border-b border-hairline py-1 pl-3.5 pr-1.5" data-find-skip>
        <span className="font-mono text-label text-muted" data-testid="md-code-lang">
          {lang || "Code"}
        </span>
        <button type="button" onClick={copy} className="rounded-md px-2 py-0.5 text-label font-medium text-muted outline-none transition-colors hover:bg-surface-3 hover:text-ink focus-visible:ring-1 focus-visible:ring-accent/60" data-testid="md-code-copy" aria-label={copied ? "Copied" : "Copy the code"}>
          {copied ? "Copied" : "Copy"}
        </button>
      </figcaption>
      <pre className="whitespace-pre-wrap px-3.5 py-3 font-mono text-meta leading-[1.55] text-ink [overflow-wrap:anywhere]">
        <code>
          {tokens
            ? tokens.map((token, index) =>
                TOKEN[token.kind] ? (
                  <span key={index} className={TOKEN[token.kind]}>
                    {token.text}
                  </span>
                ) : (
                  token.text
                ),
              )
            : text}
        </code>
      </pre>
    </figure>
  );
});

/** Plain words from markdown: marks taken off (the asks card's question). */
export function plainWords(text: string): string {
  return text
    .replace(/```[\s\S]*?```/g, " ")
    .replace(/`([^`]+)`/g, "$1")
    .replace(/\*\*([^*]+)\*\*|__([^_]+)__/g, "$1$2")
    .replace(/(^|\s)[*_]([^*_\n]+)[*_]/g, "$1$2")
    .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
    .replace(/^#{1,6}\s+/gm, "")
    .replace(/^\s*[-*+]\s+/gm, "")
    .replace(/[ \t]+/g, " ")
    .trim();
}
