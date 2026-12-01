//! Running a migration step so it is safe to run again (AJ-E3704's V58,
//! and any later step that only adds columns).

use crate::error::CoreError;

/// A step made only of `ALTER TABLE t ADD COLUMN c …` statements (V58),
/// run so it is safe to run again: each column is added only when the table
/// lacks it. SQLite has no `ADD COLUMN IF NOT EXISTS`, and a step re-runs
/// whenever `user_version` is behind its tables (a re-run from an older
/// version, an open recovering after a kill). `Ok(false)`: not such a step,
/// run it as written.
pub(super) fn add_columns_if_missing(
    conn: &rusqlite::Connection,
    sql: &str,
) -> Result<bool, CoreError> {
    let statements: Vec<&str> = sql
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let mut adds = Vec::new();
    for statement in &statements {
        let words: Vec<&str> = statement.split_whitespace().collect();
        match words.as_slice() {
            [alter, table_kw, table, add, column_kw, column, ..]
                if alter.eq_ignore_ascii_case("ALTER")
                    && table_kw.eq_ignore_ascii_case("TABLE")
                    && add.eq_ignore_ascii_case("ADD")
                    && column_kw.eq_ignore_ascii_case("COLUMN") =>
            {
                adds.push((*table, *column, *statement));
            }
            _ => return Ok(false),
        }
    }
    if adds.is_empty() {
        return Ok(false);
    }
    for (table, column, statement) in adds {
        let mut info = conn.prepare("SELECT 1 FROM pragma_table_info(?1) WHERE name = ?2")?;
        if !info.exists(rusqlite::params![table, column])? {
            conn.execute_batch(statement)?;
        }
    }
    Ok(true)
}

/// Runs one migration step: a columns-only step through
/// [`add_columns_if_missing`], any other as written.
pub(super) fn run(conn: &rusqlite::Connection, sql: &str) -> Result<(), CoreError> {
    if !add_columns_if_missing(conn, sql)? {
        conn.execute_batch(sql)?;
    }
    Ok(())
}

impl super::Storage {
    /// Runs every migration step after `current` (the database's
    /// `user_version`), each in its own write transaction.
    pub(super) fn migrate(&self, current: i64) -> Result<bool, CoreError> {
        let supported = i64::try_from(super::MIGRATIONS.len()).unwrap_or(i64::MAX);
        if current > supported {
            return Err(CoreError::SchemaTooNew {
                found: current,
                supported,
            });
        }
        // A negative user_version means a tampered database; treating it as 0
        // re-runs migrations and fails cleanly on the existing tables.
        let applied = usize::try_from(current).unwrap_or(0);
        for (idx, sql) in super::MIGRATIONS.iter().enumerate().skip(applied) {
            let version = i64::try_from(idx).unwrap_or(0) + 1;
            // The write lock first (IMMEDIATE), so the busy wait applies: a
            // migration that reads before it writes (V50) can't upgrade a
            // read lock while another connection writes; SQLite refuses
            // that at once rather than wait.
            let tx = rusqlite::Transaction::new_unchecked(
                &self.conn,
                rusqlite::TransactionBehavior::Immediate,
            )?;
            run(&tx, sql)?;
            tx.pragma_update(None, "user_version", version)?;
            tx.commit()?;
        }
        Ok(applied < super::MIGRATIONS.len())
    }
}

#[cfg(test)]
mod tests {
    /// The steps before V58 shipped before this rule, each with its own
    /// re-run test (`*_is_safe_to_run_again`, `open_steps`).
    const RULE_FROM: usize = 58;
    /// A later step that mixes `ADD COLUMN` with other statements, with the
    /// name of its own safe-to-run-again test (none yet).
    const MIXED_WITH_OWN_TEST: &[(usize, &str)] = &[];

    /// H51: the runner makes a step safe to run again only when it is
    /// columns-only. A later step that adds a column alongside anything else
    /// must be split, or carry its own re-run test listed here.
    #[test]
    fn a_step_that_adds_columns_adds_only_columns() {
        for (index, sql) in super::super::MIGRATIONS.iter().enumerate() {
            let version = index + 1;
            if version < RULE_FROM || !sql.to_ascii_uppercase().contains("ADD COLUMN") {
                continue;
            }
            let columns_only = sql
                .split(';')
                .map(str::trim)
                .filter(|statement| !statement.is_empty())
                .all(|statement| {
                    let upper = statement.to_ascii_uppercase();
                    upper.starts_with("ALTER TABLE") && upper.contains(" ADD COLUMN ")
                });
            assert!(
                columns_only || MIXED_WITH_OWN_TEST.iter().any(|(v, _)| *v == version),
                "V{version} adds a column alongside other statements: split it, or list it in MIXED_WITH_OWN_TEST with its own safe-to-run-again test"
            );
        }
    }

    /// The guard's own check: a mixed step is caught, a columns-only one isn't.
    #[test]
    fn the_rule_tells_mixed_from_columns_only() {
        let mixed = "CREATE TABLE t(a); ALTER TABLE t ADD COLUMN b TEXT;";
        let only = "ALTER TABLE t ADD COLUMN b TEXT; ALTER TABLE u ADD COLUMN c INTEGER;";
        let is_columns_only = |sql: &str| {
            sql.split(';')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .all(|s| {
                    let upper = s.to_ascii_uppercase();
                    upper.starts_with("ALTER TABLE") && upper.contains(" ADD COLUMN ")
                })
        };
        assert!(!is_columns_only(mixed));
        assert!(is_columns_only(only));
    }
}
