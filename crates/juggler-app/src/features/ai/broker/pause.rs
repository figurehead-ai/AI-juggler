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
//! **The duty cycle** (the idle-CPU budget): after a lane 4 generation,
//! lane 4 rests three times as long as it took (at most 25 % of wall time
//! on the model); after a lane 3 one, lane 3 rests as long (at most 50 %).
//! A rest ends early for nothing.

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

/// The duty cycle's rests, in milliseconds on the broker's clock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rest {
    attention_until: u64,
    background_until: u64,
}

impl Rest {
    /// No rest.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            attention_until: 0,
            background_until: 0,
        }
    }

    /// After a generation of `lane` that ran `ran_ms`, ending at `now_ms`:
    /// lane 4 rests three times as long, lane 3 as long; lanes 1 and 2
    /// never rest.
    pub fn after(&mut self, lane: Lane, ran_ms: u64, now_ms: u64) {
        match lane {
            Lane::Interactive | Lane::Agent => {}
            Lane::Attention => {
                self.attention_until = now_ms.saturating_add(ran_ms);
            }
            Lane::Background => {
                self.background_until = now_ms.saturating_add(ran_ms.saturating_mul(3));
            }
        }
    }

    /// Whether `lane` rests at `now_ms`.
    #[must_use]
    pub const fn resting(self, lane: Lane, now_ms: u64) -> bool {
        match lane {
            Lane::Interactive | Lane::Agent => false,
            Lane::Attention => now_ms < self.attention_until,
            Lane::Background => now_ms < self.background_until,
        }
    }

    /// When the next rest still running at `now_ms` ends (the actor wakes
    /// then).
    #[must_use]
    pub fn next_end(self, now_ms: u64) -> Option<u64> {
        [self.attention_until, self.background_until]
            .into_iter()
            .filter(|&until| until > now_ms)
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

    #[test]
    fn the_duty_cycle_rests_lane_four_three_times_and_lane_three_once() {
        let mut rest = Rest::new();
        rest.after(Lane::Background, 1_000, 10_000);
        assert!(rest.resting(Lane::Background, 12_999));
        assert!(!rest.resting(Lane::Background, 13_000));
        assert!(!rest.resting(Lane::Attention, 11_000));
        assert_eq!(rest.next_end(10_000), Some(13_000));
        rest.after(Lane::Attention, 2_000, 20_000);
        assert!(rest.resting(Lane::Attention, 21_999));
        assert!(!rest.resting(Lane::Attention, 22_000));
        // Lanes 1 and 2 never rest.
        rest.after(Lane::Interactive, 5_000, 30_000);
        rest.after(Lane::Agent, 5_000, 30_000);
        assert!(!rest.resting(Lane::Interactive, 30_001));
        assert!(!rest.resting(Lane::Agent, 30_001));
        assert_eq!(rest.next_end(30_000), None);
    }

    /// Over a long run of back-to-back lane 4 generations, the model is
    /// busy at most a quarter of the wall time; lane 3 at most half.
    #[test]
    fn the_duty_cycle_keeps_the_budget() {
        for (lane, most) in [(Lane::Background, 0.25), (Lane::Attention, 0.5)] {
            let mut rest = Rest::new();
            let (mut now, mut busy) = (0_u64, 0_u64);
            for n in 0..200_u64 {
                while rest.resting(lane, now) {
                    now += 1;
                }
                let ran = 500 + (n * 37) % 1_500;
                now += ran;
                busy += ran;
                rest.after(lane, ran, now);
            }
            // The last generation's rest is part of its wall time.
            while rest.resting(lane, now) {
                now += 1;
            }
            #[allow(clippy::cast_precision_loss, reason = "a test's ratio")]
            let share = busy as f64 / now as f64;
            assert!(share <= most + 1e-9, "{lane:?}: {share}");
        }
    }
}
