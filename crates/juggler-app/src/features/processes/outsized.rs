//! 0.5.6 finding 6: the outsized tier. A process far bigger than any work
//! needs (a `next-server` at 27 GB on a 64 GB Mac) is something to clean
//! up, whoever started it: it is listed on This Mac and counted in the top
//! bar's "N to clean up", which the 2 GiB "heavy" rule never did (heavy
//! only puts a helper of AI Juggler's own session under Needs attention).
//!
//! The thresholds, and why:
//! - **Memory: over 10 GiB, or over 15 % of this Mac's memory**, whichever
//!   is lower. 10 GiB is past what any dev server, test runner or language
//!   server holds when healthy (they sit at 0.2–3 GB); 15 % keeps the rule
//!   meaningful on a small Mac (2.4 GB of 16 GB), where one such process
//!   already pushes the rest into swap. Read as resident memory, the
//!   figure the rest of AI Juggler reads (Activity Monitor's "Memory" is
//!   larger still, so nothing it calls small is flagged here).
//! - **CPU: four cores' worth (half of all cores on a Mac with fewer than
//!   eight) without a break for ten minutes.** A build or a test run uses
//!   that many cores for seconds to a few minutes and stops; a runaway
//!   watcher or a spinning dev server never stops. Ten minutes keeps every
//!   ordinary build out; the table's readings come at most a minute apart,
//!   so a break of a minute's average below the line starts the clock
//!   again.
//!
//! The user's Keep (or Remind me later) takes one out of the count, as for
//! any process to clean up.

use std::collections::HashMap;

/// The memory cap, bytes (10 GiB).
pub const RSS_CAP: u64 = 10 * 1024 * 1024 * 1024;
/// The share of this Mac's memory, percent.
pub const RAM_SHARE_PCT: u64 = 15;
/// Cores' worth of CPU that counts as several (percent of one core × 100).
pub const CPU_CORES: u32 = 4;
/// How long without a break the CPU must stay over the line, ms.
pub const CPU_SUSTAIN_MS: i64 = 10 * 60 * 1000;
/// A reading this long after the last with the same CPU time means the
/// process used none in between (the table reads every process at least
/// once a minute).
const STALE_MS: i64 = 90_000;
/// The shortest span a CPU average is taken over (shorter ones wait).
const MIN_SPAN_MS: i64 = 20_000;

/// This Mac's lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    /// Memory over this is outsized, bytes.
    pub rss_bytes: u64,
    /// CPU at or over this (percent of one core) for [`CPU_SUSTAIN_MS`] is.
    pub cpu_pct: f64,
}

impl Limits {
    /// The lines for a Mac with `total_memory` bytes (0: not known yet; the
    /// 10 GiB cap alone) and `cores` cores (0: not known; four).
    #[must_use]
    pub fn of(total_memory: u64, cores: u32) -> Self {
        let share = total_memory / 100 * RAM_SHARE_PCT;
        let rss_bytes = if share == 0 {
            RSS_CAP
        } else {
            RSS_CAP.min(share)
        };
        let cores = if cores == 0 { CPU_CORES * 2 } else { cores };
        let several = CPU_CORES.min((cores / 2).max(1));
        Self {
            rss_bytes,
            cpu_pct: f64::from(several) * 100.0,
        }
    }
}

/// Why a process is outsized.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Outsized {
    /// Its memory is over the line now, bytes (0: it isn't).
    pub rss_bytes: u64,
    /// It has used several cores without a break since this time, epoch
    /// ms, for at least [`CPU_SUSTAIN_MS`].
    pub cpu_since_ms: Option<i64>,
    /// Those cores, percent of one core (its last average).
    pub cpu_pct: u32,
}

impl Outsized {
    /// Over the memory line.
    #[must_use]
    pub const fn memory(&self) -> bool {
        self.rss_bytes > 0
    }

    /// Why, in words: "Using 27 GB of memory", "4 cores busy for 12 min".
    #[must_use]
    pub fn words(&self, now_ms: i64) -> String {
        let mut parts = Vec::new();
        if self.memory() {
            parts.push(format!(
                "Using {} of memory",
                juggler_supervisor::machine::memory_words(self.rss_bytes)
            ));
        }
        if let Some(since) = self.cpu_since_ms {
            let cores = (self.cpu_pct + 50) / 100;
            let minutes = (now_ms - since).max(0) / 60_000;
            let busy = if minutes >= 120 {
                format!("{} h", minutes / 60)
            } else {
                format!("{minutes} min")
            };
            parts.push(format!(
                "{cores} {} busy for {busy}",
                if cores == 1 { "core" } else { "cores" }
            ));
        }
        parts.join(" · ")
    }
}

/// One process's last CPU reading.
#[derive(Clone, Copy, Debug)]
struct Reading {
    at_ms: i64,
    cpu_ms: u64,
    busy_since: Option<i64>,
    pct: f64,
}

/// Each process's CPU over time, by `(pid, start)`: when it has been
/// several cores busy since, without a break.
#[derive(Debug, Default)]
pub struct CpuWatch {
    seen: HashMap<(u32, i64), Reading>,
}

impl CpuWatch {
    /// Notes one process's CPU time (ms, the kernel's count) at `now_ms`;
    /// returns since when it has been at or over `limit_pct` without a
    /// break, and its last average, when it has.
    pub fn note(
        &mut self,
        identity: (u32, i64),
        cpu_ms: u64,
        now_ms: i64,
        limit_pct: f64,
    ) -> Option<(i64, f64)> {
        let Some(last) = self.seen.get_mut(&identity) else {
            self.seen.insert(
                identity,
                Reading {
                    at_ms: now_ms,
                    cpu_ms,
                    busy_since: None,
                    pct: 0.0,
                },
            );
            return None;
        };
        let span = now_ms - last.at_ms;
        if cpu_ms == last.cpu_ms {
            // The table read nothing new, or it used no CPU: a long
            // enough wait with no change is a break.
            if span >= STALE_MS {
                *last = Reading {
                    at_ms: now_ms,
                    cpu_ms,
                    busy_since: None,
                    pct: 0.0,
                };
            }
        } else if span >= MIN_SPAN_MS {
            #[allow(
                clippy::cast_precision_loss,
                reason = "ms counts, far inside f64's exact range"
            )]
            let pct = cpu_ms.saturating_sub(last.cpu_ms) as f64 / span as f64 * 100.0;
            let busy_since = (pct >= limit_pct).then(|| last.busy_since.unwrap_or(last.at_ms));
            *last = Reading {
                at_ms: now_ms,
                cpu_ms,
                busy_since,
                pct,
            };
        }
        let last = self.seen.get(&identity)?;
        last.busy_since
            .filter(|since| now_ms - since >= CPU_SUSTAIN_MS)
            .map(|since| (since, last.pct))
    }

    /// Forgets the processes not noted at `now_ms` (they ended).
    pub fn keep_only(&mut self, alive: &dyn Fn(&(u32, i64)) -> bool) {
        self.seen.retain(|identity, _| alive(identity));
    }

    /// How many processes it follows.
    #[must_use]
    pub fn len(&self) -> usize {
        self.seen.len()
    }

    /// It follows none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.seen.is_empty()
    }
}

/// The outsized processes among `facts` (pid → its facts), not AI
/// Juggler's own (`own_pid`), noting each one's CPU in `watch`.
#[must_use]
pub(crate) fn find(
    facts: &HashMap<u32, juggler_supervisor::ProcessFacts>,
    watch: &mut CpuWatch,
    limits: Limits,
    own_pid: u32,
    now_ms: i64,
) -> HashMap<(u32, i64), Outsized> {
    let mut out = HashMap::new();
    for (pid, fact) in facts {
        if *pid <= 1 || *pid == own_pid || fact.zombie {
            continue;
        }
        let identity = (*pid, fact.start_time);
        let cpu = watch.note(identity, fact.cpu_time_ms, now_ms, limits.cpu_pct);
        let memory = fact.rss_bytes > limits.rss_bytes;
        if !memory && cpu.is_none() {
            continue;
        }
        out.insert(
            identity,
            Outsized {
                rss_bytes: if memory { fact.rss_bytes } else { 0 },
                cpu_since_ms: cpu.map(|(since, _)| since),
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "clamped to 0..=1e6 first"
                )]
                cpu_pct: cpu.map_or(0, |(_, pct)| pct.clamp(0.0, 1.0e6) as u32),
            },
        );
    }
    watch.keep_only(&|identity| {
        facts
            .get(&identity.0)
            .is_some_and(|fact| fact.start_time == identity.1)
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    #[test]
    fn the_memory_line_is_ten_gib_or_fifteen_percent_whichever_is_lower() {
        assert_eq!(
            Limits::of(128 * GIB, 16).rss_bytes,
            10 * GIB,
            "a big Mac: the cap"
        );
        assert_eq!(Limits::of(64 * GIB, 12).rss_bytes, 64 * GIB / 100 * 15);
        assert_eq!(
            Limits::of(16 * GIB, 8).rss_bytes,
            16 * GIB / 100 * 15,
            "2.4 GB"
        );
        assert_eq!(
            Limits::of(0, 0).rss_bytes,
            10 * GIB,
            "not measured yet: the cap"
        );
    }

    #[test]
    fn the_cpu_line_is_four_cores_or_half_a_small_mac() {
        assert!((Limits::of(0, 16).cpu_pct - 400.0).abs() < f64::EPSILON);
        assert!((Limits::of(0, 6).cpu_pct - 300.0).abs() < f64::EPSILON);
        assert!((Limits::of(0, 2).cpu_pct - 100.0).abs() < f64::EPSILON);
        assert!((Limits::of(0, 0).cpu_pct - 400.0).abs() < f64::EPSILON);
    }

    /// A reading a minute apart, 4.5 cores busy each time.
    fn busy_for(
        watch: &mut CpuWatch,
        minutes: i64,
        from_ms: i64,
        cpu_ms: u64,
    ) -> (Option<(i64, f64)>, u64) {
        let mut cpu = cpu_ms;
        let mut last = None;
        for minute in 1..=minutes {
            cpu += 270_000; // 4.5 cores × 60 s
            last = watch.note((7, 1), cpu, from_ms + minute * 60_000, 400.0);
        }
        (last, cpu)
    }

    #[test]
    fn several_cores_for_ten_minutes_without_a_break_is_outsized() {
        let mut watch = CpuWatch::default();
        assert_eq!(watch.note((7, 1), 0, 0, 400.0), None, "first reading");
        let (nine, cpu) = busy_for(&mut watch, 9, 0, 0);
        assert_eq!(nine, None, "nine minutes: a long build, not yet");
        let (ten, _) = busy_for(&mut watch, 1, 9 * 60_000, cpu);
        let (since, pct) = ten.expect("ten minutes");
        assert_eq!(since, 0);
        assert!((pct - 450.0).abs() < 0.01);
    }

    #[test]
    fn a_break_starts_the_clock_again_and_a_stale_table_is_no_break() {
        let mut watch = CpuWatch::default();
        watch.note((7, 1), 0, 0, 400.0);
        let (_, cpu) = busy_for(&mut watch, 6, 0, 0);
        // The table read nothing new for 40 s: no break.
        assert_eq!(watch.note((7, 1), cpu, 6 * 60_000 + 40_000, 400.0), None);
        // A quiet minute: one core.
        let cpu = cpu + 60_000;
        watch.note((7, 1), cpu, 7 * 60_000, 400.0);
        let (after, _) = busy_for(&mut watch, 9, 7 * 60_000, cpu);
        assert_eq!(after, None, "nine busy minutes since the break");
        // No change at all for 90 s: it used nothing, a break too.
        let mut idle = CpuWatch::default();
        idle.note((8, 1), 5, 0, 400.0);
        idle.note((8, 1), 5, 95_000, 400.0);
        assert!(idle.seen[&(8, 1)].busy_since.is_none());
    }

    #[test]
    fn the_words_say_how_big_and_how_long() {
        let memory = Outsized {
            rss_bytes: 27 * GIB,
            ..Outsized::default()
        };
        assert_eq!(memory.words(0), "Using 27 GB of memory");
        let cpu = Outsized {
            cpu_since_ms: Some(0),
            cpu_pct: 420,
            ..Outsized::default()
        };
        assert_eq!(cpu.words(12 * 60_000), "4 cores busy for 12 min");
        assert_eq!(cpu.words(3 * 3_600_000), "4 cores busy for 3 h");
        let extreme = Outsized {
            rss_bytes: 60 * GIB,
            cpu_since_ms: Some(0),
            cpu_pct: 100,
        };
        assert_eq!(
            extreme.words(10 * 60_000),
            "Using 60 GB of memory · 1 core busy for 10 min"
        );
    }

    #[test]
    fn find_flags_big_ones_and_forgets_ended_ones() {
        use juggler_supervisor::ProcessFacts;
        let fact = |rss: u64, start: i64| ProcessFacts {
            rss_bytes: rss,
            start_time: start,
            name: "p".into(),
            ..ProcessFacts::default()
        };
        let mut facts = HashMap::from([
            (10, fact(27 * GIB, 100)),
            (11, fact(GIB, 100)),
            (99, fact(40 * GIB, 100)), // AI Juggler itself
            (1, fact(30 * GIB, 1)),
        ]);
        let mut watch = CpuWatch::default();
        let limits = Limits::of(64 * GIB, 12);
        let found = find(&facts, &mut watch, limits, 99, 1_000);
        assert_eq!(found.len(), 1);
        assert_eq!(found[&(10, 100)].rss_bytes, 27 * GIB);
        assert_eq!(watch.len(), 2, "launchd and AI Juggler aren't followed");
        facts.remove(&11);
        let _ = find(&facts, &mut watch, limits, 99, 3_000);
        assert_eq!(watch.len(), 1, "the ended one is forgotten");
    }
}
