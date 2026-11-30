//! D-157: the local export of "This is wrong" reports for the next
//! accuracy round (`docs/RELEASING.md`, "The AI jobs' accuracy round").
//!
//! ```text
//! cargo run --offline -p juggler-app --example wrong_cases -- \
//!   --db <data folder>/juggler.sqlite --out <cases.jsonl>
//! ```
//!
//! Opens AI Juggler's database **read-only** (point it at a copy, as the
//! update check does, while the app runs), reads the standing reports
//! (`features::review::wrong_cases`) and writes one JSON object a line:
//! `job`, `kind`, `id`, `at_ms`, `words` (the lines or Bot's question and
//! answer, agent-written) and `untrusted`. Nothing is sent anywhere; the
//! file stays where `--out` says, never in the repository: its words are
//! the user's own work. The harness reads it with
//! `docs/qa/evidence/AJ-E3709/harness/wrong_cases.py`.
#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "an example's output is what it prints"
)]

use std::path::PathBuf;
use std::process::ExitCode;

use juggler_app::features::review::wrong_cases::{to_json_lines, wrong_cases};
use juggler_core::storage::memory::{AiLog, ChatHistory};

fn arg(args: &[String], name: &str) -> Option<PathBuf> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let (Some(db), Some(out)) = (arg(&args, "--db"), arg(&args, "--out")) else {
        eprintln!("wrong_cases: --db <juggler.sqlite> --out <cases.jsonl>");
        return ExitCode::FAILURE;
    };
    let conn = match juggler_core::storage::open_hardened_with(
        &db,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    ) {
        Ok(conn) => conn,
        Err(error) => {
            eprintln!(
                "wrong_cases: couldn't open {} read-only: {error}",
                db.display()
            );
            return ExitCode::FAILURE;
        }
    };
    let cases = match wrong_cases(&AiLog::new(&conn), &ChatHistory::new(&conn)) {
        Ok(cases) => cases,
        Err(error) => {
            eprintln!("wrong_cases: couldn't read the reports: {error}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = std::fs::write(&out, to_json_lines(&cases)) {
        eprintln!("wrong_cases: couldn't write {}: {error}", out.display());
        return ExitCode::FAILURE;
    }
    println!("wrong_cases: {} reports to {}", cases.len(), out.display());
    ExitCode::SUCCESS
}
