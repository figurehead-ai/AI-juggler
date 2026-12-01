/**
 * AJ-E3401 — code colours for a conversation's code blocks: a small
 * hand-written tokenizer (no dependency, E23), loaded on demand
 * (`import("./highlight")`) only once a block scrolls into view (the
 * lazy-load rule). It reads keywords, strings, comments and numbers for
 * the languages agents write most; anything else stays plain. Its output
 * is runs of text with a kind each, drawn as React elements (never HTML).
 */

type TokenKind = "keyword" | "string" | "comment" | "number" | "plain";
export type Token = { text: string; kind: TokenKind };

/** Past this a block stays plain (a pasted log is not worth colouring). */
const HIGHLIGHT_MAX = 20_000;

type Grammar = { keywords: Set<string>; line: string[]; block?: [string, string]; strings: string[] };

const words = (list: string): Set<string> => new Set(list.split(/\s+/).filter(Boolean));

const C_LIKE_STRINGS = ['"', "'"];

const JS = words(
  "const let var function return if else for while do break continue switch case default new delete typeof instanceof in of class extends super this import export from as async await yield try catch finally throw null undefined true false void type interface enum implements private public protected readonly static declare namespace keyof satisfies",
);
const RUST = words(
  "fn let mut pub crate mod use struct enum impl trait for in if else match loop while return break continue self Self super where as const static unsafe async await move ref dyn type true false Some None Ok Err",
);
const PYTHON = words(
  "def class return if elif else for while in not and or is import from as with try except finally raise pass break continue lambda yield global nonlocal assert del True False None async await self",
);
const SHELL = words("if then else elif fi for while do done case esac in function return export local echo cd set unset source exit true false");
const GO = words("func package import var const type struct interface map chan go defer return if else for range switch case default break continue select nil true false");
const C = words(
  "int char float double void long short unsigned signed bool struct class enum union return if else for while do switch case default break continue new delete public private protected static const virtual override template typename namespace using true false null nullptr this import package final let var val fun func",
);
const SQL = words(
  "select from where and or not insert into values update set delete create table index drop alter join left right inner outer on group by order having limit offset as distinct null is in like between union all primary key foreign references",
);
const CSS = words("important media import keyframes from to");
const DATA = words("true false null yes no on off");

const GRAMMARS: Record<string, Grammar> = {
  js: { keywords: JS, line: ["//"], block: ["/*", "*/"], strings: [...C_LIKE_STRINGS, "`"] },
  rust: { keywords: RUST, line: ["//"], block: ["/*", "*/"], strings: ['"'] },
  python: { keywords: PYTHON, line: ["#"], strings: C_LIKE_STRINGS },
  shell: { keywords: SHELL, line: ["#"], strings: C_LIKE_STRINGS },
  go: { keywords: GO, line: ["//"], block: ["/*", "*/"], strings: [...C_LIKE_STRINGS, "`"] },
  c: { keywords: C, line: ["//"], block: ["/*", "*/"], strings: C_LIKE_STRINGS },
  sql: { keywords: SQL, line: ["--"], block: ["/*", "*/"], strings: C_LIKE_STRINGS },
  css: { keywords: CSS, line: [], block: ["/*", "*/"], strings: C_LIKE_STRINGS },
  data: { keywords: DATA, line: ["#"], strings: C_LIKE_STRINGS },
};

const ALIASES: Record<string, string> = {
  js: "js", javascript: "js", jsx: "js", ts: "js", typescript: "js", tsx: "js", mjs: "js", cjs: "js", json: "data", jsonc: "js",
  rs: "rust", rust: "rust",
  py: "python", python: "python",
  sh: "shell", bash: "shell", zsh: "shell", shell: "shell", console: "shell",
  go: "go", golang: "go",
  c: "c", h: "c", cpp: "c", "c++": "c", cc: "c", cs: "c", csharp: "c", java: "c", kotlin: "c", kt: "c", swift: "c", scala: "c",
  sql: "sql", css: "css", scss: "css", yaml: "data", yml: "data", toml: "data",
};

/** The grammar a fence's language names, when there is one. */
function grammarOf(lang: string): string | null {
  return ALIASES[lang.trim().toLowerCase()] ?? null;
}

const WORD = /[A-Za-z_$][\w$]*/y;
const NUMBER = /(?:0x[\da-fA-F_]+|\d[\d_]*(?:\.\d+)?(?:[eE][+-]?\d+)?)/y;

/** `code` as tokens in `lang`; one plain token when the language isn't
 * known or the block is too long. */
export function highlight(code: string, lang: string): Token[] {
  const name = grammarOf(lang);
  const grammar = name ? GRAMMARS[name] : undefined;
  if (!grammar || code.length > HIGHLIGHT_MAX) return [{ text: code, kind: "plain" }];
  const out: Token[] = [];
  const push = (text: string, kind: TokenKind) => {
    if (!text) return;
    const prev = out[out.length - 1];
    if (prev && prev.kind === kind) prev.text += text;
    else out.push({ text, kind });
  };
  let at = 0;
  while (at < code.length) {
    const rest = code.startsWith.bind(code);
    const line = grammar.line.find((mark) => rest(mark, at));
    if (line) {
      const end = code.indexOf("\n", at);
      const stop = end < 0 ? code.length : end;
      push(code.slice(at, stop), "comment");
      at = stop;
      continue;
    }
    if (grammar.block && rest(grammar.block[0], at)) {
      const end = code.indexOf(grammar.block[1], at + grammar.block[0].length);
      const stop = end < 0 ? code.length : end + grammar.block[1].length;
      push(code.slice(at, stop), "comment");
      at = stop;
      continue;
    }
    const quote = grammar.strings.find((mark) => rest(mark, at));
    if (quote) {
      let end = at + 1;
      while (end < code.length && code[end] !== quote) {
        if (code[end] === "\\") end += 1;
        else if (code[end] === "\n" && quote !== "`") break;
        end += 1;
      }
      const stop = Math.min(code.length, end + 1);
      push(code.slice(at, stop), "string");
      at = stop;
      continue;
    }
    WORD.lastIndex = at;
    const word = WORD.exec(code);
    if (word) {
      push(word[0], grammar.keywords.has(name === "sql" ? word[0].toLowerCase() : word[0]) ? "keyword" : "plain");
      at += word[0].length;
      continue;
    }
    NUMBER.lastIndex = at;
    const number = NUMBER.exec(code);
    if (number && !/[\w$]/.test(code[at - 1] ?? "")) {
      push(number[0], "number");
      at += number[0].length;
      continue;
    }
    push(code[at]!, "plain");
    at += 1;
  }
  return out;
}
