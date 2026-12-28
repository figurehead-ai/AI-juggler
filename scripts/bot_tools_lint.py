#!/usr/bin/env python3
"""AJ-E3836 (ADR-0040 §3.1, D-162): Bot's tools and agent loop are read-only.

Read-only three times over: by type (a tool's `ToolCx` holds the `Reads`
trait, no app state), by test (the database stays byte-identical), and by
this lint. In Bot's tools (`features/ai/tools/`, `features/bot/tools/`)
and the agent loop (`features/bot/agent/`), outside test code and
comments, it fails:

- a `crate::` path that isn't on the read allowlist below (the tools'
  trait, the engine seam's types, Bot's records, checks and words, the
  feed's wire types, the secret scan);
- a word that reaches what writes: `AppState`, `.storage`, `.lock(`,
  `Writers`, `execute(`, `INSERT `, `UPDATE `, `DELETE `, `commands::`,
  `std::fs::write`, `std::process`, `Command::new`.

`features/bot/tools/app_reads.rs` is the one file that holds the app's
state (its `Reads` hands out owned snapshots); it may name `crate::state`,
`crate::paging`, the feed's page reader and lock the store to list pools,
and nothing that writes.

Usage: bot_tools_lint.py [--selftest]
"""
from __future__ import annotations

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(Path(__file__).resolve().parent))
import rust_tests  # noqa: E402  (one test-code finder for every lint, D-94)

APP = "crates/juggler-app/src/"
HOMES = (
    APP + "features/ai/tools/",
    APP + "features/bot/tools/",
    APP + "features/bot/agent/",
)
READER = APP + "features/bot/tools/app_reads.rs"
EXEMPT_SUFFIXES = ("/tests.rs", "_tests.rs")

ALLOWED = (
    # 0.5.7 (D-184, must 24): what the spend lines said, read back from
    # the step's own context by the answer check (a pure parser).
    "crate::features::bot::cost::usage_said",
    # 0.5.7 (D-184, the bank's rosa 2 and 3): the labels the smart
    # context gives Bot's own facts, read back by the loop (constants).
    "crate::features::bot::about::LABELS",
    # 0.5.7 (D-184, the bank3 ablation): what a topic line's label ends
    # with, read back by the loop beside LABELS (a constant).
    "crate::features::bot::about::OWN_WORDS",
    "crate::features::ai::tools",
    "crate::features::ai::engine",
    "crate::features::ai::context",
    "crate::features::flags::Flag",
    "crate::features::ai::run::AiFailure",
    "crate::features::ai::run::Generated",
    "crate::features::ai::run::AiCount",
    "crate::features::ai::run::estimate",
    "crate::features::ai::broker::Lane",
    "crate::features::ai::broker::BG_OUTPUT_MAX",
    "crate::features::ai::dto::AiJob",
    "crate::features::ai::memory::RedactionSecrets",
    "crate::features::bot::dto",
    "crate::features::bot::world",
    "crate::features::bot::lookup",
    "crate::features::bot::question",
    "crate::features::bot::environment",
    "crate::features::bot::usage",
    # 0.5.5 J16, J21: the count and the kind registry, pure reads.
    "crate::features::bot::count",
    "crate::features::ai::kinds",
    "crate::features::bot::clean",
    "crate::features::bot::guard",
    "crate::features::bot::check",
    # 0.5.7: the answer check's act rules (`claimed_act`, `not_yet`), pure
    # text reads like `check`.
    "crate::features::bot::acting",
    "crate::features::bot::claims",
    "crate::features::bot::clause",
    # 0.5.10: a clause said twice left out of an answer, pure text like
    # `clause`.
    "crate::features::bot::repeats",
    "crate::features::bot::written",
    "crate::features::bot::general",
    "crate::features::bot::model",
    "crate::features::bot::tools",
    # The report card's sentence to the user: words from its labels, no read.
    "crate::features::bot::report_card::said",
    "crate::features::bot::agent",
    "crate::features::feed::dto",
    # ADR-0042 §6.2: the report preferences' closed sets and their pure
    # field check, for `draft_report_prefs` (it writes nothing).
    "crate::features::reports::prefs::ReportPrefChange",
    "crate::features::reports::prefs::ReportSubject",
    "crate::features::reports::prefs::SLOTS",
    "crate::features::reports::prefs::EMPHASIS",
    "crate::features::reports::prefs::check",
    # 0.5.5 J22's follow-up: `status_read`'s closed list of areas.
    "crate::features::bot::status::AREAS",
    # 0.5.6: `forget`'s rule of which memories are the user's (a key test).
    "crate::features::bot::memory::forgettable",
    # 0.5.6: the fact a "keep in mind …" keeps, in Bot's words (pure).
    "crate::features::bot::memory::fact_of",
    "crate::features::bot::memory::asks_to_keep",
    # 0.5.11: `remember`'s typed kind of memory (a plain enum, no read).
    "crate::features::bot::memory::Slot",
    # 0.5.11: the labels a told memory's kind is also found by ("name",
    # "namen", "sprache"), for `forget`'s German asks (constant data).
    "crate::features::bot::memory::labels_of",
    # 0.5.11: whether the user's message asks Bot not to forget something,
    # for `forget`'s refusal when nothing matches (pure text).
    "crate::features::bot::search::asks_not_to_forget",
    # 0.5.6: the smart context's seeding: a section's label against the
    # question's words and where the user is (pure, no read).
    "crate::features::bot::seed",
    # 0.5.7: the conversation's thread a question carries in (plain data,
    # built before the loop from the kept turns and the world).
    "crate::features::bot::talked::Thread",
    # 0.5.7: the question's meaning against the smart context's sections
    # (the engine's embeddings on this Mac; no record read or written) and
    # the answer-ready facts' sections and lines (pure, from read data).
    "crate::features::bot::meaning",
    "crate::features::bot::ready",
    # 0.5.7 (P3): the app's actions as data (a fixed table, held to the
    # UI's registry by tests), ranked against the question (pure).
    "crate::features::bot::abilities",
    # D-186: the reasoning questions' mode and lines (pure text).
    "crate::features::ai::world::questions",
    # 0.5.6: a text's plain words (pure), shared with the review lines.
    "crate::features::review::lines::plain_words",
    # 0.5.7 (class E, must 27): whether a reply is in German (pure words).
    "crate::features::bot::reply_lang::in_german",
    "crate::features::bot::reply_lang::unquoted",
    # 0.5.9 (AJ-E3873): the user's card heading (a constant) and the fact
    # a name is kept as (pure text). `remember` and `forget` only draft:
    # the turn applies the draft to Bot's own memory store after the run
    # (`run_turn::kept_memory`), Bot's one write, held by the guardrails
    # test `bot_memory_is_bots_one_write_and_only_to_its_own_store`.
    "crate::features::bot::user_card::HEADING",
    "crate::features::bot::memory::name_fact",
    # 0.5.9 (the coordinator's ruling: no word lists for a language):
    # `remember`'s structured `reply_language` checked as a BCP-47 tag,
    # and the fact it is kept as, by the language's name (pure text). Only
    # drafted; applied by `run_turn::kept_memory` like the name.
    "crate::features::bot::memory::lang_tag",
    "crate::features::bot::memory::lang_fact",
    "crate::features::bot::memory::lang_name",
    # 0.5.9 (AJ-E3872): the world model's feature nodes, what changed
    # lately and the facets of a record's line, as sections (constants)
    # ranked like every section, a node's area and its line (pure text);
    # their facts are read through `status_read` (`app_reads`).
    "crate::features::bot::features::FEATURES",
    "crate::features::bot::features::Feature",
    "crate::features::bot::features::RECENT",
    "crate::features::bot::features::sections",
    "crate::features::bot::features::area",
    "crate::features::bot::features::node_line",
    # 0.5.10 (AJ-E3872): string tests on a world line, no read or write.
    "crate::features::bot::features::is_node_line",
    # 0.5.11 (Bot v3 slice 2): the user card's fixed words and its pure
    # shaping (one voice, fitted to its share, without a memory), a world
    # node's fact separator, and a text's sentence embedding through the
    # engine seam (reads and string work only).
    "crate::features::bot::user_card::CLOSING",
    "crate::features::bot::user_card::LANG_LEAD",
    "crate::features::bot::user_card::NAME_LEAD",
    "crate::features::bot::user_card::block",
    "crate::features::bot::user_card::fitted",
    "crate::features::bot::user_card::noticed",
    "crate::features::bot::user_card::without_memory",
    # 0.5.11 (item 7, the final handle): a line with the graph node keys
    # it names (`keyed::Keyed`, pure data), its texts, whether a key is a
    # record's, and the rows those keys open as (read through
    # `memory_screen::item` and the world, no write); the user card's
    # lines with their keys and the count it names at most.
    "crate::features::bot::keyed",
    "crate::features::bot::user_card::block_keyed",
    "crate::features::bot::user_card::NOTICED_MAX",
    "crate::features::bot::features::NODE_FACT",
    "crate::features::bot::graph_meaning::sentence",
    "crate::features::bot::about::topic_lead",
    # Bot's own topics' sections (constants), ranked the same way.
    "crate::features::bot::about::TOPICS",
    # 0.5.9 (AJ-E3872): a line's records cited by their handles (pure
    # text), and the records a question names whole (a read of the run's
    # own snapshot, the world model's match).
    "crate::features::ai::world::resolve::cite",
    "crate::features::ai::world::assemble::named_in",
    # 0.5.10 (run 8, cases 7, 14, 55): the same records by kind word and
    # name, so a listing can say none of its own is called that (a read).
    "crate::features::ai::world::assemble::named_records",
    # AJ-E3871: setting AI Juggler up with Bot: the walk's topics, state
    # and acts (data and pure rules). `draft`'s setup step only drafts:
    # the turn applies it after the run (`run_turn::kept_memory`).
    "crate::features::bot::setup::COUNTED",
    "crate::features::bot::setup::SetupAct",
    "crate::features::bot::setup::Topic",
    "crate::features::bot::setup::Walk",
    "crate::features::bot::setup::act_of",
    "crate::features::bot::setup::number",
    "crate::features::bot::setup::topic",
    "crate::features::bot::setup::LINE_LEAD",
    # AJ-E3888: how the idle setup line starts (a constant).
    "crate::features::bot::setup::IDLE_LEAD",
    # AJ-E3888: the walk's topics, offered to the walk's guided step as
    # its enum (constant data).
    "crate::features::bot::setup::TOPICS",
    # AJ-E3888: code's own words for a setup step taken this turn, when
    # the model's wording was refused (a pure rule over the act).
    "crate::features::bot::setup::said",
    # 0.5.10 (run 11): whether a setup step's words are always code's own
    # (the walk's start, a pause), and whether a draft pushes a paused walk
    # (pure rules over the act and the words).
    "crate::features::bot::setup::fixed",
    "crate::features::bot::setup::pushes_paused_walk",
    # 0.5.11 (no keyword routing): the names a listing and a find say (a
    # record's quoted name, the names none of a kind has, how many are
    # named), pure text shared by the smart context and the record tools.
    "crate::features::bot::names",
    # 0.5.11: a clock time in words ("9:00 AM") and the reports' set times
    # and days as data lines (pure text over a read schedule), for the
    # reports read's `at` lines.
    "crate::features::bot::features::clock",
    "crate::features::bot::features::schedule_lines",
    # 0.5.11: the Watches' closed set of conditions and its pure check, for
    # `draft_watch`'s structured condition (it only drafts; the user's
    # click adds the watch).
    "crate::features::watches::conditions::SHIPPED",
    "crate::features::watches::conditions::Registry",
    "crate::features::watches::conditions::ParamKind",
    "crate::features::watches::model::Condition",
    "crate::features::watches::model::Param",
    "crate::features::watches::model::TargetKind",
    # 0.5.11: how long ago, in words ("25 minutes ago"), pure text over two
    # times, for the needs line's "has waited since".
    "crate::features::ai::world::resolve::age_words",
    # 0.5.11 (docs/design/bot-model-adapters.md): the answering model's
    # adapter, constant data looked up by the model's id.
    "crate::features::ai::engines::adapters::ModelAdapter",
    "crate::features::ai::engines::adapters::for_model",
    # 0.5.11: Bot debug log's step, kept in this thread's own buffer while
    # a turn is recorded (a no-op otherwise); nothing in the loop writes:
    # the file is written by `run_turn` once the turn has ended.
    "crate::features::bot::debug_log::note",
    # 0.5.10 (bot-v3 §3.6, the tiers): the kind pack's rows the judge
    # reads (kinds are data), each a lookup of constant rows.
    "crate::features::ai::world::pack::kinds",
    "crate::features::ai::world::pack::kind",
    "crate::features::ai::world::pack::NodeKind",
    "crate::features::ai::world::pack::ActForms",
    # 0.5.11: what a told memory goes by, per language, beside the memory
    # and note rows (constant data), for the forget card's check.
    "crate::features::ai::world::pack::MEMORY_WORDS_EN",
    "crate::features::ai::world::pack::MEMORY_WORDS_DE",
    # The denial check's route words for a feature of Bot's own (a constant).
    "crate::features::bot::features::BY_TELLING_ME",
    # A draft's language by its own words (pure text).
    "crate::features::bot::reply_lang::mostly_english",
    # Bot v3 §3.6: an earlier turn's given lines, as the run reads them
    # back (types and a pure lead of a line). Only `run_turn` keeps them,
    # after the turn ends; the loop never writes.
    "crate::features::bot::given_before::GivenBefore",
    "crate::features::bot::given_before::Source",
    "crate::features::bot::given_before::lead",
    "crate::features::bot::given_before::LINES_KEPT",
)
READER_ALLOWED = ALLOWED + (
    "crate::state::AppState",
    "crate::paging::PageRequest",
    "crate::features::feed::commands::feed_page_impl",
    "crate::features::feed::page::FEED_PAGE",
    "crate::features::conversations::last_messages::read",
    "crate::features::conversations::last_messages::Ask",
    "crate::features::conversations::last_messages::shown_turns",
    "crate::features::conversations::last_messages::words_of",
    "crate::features::ai::world::resolve::row_of",
    # 0.5.7 (P2): a Desktop app session's row by its key (a read of the
    # conversations index), its transcript then found by `path_of`.
    "crate::features::sessions::seen::outside_of",
    "crate::features::ai::world::assemble::assemble",
    "crate::features::ai::world::assemble::Ask",
    "crate::features::ai::world::assemble::WorldContext",
    # 0.5.9 (AJ-E3872): the facets a question asks about (pure, from its
    # words and meaning), and the feature nodes' facts read now (each from
    # its own module's read: the scheduler's rows, the settings, the
    # watches' store).
    "crate::features::ai::world::resolve::FacetScores",
    "crate::features::bot::features::facet_scores",
    "crate::features::bot::features::facts",
    # 0.5.9 (must 66): the reports' set times and days, read only.
    "crate::features::bot::features::report_schedule",
    "crate::features::bot::memory::row_of",
    # 0.5.11: one memory's words as they stand now, by its key, for an open
    # forget card's memories past the capped list (a read of Bot's own store).
    "crate::features::bot::memory::current",
    # 0.5.9 (AJ-E3873): the user's card from the kept notes: a record's
    # info and the name's key (pure), the card's lines (pure, from read
    # data).
    "crate::features::bot::memory::info_of",
    "crate::features::bot::memory::NAME_KEY",
    # 0.5.9: the reply language's one key (a constant), for the card.
    "crate::features::bot::memory::LANG_KEY",
    "crate::features::bot::user_card::Told",
    "crate::features::bot::user_card::TOLD_MAX",
    "crate::features::bot::user_card::lines",
    # 0.5.10 (AJ-E3885): the card's told things read from the memory, and
    # a noticed item's Pattern with its counts and dates (reads only).
    "crate::features::bot::user_card::told",
    # 0.5.11 (Bot v3 slice 2): quiet hours and the next report as facts
    # (the notification settings' and the reports' own reads), and the
    # pools the Pools screen lists (its own read).
    "crate::features::bot::about_reports::now_facts",
    "crate::features::pools::pools_on_screen",
    "crate::features::ai::world::memories::pattern_of_record",
    "crate::features::ai::world::memories::counted_words",
    "crate::features::schedule::zone::local",
    # AJ-E3871: the setup walk's state read for the card's core line (a
    # read of Bot's own memory note) and the line itself (pure).
    "crate::features::bot::setup::KEY",
    "crate::features::bot::setup::core_line",
    # AJ-E3888: the line naming a walk not under way (pure).
    "crate::features::bot::setup::idle_line",
    "crate::features::bot::setup_commands::read",
    # ADR-0042 §6.2: the stated report preferences, a pure read.
    "crate::features::reports::prefs::read",
    # 0.5.5 J22: a pool's messages read without marking any read, and the
    # settings' allowed list (each a read of its own module).
    "crate::features::messages::views::peek",
    "crate::settings_policy::notification_prefs_get_impl",
    "crate::features::conversations::last_messages::enabled",
    "crate::features::learning::enabled",
    "crate::features::ai::service::jobs_now",
    "crate::features::ai::dto::AiJobState",
    # 0.5.5 J22's follow-up: the figures by area, each from its screen's
    # own read (`features/bot/status.rs`, read-only).
    "crate::features::bot::status::lines",
    # 0.5.6: what Bot itself is (`about_bot`'s lines and the smart
    # context's about-Bot retrieval), read-only.
    "crate::features::bot::about::lines",
    "crate::features::bot::about::retrieved",
    # 0.5.7 (class E): what the user pays and spends, from the plan
    # prices and the usage tables (`features/bot/cost.rs`, read-only).
    "crate::features::bot::cost::lines",
)

WRITES = re.compile(
    r"\bAppState\b|\.storage\b|\.lock\s*\(|\bWriters\b|\bexecute\s*\(|\bINSERT\s|\bUPDATE\s|\bDELETE\s"
    r"|\bcommands::|std::fs::write|std::process|Command::new"
)
# The reader may hold the state and lock the store to read; never write.
READER_WRITES = re.compile(
    r"\bWriters\b|\bexecute\s*\(|\bINSERT\s|\bUPDATE\s|\bDELETE\s|std::fs::write|std::process|Command::new"
    r"|\.(?:insert|update|delete|create|set|put|remove|append|record|write)\w*\s*\("
)
PATH = re.compile(r"\bcrate((?:::\w+)+)(::\{)?")


def code_only(text: str) -> str:
    """`text` without its comment lines and trailing comments."""
    lines = []
    for line in text.splitlines():
        if line.lstrip().startswith(("//", "*", "/*")):
            lines.append("")
        else:
            lines.append(re.sub(r"\s//.*$", "", line))
    return "\n".join(lines)


def group(text: str, start: int) -> list[str]:
    """The first segment of each item of the `{…}` group opening at `start`."""
    depth, i, items, current = 0, start, [], ""
    while i < len(text):
        c = text[i]
        if c == "{":
            depth += 1
            if depth > 1:
                current += c
        elif c == "}":
            depth -= 1
            if depth == 0:
                items.append(current)
                break
            current += c
        elif c == "," and depth == 1:
            items.append(current)
            current = ""
        else:
            current += c
        i += 1
    out = []
    for item in items:
        name = re.split(r"[:{\s]", item.strip(), maxsplit=1)[0]
        if name:
            out.append(name)
    return out


def paths(text: str) -> list[tuple[int, str]]:
    found = []
    for match in PATH.finditer(text):
        line = text.count("\n", 0, match.start()) + 1
        base = "crate" + match.group(1)
        if match.group(2):
            for name in group(text, match.end() - 1):
                found.append((line, base if name == "self" else f"{base}::{name}"))
        else:
            found.append((line, base))
    return found


def allowed(path: str, allow: tuple[str, ...]) -> bool:
    return any(path == a or path.startswith(a + "::") for a in allow)


def check(root: Path) -> list[str]:
    problems: list[str] = []
    tests = rust_tests.test_files(root)
    for home in HOMES:
        base = root / home
        if not base.exists():
            continue
        for path in sorted(base.rglob("*.rs")):
            rel = path.relative_to(root).as_posix()
            if rel in tests or f"/{rel}".endswith(EXEMPT_SUFFIXES):
                continue
            text = code_only(rust_tests.blank_tests(path.read_text(encoding="utf-8", errors="replace")))
            reader = rel == READER
            allow = READER_ALLOWED if reader else ALLOWED
            for line, used in paths(text):
                if not allowed(used, allow):
                    problems.append(
                        f"{rel}:{line}: `{used}` isn't on the read allowlist: Bot's tools and loop reach only read paths (ADR-0040 §3.1)"
                    )
            words = READER_WRITES if reader else WRITES
            for number, code in enumerate(text.splitlines(), 1):
                for match in words.finditer(code):
                    problems.append(
                        f"{rel}:{number}: {match.group(0).strip()!r} reaches what writes: Bot's tools and loop are read-only (ADR-0040 §3.1)"
                    )
    return problems


def selftest() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        tools = root / APP / "features/ai/tools"
        bot = root / APP / "features/bot/tools"
        agent = root / APP / "features/bot/agent"
        for d in (tools, bot, agent):
            d.mkdir(parents=True)
        (tools / "mod.rs").write_text(
            "use crate::features::ai::engine::{Shape, Stop};\n"
            "use crate::features::bot::dto::BotRowInfo;\n"
            "/// crate::state::AppState in prose is fine; so is .lock( here.\n"
            "fn f() {} // crate::storage in a trailing comment\n"
            "#[cfg(test)]\nmod t { use crate::state::AppState; fn g(s: &AppState) { s.storage.lock(); } }\n"
        )
        (tools / "tests.rs").write_text("use crate::state::AppState;\n")
        (bot / "app_reads.rs").write_text(
            "use crate::state::AppState;\nuse crate::paging::PageRequest;\n"
            "fn p(s: &AppState) { let st = s.storage.lock(); st.pools().list(); }\n"
        )
        # One hit each.
        (bot / "a.rs").write_text("use crate::features::sessions::commands::stop_session;\n")
        (bot / "b.rs").write_text("fn b(s: &AppState) {}\n")
        (agent / "c.rs").write_text("use crate::features::bot::{dto, memory::save};\n")
        (agent / "d.rs").write_text('fn d(c: &C) { c.execute("x"); }\n')
        (bot / "e.rs").write_text("fn e(s: &S) { s.storage.lock(); }\n")
        (bot / "app_reads.rs").write_text(
            (bot / "app_reads.rs").read_text() + "fn w(st: &S) { st.pools().create(\"x\", None); }\n"
        )
        problems = check(root)
        expected = {
            "a.rs": 2,
            "b.rs": 1,
            "c.rs": 1,
            "d.rs": 1,
            "e.rs": 2,
            "app_reads.rs": 1,
        }
        failed = False
        for name, count in expected.items():
            got = sum(1 for p in problems if f"/{name}:" in p)
            if got != count:
                print(f"selftest: {name}: expected {count} problems, got {got}: {problems}")
                failed = True
        if any("mod.rs" in p or "tests.rs" in p for p in problems):
            print(f"selftest: an exempt line was flagged: {problems}")
            failed = True
        if failed:
            return 1
    print("bot_tools_lint selftest: ok")
    return 0


def main() -> int:
    if "--selftest" in sys.argv:
        return selftest()
    problems = check(ROOT)
    for problem in problems:
        print(problem)
    if problems:
        print(f"bot_tools_lint: {len(problems)} problem(s)")
        return 1
    print("bot_tools_lint: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
