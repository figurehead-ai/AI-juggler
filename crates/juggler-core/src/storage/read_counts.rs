//! 0.5.11: what SQLite read for a stretch of a test, counted on its thread
//! with no clock: the statements run, the rows they gave back and the
//! steps its engine took (each row visited, a scan's included). A hold of
//! the storage lock that reads more than it did waits longer on the disk
//! too, which a thread's CPU time leaves out; these counts are the same
//! on a loaded machine as on an idle one. Only a dev-dependency turns the
//! `read-counts` feature on; never a build.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use rusqlite::StatementStatus;
use rusqlite::trace::{TraceEvent, TraceEventCodes};

use super::Storage;

/// What SQLite did on one thread, on connections that count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reads {
    /// Statements finished.
    pub statements: u64,
    /// Rows they gave back.
    pub rows: u64,
    /// The steps its engine took running them (`SQLITE_STMTSTATUS_VM_STEP`).
    pub steps: u64,
}

impl Reads {
    /// What was read since `before` (an earlier [`reads_here`]).
    #[must_use]
    pub const fn since(self, before: Self) -> Self {
        Self {
            statements: self.statements.saturating_sub(before.statements),
            rows: self.rows.saturating_sub(before.rows),
            steps: self.steps.saturating_sub(before.steps),
        }
    }
}

thread_local! {
    static READS: Cell<Reads> = const { Cell::new(Reads { statements: 0, rows: 0, steps: 0 }) };
    /// Each statement's step count when it last finished, by its text: a
    /// cached statement's count runs on from run to run.
    static STEPS_SEEN: RefCell<HashMap<String, u64>> = RefCell::new(HashMap::new());
}

/// What this thread read so far on connections that count.
#[must_use]
pub fn reads_here() -> Reads {
    READS.with(Cell::get)
}

fn counted(event: &TraceEvent<'_>) {
    match event {
        TraceEvent::Row(_) => READS.with(|reads| {
            let mut now = reads.get();
            now.rows += 1;
            reads.set(now);
        }),
        TraceEvent::Profile(statement, _) => {
            let total = u64::try_from(statement.get_status(StatementStatus::VmStep)).unwrap_or(0);
            let sql = statement.sql().into_owned();
            let ran = STEPS_SEEN.with(|seen| {
                let mut seen = seen.borrow_mut();
                let last = seen.insert(sql, total).unwrap_or(0);
                // Prepared again (its count started over), or run on.
                if total >= last { total - last } else { total }
            });
            READS.with(|reads| {
                let mut now = reads.get();
                now.statements += 1;
                now.steps += ran;
                reads.set(now);
            });
        }
        _ => {}
    }
}

impl Storage {
    /// From now on, what this connection reads counts on the thread that
    /// reads it ([`reads_here`]).
    ///
    /// # Errors
    /// SQLite's, setting its trace up.
    pub fn count_reads(&mut self) -> rusqlite::Result<()> {
        self.conn.trace_v2(
            TraceEventCodes::SQLITE_TRACE_PROFILE | TraceEventCodes::SQLITE_TRACE_ROW,
            Some(|event: TraceEvent<'_>| counted(&event)),
        )
    }
}
