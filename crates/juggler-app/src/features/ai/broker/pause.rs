//! ADR-0041 §6: lanes 3 and 4 paused while the Mac is busy, and their
//! duty cycle. **Pure** over facts the machine monitor already reads
//! (`machine_health`); now is passed in.
//!
//! | Fact | Lane 3 | Lane 4 |
//! |---|---|---|
//! | Low Power Mode, or the low-battery warning | paused | paused |
//! | On battery below 20 % | runs | paused |
//! | Thermal Serious | runs | paused |
//! | Thermal Critical | paused | paused |
//! | Memory pressure Warning | runs (Apple); paused (local model) | paused |
//! | Memory pressure Critical | paused | paused |
//! | Other work's CPU over 50 % of all cores, over the last minute | runs | paused, resumes below 35 % |
//!
//! Lanes 1 and 2 never pause for these facts. A fact the OS can't say
//! (`None`) reads as fine, never as paused for good (D-52).
//!
//! **The duty cycle** (the idle-CPU budget, ADR-0041 §6 and its
//! amendment): it limits sustained load, not a burst. Each of lanes 3 and
//! 4 holds a bucket of model time: up to [`BURST_ALLOWANCE`] runs back to
//! back, and the bucket refills at the lane's duty rate while the lane
//! waits (lane 4 one second per three of wall time, so at most 25 % of
//! wall time on the model past the allowance; lane 3 one per one, at most
//! 50 %). A lane whose bucket is spent rests until it holds some again; a
//! rest ends early for nothing. The pauses above apply first.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::Lane;

/// Lane 4 pauses on battery below this charge.
pub const BATTERY_FLOOR_PERCENT: u8 = 20;

/// Lane 4 pauses when other work's CPU is over this share of all cores.
pub const BUSY_ABOVE_PERCENT: f64 = 50.0;

/// A busy pause ends when other work's CPU is below this share.
pub const BUSY_UNTIL_PERCENT: f64 = 35.0;

/// The OS thermal state, as the pause reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Thermal {
    /// No throttling, or slightly warm.
    #[default]
    Fine,
    /// The OS is slowing things down to cool off.
    Serious,
    /// Heavily throttled.
    Critical,
}

/// The kernel's memory pressure, as the pause reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Memory {
    /// Normal.
    #[default]
    Fine,
    /// Compressing and swapping to keep up.
    Warning,
    /// Out of room.
    Critical,
}

/// The facts the pause reads. `None` and the defaults are "fine".
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Facts {
    /// Low Power Mode is on.
    pub low_power: bool,
    /// The OS low-battery warning is up.
    pub battery_low: bool,
    /// Running on battery.
    pub on_battery: bool,
    /// The battery's charge, when the OS says.
    pub battery_percent: Option<u8>,
    /// The thermal state.
    pub thermal: Thermal,
    /// The memory pressure.
    pub memory: Memory,
    /// Other work's CPU, percent of all cores over the last minute,
    /// sampled only while no generation of ours ran; `None` unknown.
    pub other_cpu_percent: Option<f64>,
}

/// Why a lane waits: a code the window says in its own words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum PauseWhy {
    /// Low Power Mode, or the low-battery warning.
    LowPower,
    /// On battery, low.
    Battery,
    /// The Mac is too hot.
    TooHot,
    /// Memory is short.
    Memory,
    /// Other work keeps the Mac busy.
    BusyMac,
}

impl PauseWhy {
    /// Its code in the logs.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::LowPower => "low_power",
            Self::Battery => "battery",
            Self::TooHot => "too_hot",
            Self::Memory => "memory",
            Self::BusyMac => "busy_mac",
        }
    }
}

/// The pause's memory between readings: whether lane 4 is in a busy
/// pause (it resumes only below [`BUSY_UNTIL_PERCENT`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pause {
    busy: bool,
}

impl Pause {
    /// Nothing paused.
    #[must_use]
    pub const fn new() -> Self {
        Self { busy: false }
    }

    /// Reads new facts: the busy pause starts above
    /// [`BUSY_ABOVE_PERCENT`] and ends below [`BUSY_UNTIL_PERCENT`]; an
    /// unknown reading ends it.
    pub fn read(&mut self, facts: &Facts) {
        self.busy = match facts.other_cpu_percent {
            None => false,
            Some(cpu) if cpu > BUSY_ABOVE_PERCENT => true,
            Some(cpu) if cpu < BUSY_UNTIL_PERCENT => false,
            Some(_) => self.busy,
        };
    }

    /// Whether other work keeps the Mac busy now.
    #[must_use]
    pub const fn busy(self) -> bool {
        self.busy
    }

    /// Why `lane` waits now, for a model the local engine runs when
    /// `local`; `None` when it may run.
    #[must_use]
    pub fn why(self, lane: Lane, local: bool, facts: &Facts) -> Option<PauseWhy> {
        let four = match lane {
            Lane::Interactive | Lane::Agent => return None,
            Lane::Attention => false,
            Lane::Background => true,
        };
        if facts.low_power || facts.battery_low {
            return Some(PauseWhy::LowPower);
        }
        match facts.thermal {
            Thermal::Critical => return Some(PauseWhy::TooHot),
            Thermal::Serious if four => return Some(PauseWhy::TooHot),
            Thermal::Serious | Thermal::Fine => {}
        }
        match facts.memory {
            Memory::Critical => return Some(PauseWhy::Memory),
            Memory::Warning if four || local => return Some(PauseWhy::Memory),
            Memory::Warning | Memory::Fine => {}
        }
        if four
            && facts.on_battery
            && facts
                .battery_percent
                .is_some_and(|p| p < BATTERY_FLOOR_PERCENT)
        {
            return Some(PauseWhy::Battery);
        }
        if four && self.busy {
            return Some(PauseWhy::BusyMac);
        }
        None
    }
}

/// Lanes 3 and 4 each run this much model time back to back before their
/// duty rate holds them (a burst of feed lines after a pool's round runs
/// at full speed; only a backlog past it rests).
pub const BURST_ALLOWANCE: Duration = Duration::from_secs(60);

/// Lane 4 waits three wall milliseconds for each millisecond of model
/// time it earns back (at most 25 % of wall time past the allowance).
pub const BACKGROUND_WAIT_PER_MS: u64 = 3;

/// Lane 3 waits one wall millisecond for each (at most 50 %).
pub const ATTENTION_WAIT_PER_MS: u64 = 1;

/// One lane's bucket. Its credit is counted in milliseconds of waiting
/// (model time × `per`), so the refill is one per wall millisecond and
/// everything stays in whole numbers; a generation that runs past what
/// was left leaves it below zero (the rest pays it back).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bucket {
    /// The credit at `at_ms`.
    credit: i64,
    /// When `credit` was last brought up to date: the end of the lane's
    /// last generation.
    at_ms: u64,
    /// Wall milliseconds per millisecond of model time.
    per: u64,
}

impl Bucket {
    /// The most credit a bucket of `per` holds: [`BURST_ALLOWANCE`] of
    /// model time.
    const fn most(per: u64) -> i64 {
        #[allow(
            clippy::cast_possible_wrap,
            clippy::cast_possible_truncation,
            reason = "BURST_ALLOWANCE in milliseconds times 3 is 180 000"
        )]
        let most = (BURST_ALLOWANCE.as_millis() as u64 * per) as i64;
        most
    }

    const fn full(per: u64) -> Self {
        Self {
            credit: Self::most(per),
            at_ms: 0,
            per,
        }
    }

    /// The credit at `now_ms`, refilled one per wall millisecond since
    /// `at_ms`, up to full.
    fn at(self, now_ms: u64) -> i64 {
        let waited = i64::try_from(now_ms.saturating_sub(self.at_ms)).unwrap_or(i64::MAX);
        self.credit.saturating_add(waited).min(Self::most(self.per))
    }

    /// A generation of `ran_ms` ended at `now_ms`: the credit refills up
    /// to its start only (the lane's own generation earns nothing), then
    /// pays for it.
    fn spend(&mut self, ran_ms: u64, now_ms: u64) {
        let began = now_ms.saturating_sub(ran_ms).max(self.at_ms);
        let cost = i64::try_from(ran_ms.saturating_mul(self.per)).unwrap_or(i64::MAX);
        self.credit = self.at(began).saturating_sub(cost);
        self.at_ms = now_ms.max(self.at_ms);
    }

    /// When the credit is above zero again, seen at `now_ms` (`None`
    /// when it already is).
    fn rests_until(self, now_ms: u64) -> Option<u64> {
        if self.at(now_ms) > 0 {
            return None;
        }
        let owed = u64::try_from(self.credit.saturating_neg()).unwrap_or(0);
        Some(self.at_ms.saturating_add(owed).saturating_add(1))
    }
}

/// The duty cycle's buckets, on the broker's clock (milliseconds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rest {
    attention: Bucket,
    background: Bucket,
}

impl Default for Rest {
    fn default() -> Self {
        Self::new()
    }
}

impl Rest {
    /// Both buckets full: the first burst runs at full speed.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            attention: Bucket::full(ATTENTION_WAIT_PER_MS),
            background: Bucket::full(BACKGROUND_WAIT_PER_MS),
        }
    }

    const fn bucket(&self, lane: Lane) -> Option<&Bucket> {
        match lane {
            Lane::Interactive | Lane::Agent => None,
            Lane::Attention => Some(&self.attention),
            Lane::Background => Some(&self.background),
        }
    }

    /// After a generation of `lane` that ran `ran_ms`, ending at `now_ms`:
    /// lanes 3 and 4 pay for it from their bucket; lanes 1 and 2 never
    /// rest.
    pub fn after(&mut self, lane: Lane, ran_ms: u64, now_ms: u64) {
        let bucket = match lane {
            Lane::Interactive | Lane::Agent => return,
            Lane::Attention => &mut self.attention,
            Lane::Background => &mut self.background,
        };
        bucket.spend(ran_ms, now_ms);
    }

    /// Whether `lane` rests at `now_ms`: its bucket is spent.
    #[must_use]
    pub fn resting(self, lane: Lane, now_ms: u64) -> bool {
        self.bucket(lane)
            .is_some_and(|bucket| bucket.rests_until(now_ms).is_some())
    }

    /// When the next rest still running at `now_ms` ends (the actor wakes
    /// then).
    #[must_use]
    pub fn next_end(self, now_ms: u64) -> Option<u64> {
        [self.attention, self.background]
            .into_iter()
            .filter_map(|bucket| bucket.rests_until(now_ms))
            .min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row of the table: the facts, lane 3 (Apple), lane 3 (local),
    /// lane 4.
    type Row = (Facts, Option<PauseWhy>, Option<PauseWhy>, Option<PauseWhy>);

    fn fine() -> Facts {
        Facts::default()
    }

    /// Each row of ADR-0041 §6's table: (facts, lane 3 Apple, lane 3
    /// local, lane 4).
    #[test]
    fn busy_mac_pauses_lanes_three_and_four() {
        let low_power = Facts {
            low_power: true,
            ..fine()
        };
        let battery_warning = Facts {
            battery_low: true,
            ..fine()
        };
        let low_battery = Facts {
            on_battery: true,
            battery_percent: Some(19),
            ..fine()
        };
        let charged_battery = Facts {
            on_battery: true,
            battery_percent: Some(20),
            ..fine()
        };
        let serious = Facts {
            thermal: Thermal::Serious,
            ..fine()
        };
        let critical = Facts {
            thermal: Thermal::Critical,
            ..fine()
        };
        let mem_warning = Facts {
            memory: Memory::Warning,
            ..fine()
        };
        let mem_critical = Facts {
            memory: Memory::Critical,
            ..fine()
        };
        let (lp, bat, hot, mem) = (
            Some(PauseWhy::LowPower),
            Some(PauseWhy::Battery),
            Some(PauseWhy::TooHot),
            Some(PauseWhy::Memory),
        );
        let rows: [Row; 9] = [
            (fine(), None, None, None),
            (low_power, lp, lp, lp),
            (battery_warning, lp, lp, lp),
            (low_battery, None, None, bat),
            (charged_battery, None, None, None),
            (serious, None, None, hot),
            (critical, hot, hot, hot),
            (mem_warning, None, mem, mem),
            (mem_critical, mem, mem, mem),
        ];
        let pause = Pause::new();
        for (facts, three_apple, three_local, four) in rows {
            assert_eq!(
                pause.why(Lane::Attention, false, &facts),
                three_apple,
                "{facts:?}"
            );
            assert_eq!(
                pause.why(Lane::Attention, true, &facts),
                three_local,
                "{facts:?}"
            );
            assert_eq!(
                pause.why(Lane::Background, false, &facts),
                four,
                "{facts:?}"
            );
            assert_eq!(pause.why(Lane::Background, true, &facts), four, "{facts:?}");
            // Lanes 1 and 2 never pause for these facts.
            for lane in [Lane::Interactive, Lane::Agent] {
                assert_eq!(pause.why(lane, true, &facts), None, "{facts:?}");
            }
        }
    }

    #[test]
    fn a_busy_mac_pauses_lane_four_until_it_falls_below_35_percent() {
        let mut pause = Pause::new();
        let cpu = |p: f64| Facts {
            other_cpu_percent: Some(p),
            ..fine()
        };
        pause.read(&cpu(50.0));
        assert_eq!(pause.why(Lane::Background, false, &cpu(50.0)), None);
        pause.read(&cpu(51.0));
        assert_eq!(
            pause.why(Lane::Background, false, &cpu(51.0)),
            Some(PauseWhy::BusyMac)
        );
        // Lane 3 runs on a busy Mac.
        assert_eq!(pause.why(Lane::Attention, false, &cpu(51.0)), None);
        // Between 35 and 50: still paused (it resumes below 35 %).
        pause.read(&cpu(40.0));
        assert!(pause.busy());
        pause.read(&cpu(34.9));
        assert!(!pause.busy());
        // An unknown reading is fine, never paused for good.
        pause.read(&cpu(80.0));
        pause.read(&Facts::default());
        assert!(!pause.busy());
    }

    const ALLOWANCE_MS: u64 = 60_000;

    /// Runs generations of `lane` back to back as the actor would (each
    /// starts the moment its lane may run), from `now`, with `idle` wall
    /// time before each; returns the end and the model time.
    fn drive(rest: &mut Rest, lane: Lane, now: u64, runs: &[(u64, u64)]) -> (u64, u64) {
        let (mut now, mut busy) = (now, 0);
        for &(idle, ran) in runs {
            now += idle;
            while rest.resting(lane, now) {
                now = rest.next_end(now).unwrap_or(now + 1);
            }
            assert!(!rest.resting(lane, now), "{lane:?} at {now}");
            now += ran;
            busy += ran;
            rest.after(lane, ran, now);
        }
        (now, busy)
    }

    #[test]
    fn a_burst_inside_the_allowance_runs_back_to_back_then_the_duty_rate_holds() {
        // Lane 4: 50 feed lines of 1.1 s (the real model's) are 55 s, inside
        // the allowance: no rest between them.
        let mut rest = Rest::new();
        let mut now = 5_000;
        for _ in 0..50 {
            assert!(!rest.resting(Lane::Background, now), "at {now}");
            now += 1_100;
            rest.after(Lane::Background, 1_100, now);
        }
        // 5 s of credit left: four more, the fifth spends it.
        for _ in 0..5 {
            assert!(!rest.resting(Lane::Background, now));
            now += 1_100;
            rest.after(Lane::Background, 1_100, now);
        }
        // Spent (0.5 s over): it rests three times that, then runs one
        // more and rests three times as long as it took.
        assert!(rest.resting(Lane::Background, now));
        assert_eq!(rest.next_end(now), Some(now + 1_500 + 1));
        now += 1_501;
        assert!(!rest.resting(Lane::Background, now));
        now += 1_000;
        rest.after(Lane::Background, 1_000, now);
        assert!(rest.resting(Lane::Background, now + 2_999));
        assert!(!rest.resting(Lane::Background, now + 3_001));
        // Lane 3 is untouched by lane 4's spending, and pays one for one.
        assert!(!rest.resting(Lane::Attention, now));
        rest.after(Lane::Attention, ALLOWANCE_MS + 2_000, now + 70_000);
        assert!(rest.resting(Lane::Attention, now + 71_999));
        assert!(!rest.resting(Lane::Attention, now + 72_001));
        // Lanes 1 and 2 never rest.
        rest.after(Lane::Interactive, 500_000, now);
        rest.after(Lane::Agent, 500_000, now);
        assert!(!rest.resting(Lane::Interactive, now));
        assert!(!rest.resting(Lane::Agent, now));
    }

    #[test]
    fn the_bucket_refills_only_while_the_lane_waits() {
        // Two 30 s generations back to back spend the whole allowance: the
        // first one's own run earned nothing back.
        let mut rest = Rest::new();
        rest.after(Lane::Background, 30_000, 30_000);
        assert!(!rest.resting(Lane::Background, 30_000));
        rest.after(Lane::Background, 30_000, 60_000);
        assert!(rest.resting(Lane::Background, 60_000));
        // Ten minutes of waiting fills it, and no further: a 60 s
        // generation then spends it all.
        assert!(!rest.resting(Lane::Background, 60_001));
        rest.after(Lane::Background, 60_000, 720_000);
        assert!(rest.resting(Lane::Background, 720_000));
        assert_eq!(rest.next_end(720_000), Some(720_001));
    }

    proptest::proptest! {
        /// Whatever the generations and the gaps between them, the model
        /// time of lane 4 is at most the allowance, plus a third of the time
        /// it waited, plus its longest run (the one that overdrew); lane 3
        /// at most the allowance plus the time it waited plus its longest.
        #[test]
        fn the_duty_cycle_keeps_the_budget(
            runs in proptest::collection::vec((0_u64..20_000, 1_u64..8_000), 1..300),
            lane_four in proptest::bool::ANY,
        ) {
            let (lane, per) = if lane_four {
                (Lane::Background, BACKGROUND_WAIT_PER_MS)
            } else {
                (Lane::Attention, ATTENTION_WAIT_PER_MS)
            };
            let mut rest = Rest::new();
            let (end, busy) = drive(&mut rest, lane, 0, &runs);
            let waited = end - busy;
            let longest = runs.iter().map(|r| r.1).max().unwrap_or(0);
            proptest::prop_assert!(
                busy * per <= ALLOWANCE_MS * per + waited + longest * per,
                "busy {busy} waited {waited}"
            );
        }

        /// A burst whose model time fits the allowance, after the lane was
        /// quiet long enough to fill it, never rests.
        #[test]
        fn a_burst_inside_the_allowance_never_rests(
            runs in proptest::collection::vec(1_u64..3_000, 1..60),
            before in proptest::collection::vec(1_u64..3_000, 0..40),
        ) {
            let mut rest = Rest::new();
            // Earlier work, its rest, then a quiet three minutes: full
            // again.
            let (mut now, _) = drive(
                &mut rest,
                Lane::Background,
                0,
                &before.iter().map(|&r| (0, r)).collect::<Vec<_>>(),
            );
            now = rest.next_end(now).unwrap_or(now) + ALLOWANCE_MS * BACKGROUND_WAIT_PER_MS;
            let mut total = 0;
            for ran in runs {
                if total + ran > ALLOWANCE_MS {
                    break;
                }
                proptest::prop_assert!(!rest.resting(Lane::Background, now), "at {now}");
                now += ran;
                total += ran;
                rest.after(Lane::Background, ran, now);
            }
        }

        /// Past the allowance, a long backlog's share of wall time on the
        /// model tends to the duty rate: over an hour of one-second lines,
        /// at most a quarter plus the allowance's share.
        #[test]
        fn a_backlog_past_the_allowance_rests_at_the_duty_rate(ran in 200_u64..4_000) {
            let mut rest = Rest::new();
            let n = usize::try_from(3_600_000 / ran).unwrap_or(1);
            let (end, busy) = drive(&mut rest, Lane::Background, 0, &vec![(0, ran); n]);
            #[allow(clippy::cast_precision_loss, reason = "a test's ratio")]
            let share = (busy - ALLOWANCE_MS - ran) as f64 / (end - ALLOWANCE_MS - ran) as f64;
            proptest::prop_assert!(share <= 0.25 + 1e-9, "{share}");
            // And it does run at that rate, not slower.
            proptest::prop_assert!(share >= 0.2, "{share}");
        }
    }
}
