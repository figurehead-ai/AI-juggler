#!/usr/bin/env python3
"""No script or crate reads another process's environment (D-37, H47).

D-37: never read another process's environment, not in a feature, not in
a test, not in a QA script. A process's environment can hold sign-in
tokens (the Claude app's sessions carry one). Tell processes apart by
their arguments (`ps -o args=`, a lab path or a `--user-data-dir` already
in argv), the names they have open (`lsof -p <pid> -Fn`, paths only), a
process group set at launch, or a marker file the launched process (or
its launcher) writes. H47 (0.5.4) found three QA scripts reading
environments with `ps -E` and `ps eww`; this keeps them out.

Fails, anywhere under scripts/ and crates/ (tests included):

  ps-env      `ps` with its environment flag: `-E` in a dash cluster
              (`ps -E`, `ps -wwE`, `"/bin/ps", "-Eo"`), or `e`/`E` in a
              BSD-style cluster without a dash (`ps e`, `ps eww`,
              `ps auxe`), in a shell line or in a code list or call
              (`["ps", "eww", …]`, `Command::new("ps").arg("-E")`).
              `ps -e` / `-ef` / `-eo` is fine: with a dash, `e` means
              every process (macOS and procps alike).
  proc-environ  `/proc/<anything>/environ`, written out or built
              (`"/proc/" + pid + "/environ"`, `.join("environ")`).
  api-environ   code that asks a process for its environment: sysinfo's
              or psutil's `.environ()`, sysinfo's `with_environ(` (both
              allowed only on a line that says `UpdateKind::Never`, the
              guard that asserts the opposite), and sysinfo's
              `ProcessRefreshKind::everything(` / `System::new_all(`,
              which bring the environment along.
  comment     a comment (`//`, `///`, `//!`, `/* */`, `#`) that names
              `ps -E`, `ps e`/`eww` or `/proc/*/environ` as something to
              run: agents follow comments. Allowed only on a line that
              names the ban itself ("never", "D-37"), as this docstring.
  procargs2   `KERN_PROCARGS2` / `KERN_PROCARGS` (the kernel's copy of
              argv AND the environment), unless the file carries the
              comment `env-read-lint: argv only` and stops at argc (an
              Opus reviewer checks that claim; `ps -o args=` reads it the
              same way).

Usage: scripts/env_read_lint.py [--selftest]
"""
from __future__ import annotations

import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCANNED = ("scripts", "crates")
SKIP_DIRS = {"target", "node_modules", "__pycache__", ".git"}
C_LIKE = {".rs", ".swift", ".js", ".mjs", ".cjs", ".ts", ".tsx", ".c", ".h", ".m"}
PY = {".py"}
SH = {".sh", ".bash", ".zsh"}
ARGV_ONLY = "env-read-lint: argv only"
SELF = Path(__file__).resolve()
# Known hits whose fix is a crate change (the coordinator's call, H47):
# listed on every run, not failed. Remove the line with the fix.
PENDING: dict[str, str] = {}

# macOS and procps `ps` option letters; a BSD-style cluster is made of
# these alone. Those that take a value (`-o pid=`, `-p 12`) end a cluster.
PS_LETTERS = set("AaCcEefGghjLlMmOopTtUuvwXx")
PS_TAKES_VALUE = set("GgOoptUuMN")
# `ps` as a shell word, or as a whole string literal in code.
PS_SHELL = re.compile(r"(?:^|(?<=[\s;|&(`$!{]))(?:/usr)?(?:/bin/)?ps(?=[ \t])")
PS_QUOTED = re.compile(r"""(["'])(?:/usr)?(?:/bin/)?ps\1""")
STRING = re.compile(r""""((?:[^"\\]|\\.)*)"|'((?:[^'\\]|\\.)*)'""")
PROC_ENV = re.compile(r"/proc\b.*\benviron\b|\benviron\b.*/proc\b|join\(\s*[\"']environ[\"']\s*\)")
API = re.compile(r"\.environ\(\)|\bwith_environ\(|ProcessRefreshKind::everything\(|System::new_all\(")
API_GUARD = re.compile(r"\.environ\(\)|\bwith_environ\(")
PROCARGS = re.compile(r"\bKERN_PROCARGS2?\b")
# A comment that names the ban itself, not an instruction to break it.
BAN_NAMED = re.compile(r"\bnever\b|D-37", re.IGNORECASE)
# A file none of the rules could match is not lexed (the scan stays quick).
MAYBE = re.compile(r"\bps\b|environ|KERN_PROCARGS|System::new_all|ProcessRefreshKind::everything")


# ------------------------------------------------------------------ lexing


def views(text: str, family: str) -> tuple[str, str]:
    """(no_comments, code_only): comments blanked in both; string contents
    kept in the first and blanked in the second. Newlines are kept, so
    line numbers hold. `family`: "c" (//, /* */, Rust raw strings), "py"
    or "sh" (# at a word's start; a shell '…' takes no escapes)."""
    keep, code = [], []
    blank = lambda part: re.sub(r"[^\n]", " ", part)
    i, n = 0, len(text)
    word_start = True
    while i < n:
        ch = text[i]
        j = -1
        if (family == "c" and text.startswith("//", i)) or (family != "c" and ch == "#" and word_start):
            j = text.find("\n", i)
            j = n if j < 0 else j
        elif family == "c" and text.startswith("/*", i):
            j = text.find("*/", i + 2)
            j = n if j < 0 else j + 2
        if j >= 0:
            keep.append(blank(text[i:j])); code.append(blank(text[i:j]))
            i = j
            continue
        raw = re.match(r'r(#*)"', text[i:i + 8]) if family == "c" and (i == 0 or not text[i - 1].isalnum()) else None
        if raw:
            close = '"' + raw.group(1)
            start = i + len(raw.group(0))
            j = text.find(close, start)
            j = n if j < 0 else j + len(close)
            keep.append(text[i:j]); code.append(text[i:start] + blank(text[start:j]))
            i, word_start = j, False
            continue
        if ch in "\"'":
            quote = text[i:i + 3] if family == "py" and text.startswith(('"""', "'''"), i) else ch
            if family == "c" and ch == "'" and not re.match(r"'(?:\\.[^']{0,8}|[^'\\])'", text[i:i + 12]):
                keep.append(ch); code.append(ch); i += 1  # a Rust lifetime, not a char
                continue
            escapes = not (family == "sh" and quote == "'")
            j = i + len(quote)
            while j < n and not text.startswith(quote, j):
                j += 2 if escapes and text[j] == "\\" else 1
            j = min(n, j + len(quote))
            keep.append(text[i:j])
            code.append(quote + blank(text[i + len(quote):j]))
            i, word_start = j, False
            continue
        keep.append(ch); code.append(ch)
        word_start = ch in " \t\n;|&("
        i += 1
    return "".join(keep), "".join(code)


# ---------------------------------------------------------------- the rules


def ps_env_flag(words: list[str]) -> str | None:
    """The environment flag among `ps`'s arguments, if any (see ps-env)."""
    expect_value = False
    cluster_ok = True  # a dash-less cluster may come first, or after options
    for word in words:
        if expect_value:
            expect_value, cluster_ok = False, False
            continue
        if word.startswith("--"):
            cluster_ok = False
            continue
        if word.startswith("-") and len(word) > 1:
            for k, letter in enumerate(word[1:]):
                if letter == "E":
                    return word
                if letter in PS_TAKES_VALUE:
                    expect_value = k == len(word) - 2  # its value is the next word
                    break
            cluster_ok = True
            continue
        if cluster_ok and word.isalpha() and set(word) <= PS_LETTERS:
            if "e" in word or "E" in word:
                return word
            expect_value = word[-1] in PS_TAKES_VALUE
            continue
        if word.isalpha():
            return None  # prose, not arguments
        cluster_ok = False
    return None


def shell_words(rest: str) -> list[str]:
    out = []
    for word in rest.split():
        stop = re.search(r"[|;&)`\"'<>]", word)
        if stop:
            if stop.start():
                out.append(word[:stop.start()])
            break
        out.append(word)
    return out


def depths(code: str) -> list[int]:
    """The bracket depth before each character of the code view."""
    out, depth = [], 0
    for ch in code:
        out.append(depth)
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
    return out


def statement_after(keep: str, code: str, depth: list[int], pos: int) -> str:
    """The rest of the statement a `ps` literal at `pos` is in: through
    the bracket around it (a list or a call), and on through a `.method`
    chain; it ends at a `;`, or at a line's end outside any bracket."""
    level, end = depth[pos], pos
    while end < len(code) and end - pos < 1500:
        ch = code[end]
        if ch == ";" and depth[end] <= level:
            break
        if ch in ")]}" and depth[end] - 1 < level:
            after = code[end + 1:end + 200].lstrip()
            if not after.startswith("."):
                end += 1
                break
            level = depth[end] - 1
        if ch == "\n" and depth[end] <= level and level <= 0 and not code[end + 1:end + 200].lstrip().startswith("."):
            break
        end += 1
    return keep[pos:end]


def findings(text: str, family: str) -> list[tuple[int, str, str]]:
    """(line, rule, what) for each read of another process's environment."""
    keep, code = views(text, family)
    keep_lines, code_lines = keep.split("\n"), code.split("\n")
    depth = depths(code) if PS_QUOTED.search(keep) else []
    offset = 0
    out = []
    for no, line in enumerate(keep_lines, 1):
        line_start, offset = offset, offset + len(line) + 1
        for hit in PS_SHELL.finditer(line):
            flag = ps_env_flag(shell_words(line[hit.end():]))
            if flag:
                out.append((no, "ps-env", f"ps {flag}"))
        for hit in PS_QUOTED.finditer(line):
            rest = statement_after(keep, code, depth, line_start + hit.end())
            words = [a or b for a, b in STRING.findall(rest)]
            flag = ps_env_flag(words)
            if flag:
                out.append((no, "ps-env", f"ps {flag}"))
        if PROC_ENV.search(line):
            out.append((no, "proc-environ", "/proc/…/environ"))
    # Comments give instructions too (agents follow them): one naming an
    # environment read as something to run fails, unless the same line
    # names the ban ("never", "D-37").
    said = "".join(t if k == " " and t not in " \n" else ("\n" if t == "\n" else " ") for t, k in zip(text, keep))
    for no, line in enumerate(said.split("\n"), 1):
        if not line.strip() or BAN_NAMED.search(line):
            continue
        for hit in PS_SHELL.finditer(line):
            flag = ps_env_flag(shell_words(line[hit.end():]))
            if flag:
                out.append((no, "comment", f"ps {flag}"))
        if PROC_ENV.search(line):
            out.append((no, "comment", "/proc/…/environ"))
    argv_only = ARGV_ONLY in text
    for no, line in enumerate(code_lines, 1):
        for hit in API.finditer(line):
            if API_GUARD.fullmatch(hit.group(0)) and "UpdateKind::Never" in line:
                continue
            out.append((no, "api-environ", hit.group(0)))
        if PROCARGS.search(line) and not argv_only:
            out.append((no, "procargs2", PROCARGS.search(line).group(0)))
    return sorted(set(out))


def family_of(path: Path) -> str | None:
    if path.suffix in C_LIKE:
        return "c"
    if path.suffix in PY:
        return "py"
    if path.suffix in SH:
        return "sh"
    if not path.suffix:
        try:
            with open(path, "rb") as handle:
                head = handle.read(64)
        except OSError:
            return None
        first = head.split(b"\n")[0]
        if head.startswith(b"#!") and re.search(rb"\bpython3?\b", first):
            return "py"
        if head.startswith(b"#!") and re.search(rb"\b(sh|bash|zsh)\b", first):
            return "sh"
    return None


def scan(root: Path) -> list[str]:
    out = []
    for top in SCANNED:
        for folder, dirs, files in os.walk(root / top):
            dirs[:] = sorted(d for d in dirs if d not in SKIP_DIRS)
            for name in sorted(files):
                path = Path(folder) / name
                family = family_of(path)
                if not family or path.resolve() == SELF:
                    continue
                try:
                    text = path.read_text(encoding="utf-8")
                except (OSError, UnicodeDecodeError):
                    continue
                if not MAYBE.search(text):
                    continue
                for no, rule, what in findings(text, family):
                    out.append(f"{path.relative_to(root)}:{no}: {rule}: {what}")
    return out


def split_pending(found: list[str]) -> tuple[list[str], list[str]]:
    pending = [site for site in found if site.split(":", 1)[0] in PENDING]
    return [site for site in found if site not in pending], pending


# ------------------------------------------------------------------ selftest


def selftest() -> int:
    bad = [
        ("sh", "out=$(ps -E -o command= -p $pid)", "ps-env"),
        ("sh", "ps eww -axo pid=,command= | grep -F x", "ps-env"),
        ("sh", "ps e -p 1", "ps-env"),
        ("sh", "ps auxe | head", "ps-env"),
        ("sh", "/bin/ps -wwE -o command= -p 1", "ps-env"),
        ("py", "x = subprocess.run(['/bin/ps', '-wwE', '-o', 'command=', '-p', str(pid)])", "ps-env"),
        ("py", 'command = subprocess.run(["ps", "eww", "-o", "command=", "-p", pid]).stdout', "ps-env"),
        ("py", 'run(\n    [\n        "/bin/ps",\n        "-Eo", "command=",\n    ]\n)', "ps-env"),
        ("c", 'let out = Command::new("/bin/ps")\n    .args(["-E", "-o", "command="])\n    .output();', "ps-env"),
        ("c", 'Command::new("ps").arg("eww").arg("-p").arg(pid.to_string());', "ps-env"),
        ("sh", "cat /proc/$pid/environ", "proc-environ"),
        ("py", "open(f'/proc/{pid}/environ').read()", "proc-environ"),
        ("py", "path = '/proc/' + str(pid) + '/environ'", "proc-environ"),
        ("c", 'let p = Path::new("/proc").join(pid.to_string()).join("environ");', "proc-environ"),
        ("c", 'std::fs::read(format!("/proc/{pid}/environ"))', "proc-environ"),
        ("c", "let env = process.environ();", "api-environ"),
        ("py", "env = psutil.Process(pid).environ()", "api-environ"),
        ("c", "ProcessRefreshKind::nothing().with_environ(UpdateKind::Always)", "api-environ"),
        ("c", "let sys = System::new_all();", "api-environ"),
        ("c", "let mut mib = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];", "procargs2"),
        ("c", "mib = [CTL_KERN, KERN_PROCARGS2, pid]", "procargs2"),
        ("c", "//! Start it in the lab and check every process of it by `ps -E`.", "comment"),
        ("c", "/// Read its hooks with ps eww -o command= -p <pid>.", "comment"),
        ("c", "let x = 1; // the tag: ps e -p $pid", "comment"),
        ("sh", "# to check: cat /proc/$pid/environ", "comment"),
        ("py", "# its home, from `ps -wwE -o command=`", "comment"),
    ]
    good = [
        ("sh", "ps -e -o pid=,comm=", None),
        ("sh", "ps -ef | grep x", None),
        ("sh", "ps -eo pid,args", None),
        ("sh", "ps -axo pid=,ppid=,pgid=,command=", None),
        ("sh", "ps -ww -o args= -p 1", None),
        ("sh", "ps aux | head", None),
        ("sh", "ps -o pid=,pgid= -p \"$pid\"", None),
        ("sh", "ps -axo comm= | grep -q 'AI Juggler.app/Contents/MacOS/'", None),
        ("py", "['/bin/ps', '-axww', '-o', 'pid=,ppid=,pgid=,command=']", None),
        ("py", "['/bin/ps', '-o', 'pid=,user=,command=', '-p', '12']", None),
        ("sh", "# never run ps -E (D-37)", None),
        ("c", "// D-37: no ps -E and no /proc/<pid>/environ here", None),
        ("c", "/// Its folder in its arguments (`ps -o args=`) or open files (`lsof -p <pid> -Fn`)", None),
        ("py", "say('samples ps and lsof while it runs, then the tree')", None),
        ("py", "env = dict(os.environ)\nhome = os.environ.get('HOME')", None),
        ("c", "// sysinfo's .environ() is never asked for; KERN_PROCARGS2 neither", None),
        ("c", 'const READS: [&str; 2] = [".environ()", "KERN_PROCARGS2"];', None),
        ("c", "assert_eq!(kind.environ(), UpdateKind::Never);", None),
        ("c", 'Command::new("/bin/ps").args(["-axo", "pid=,command="]).output().expect("ps ran");', None),
        ("c", "let lifetime: &'a str = \"ps -E\";", None),
        ("c", "// env-read-lint: argv only (stops at argc)\nmib = [CTL_KERN, KERN_PROCARGS2, pid]", None),
        ("sh", "see the ps(1) page", None),
    ]
    failed = []
    for family, text, rule in bad:
        rules = {r for _, r, _ in findings(text, family)}
        if rule not in rules:
            failed.append(f"missed ({rule}): {text!r} -> {sorted(rules)}")
    for family, text, _ in good:
        found = findings(text, family)
        if found:
            failed.append(f"flagged: {text!r} -> {found}")
    for line in failed:
        print(f"FAIL: {line}")
    print(f"env_read_lint selftest: {'ok' if not failed else f'{len(failed)} failed'} ({len(bad)} bad, {len(good)} good samples)")
    return 0 if not failed else 1


def main() -> int:
    if "--selftest" in sys.argv:
        return selftest()
    found, pending = split_pending(scan(ROOT))
    for site in pending:
        print(f"pending, not failed: {site} ({PENDING[site.split(':', 1)[0]]})")
    for site in found:
        print(f"{site} (D-37: never read another process's environment; use its arguments, its open files or a marker)")
    if not found:
        print(f"env_read_lint: no process environment read in scripts/ or crates/ ({len(pending)} pending)")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
