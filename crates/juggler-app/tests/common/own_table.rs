//! AJ-E820: a test's own process table. The supervisor publishes, on each
//! tick, the table this makes of the machine's: the test process's own
//! tree, the processes the test names (a leftover its session's end handed
//! to launchd), the rows it seeds, and a sentinel no machine has. A verdict
//! then depends on its scenario alone, never on what else runs on the Mac
//! or runner (0.5.8's RC preflight: another project's idle 11 GB process
//! counted as one more to clean up).

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use juggler_app::state::AppState;
use juggler_supervisor::{ProcessFacts, ProcessTable};

/// The row every own table carries and no machine's does: past the
/// largest pid macOS (99 998) or Linux (4 194 304) hands out.
pub const SENTINEL_PID: u32 = 4_194_400;

/// What a test's table is made of, beside its own tree.
#[derive(Clone, Default)]
pub struct OwnTable {
    /// Kept with every process under them.
    roots: Arc<Mutex<HashSet<u32>>>,
    /// Rows no process on the machine has.
    seeded: Arc<Mutex<Vec<(u32, ProcessFacts)>>>,
    /// Kept processes' memory, as the test sets it, bytes.
    resident: Arc<Mutex<HashMap<u32, u64>>>,
    /// Names whose processes outside the table, handed to launchd, the
    /// last read also notes (a child its session's end handed over before
    /// the test kept it).
    outside: Arc<Mutex<Vec<String>>>,
    /// The last table made, in words, for a test that gives up.
    last: Arc<Mutex<String>>,
}

impl OwnTable {
    /// `state`'s supervisor reads this table from its next tick on.
    pub fn install(state: &Arc<AppState>) -> Self {
        let own = Self::default();
        own.keep(std::process::id());
        let made = own.clone();
        state
            .supervisor
            .set_table_for_tests(Some(Arc::new(move |real| made.make(&real))));
        own
    }

    /// `pid` and every process under it are the scenario's.
    pub fn keep(&self, pid: u32) {
        self.roots.lock().unwrap().insert(pid);
    }

    /// A row for `pid`, which no process on the machine has.
    pub fn seed(&self, pid: u32, facts: ProcessFacts) {
        self.seeded.lock().unwrap().push((pid, facts));
    }

    /// Kept process `pid` reads as `bytes` resident (an outsized one, say,
    /// without a test using that much memory).
    pub fn resident(&self, pid: u32, bytes: u64) {
        self.keep(pid);
        self.resident.lock().unwrap().insert(pid, bytes);
    }

    /// Processes named with `name` outside the table and handed to launchd
    /// (or whose parent is gone) are noted too.
    pub fn note_outside(&self, name: &str) {
        self.outside.lock().unwrap().push(name.to_owned());
    }

    /// The last table made, and the processes noted outside it: what the
    /// supervisor read, for a test that gives up to say.
    pub fn last_read(&self) -> String {
        self.last.lock().unwrap().clone()
    }

    fn make(&self, real: &ProcessTable) -> ProcessTable {
        let roots = self.roots.lock().unwrap().clone();
        let mine = |pid: u32| {
            let mut cursor = pid;
            for _ in 0..64 {
                if roots.contains(&cursor) {
                    return true;
                }
                match real.facts.get(&cursor).and_then(|facts| facts.ppid) {
                    Some(parent) if parent > 1 && parent != cursor => cursor = parent,
                    _ => return false,
                }
            }
            false
        };
        let kept: HashSet<u32> = real
            .facts
            .keys()
            .copied()
            .filter(|pid| mine(*pid))
            .collect();
        let mut table = ProcessTable::default();
        let resident = self.resident.lock().unwrap().clone();
        for pid in &kept {
            let mut facts = real.facts[pid].clone();
            if let Some(bytes) = resident.get(pid) {
                facts.rss_bytes = *bytes;
            }
            table.facts.insert(*pid, facts);
        }
        for (parent, children) in &real.parents {
            if kept.contains(parent) {
                let children: Vec<u32> = children
                    .iter()
                    .copied()
                    .filter(|child| kept.contains(child))
                    .collect();
                if !children.is_empty() {
                    table.parents.insert(*parent, children);
                }
            }
        }
        let seeded = self.seeded.lock().unwrap().clone();
        let sentinel = (SENTINEL_PID, idle("aij-sentinel", 4 * 1024 * 1024));
        for (pid, facts) in seeded.into_iter().chain(std::iter::once(sentinel)) {
            if let Some(parent) = facts.ppid {
                table.parents.entry(parent).or_default().push(pid);
            }
            table.facts.insert(pid, facts);
        }
        *self.last.lock().unwrap() = self.describe(real, &table);
        table
    }

    fn describe(&self, real: &ProcessTable, table: &ProcessTable) -> String {
        let row = |pid: &u32, facts: &ProcessFacts| {
            format!(
                "  {pid} (parent {:?}) {} exe {:?} started {}{}",
                facts.ppid,
                facts.name,
                facts.exe,
                facts.start_time,
                if facts.zombie { " zombie" } else { "" }
            )
        };
        let mut rows: Vec<_> = table.facts.iter().collect();
        rows.sort_by_key(|(pid, _)| **pid);
        let mut out = vec![format!("table read ({} rows):", rows.len())];
        out.extend(rows.iter().map(|(pid, facts)| row(pid, facts)));
        let outside = self.outside.lock().unwrap().clone();
        let mut noted: Vec<_> = real
            .facts
            .iter()
            .filter(|(pid, facts)| {
                !table.facts.contains_key(pid)
                    && facts
                        .ppid
                        .is_none_or(|parent| parent == 1 || !real.facts.contains_key(&parent))
                    && outside
                        .iter()
                        .any(|name| facts.name.contains(name.as_str()))
            })
            .collect();
        noted.sort_by_key(|(pid, _)| **pid);
        out.push(format!(
            "outside it, named {outside:?}, handed to launchd ({}):",
            noted.len()
        ));
        out.extend(noted.iter().map(|(pid, facts)| row(pid, facts)));
        out.join("\n")
    }
}

/// A process no machine has, `rss_bytes` resident, started an hour ago,
/// handed to launchd.
#[must_use]
pub fn idle(name: &str, rss_bytes: u64) -> ProcessFacts {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    ProcessFacts {
        ppid: Some(1),
        name: name.to_owned(),
        start_time: i64::try_from(now).unwrap() - 3600,
        exe: Some(format!("/usr/local/bin/{name}")),
        rss_bytes,
        zombie: false,
        cpu_time_ms: 1_000,
    }
}

/// An idle process outside every session: started here and handed to
/// launchd at once, as another project's would be. Stopped when dropped.
pub struct Idle(pub u32);

impl Idle {
    /// Starts one in `cwd` (a folder no project holds): this test binary,
    /// running only [`idle_helper`] (macOS's own programs, `/bin/sleep`
    /// say, AI Juggler never counts, and a copy of one doesn't run).
    pub fn start(cwd: &std::path::Path) -> Self {
        let out = std::process::Command::new("/bin/sh")
            .args([
                "-c",
                "\"$0\" --exact common::own_table::idle_helper --ignored >/dev/null 2>&1 & echo $!",
            ])
            .arg(std::env::current_exe().unwrap())
            .env(IDLE_HELPER, "1")
            .current_dir(cwd)
            .output()
            .unwrap();
        let pid: u32 = String::from_utf8(out.stdout)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        // 0.5.10 (CI's macOS runner: the tick's table held it as "bash",
        // one of macOS's own programs, which AI Juggler never counts): `$!`
        // is the shell's forked child until it execs this binary, so wait
        // until it no longer runs as the shell.
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while std::time::Instant::now() < until {
            let comm = std::process::Command::new("/bin/ps")
                .args(["-o", "comm=", "-p", &pid.to_string()])
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
                .unwrap_or_default();
            let name = comm.rsplit('/').next().unwrap_or("");
            if !name.is_empty() && !matches!(name, "sh" | "bash" | "dash" | "zsh") {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        Self(pid)
    }
}

impl Drop for Idle {
    fn drop(&mut self) {
        let _ = std::process::Command::new("/bin/kill")
            .args(["-TERM", &self.0.to_string()])
            .status();
    }
}

/// Set only for [`Idle`]'s process.
const IDLE_HELPER: &str = "AIJ_TEST_IDLE_HELPER";

/// [`Idle`]'s process: idles ten minutes (or until stopped). Any other run
/// of it ends at once.
#[test]
#[ignore = "run only as Idle's process"]
fn idle_helper() {
    if std::env::var_os(IDLE_HELPER).is_some() {
        std::thread::sleep(std::time::Duration::from_secs(600));
    }
}

/// 12 GiB: over the memory line on every Mac (at most 10 GiB, AJ-E3307's
/// `outsized::RSS_CAP`), so it is outsized wherever the test runs.
pub const OUTSIZED_BYTES: u64 = 12 * 1024 * 1024 * 1024;

/// `Ok` when `state`'s last published table is a test's own; `Err` (what
/// it read instead) when it is the machine's.
pub fn own_read(state: &Arc<AppState>) -> Result<(), String> {
    let table = state
        .supervisor
        .snapshot_table()
        .ok_or_else(|| "no tick has published a table yet".to_owned())?;
    if table.facts.contains_key(&SENTINEL_PID) {
        Ok(())
    } else {
        Err(format!(
            "read this machine's process table ({} processes), not the test's own",
            table.facts.len()
        ))
    }
}

/// The guard (AJ-E820 R4): fails a test that read the machine's table.
pub fn assert_own_read(state: &Arc<AppState>) {
    let read = own_read(state);
    assert!(read.is_ok(), "{read:?}");
}
