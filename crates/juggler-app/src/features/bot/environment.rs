//! D-160 (AJ-E3829): the facts of now and this computer, given to Bot's
//! model on every request (the general and the grounded route), and the
//! check a reply stating one of them must pass.
//!
//! 0.5.3's Bot had only its engine's name: "what time is it" came back
//! wrong and "how much memory does this Mac have" was refused. Now every
//! request carries the local date and time (weekday, time zone and UTC
//! offset), the region (from the locale and the time zone: no location
//! permission, no network), the computer's model, chip, memory and system
//! version, AI Juggler's version, and the live CPU, memory and memory
//! pressure from AI Juggler's own monitor (`machine_health`). All read by
//! AI Juggler itself; nothing from another process (D-37).
//!
//! **Checked, never trusted:** [`check`] reads every time, weekday, month,
//! date, year, amount of memory, percentage, chip, system version and UTC
//! offset a reply states, and refuses one these facts don't hold; a reply
//! that states none of them passes untouched ("3 + 5 is 8").

use std::fmt::Write as _;
use std::sync::{Arc, OnceLock};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use juggler_platform::computer;

use super::dto::BotLang;
use crate::state::AppState;

/// D-162's `clock_env`: now and what this computer is (the time, its
/// zone, the region, the computer's model, chip, memory and system, AI
/// Juggler's version). Read by [`clock_env`].
#[derive(Clone, Debug)]
pub struct ClockEnv {
    /// Now, epoch ms.
    pub now_ms: i64,
    /// The local time zone.
    pub zone: TimeZone,
    /// The locale's identifier (`en_US`), when known.
    pub locale: Option<String>,
    /// The region's name and code ("United States", "US").
    pub region: Option<(Option<String>, String)>,
    /// The country the time zone is in ("US").
    pub zone_country: Option<String>,
    /// What this system calls the computer ("Mac").
    pub noun: &'static str,
    /// The computer's model, chip, memory and system.
    pub computer: computer::Facts,
    /// AI Juggler's version.
    pub app_version: String,
}

/// One disk in use and its free space.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiskStatus {
    /// The volume's name.
    pub name: String,
    /// Total bytes.
    pub total_bytes: u64,
    /// Bytes free.
    pub available_bytes: u64,
}

/// D-162's `machine_status`: how the computer is doing now, from AI
/// Juggler's own monitor (`machine_health`). Read by [`machine_status`];
/// all `None` (and no disks) before the monitor's first sample.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MachineStatus {
    /// The whole computer's CPU now, percent of all cores.
    pub cpu_pct: Option<f64>,
    /// Memory in use now, bytes.
    pub memory_used: Option<u64>,
    /// The system's memory pressure (`normal`, `warning`, `critical`).
    pub pressure: Option<String>,
    /// The monitor's summary ("Plenty of room").
    pub room: Option<String>,
    /// The disks in use.
    pub disks: Vec<DiskStatus>,
    /// 0.5.7: the system's thermal state (`nominal`, `fair`, `serious`,
    /// `critical`), where it says.
    pub thermal: Option<String>,
    /// 0.5.7: the processes on the Processes page using the most CPU now,
    /// the most first: each name and its percent of one core.
    pub heaviest: Vec<(String, f64)>,
    /// 0.5.7 (final bank, must 37): the processes left behind, by the
    /// session that left them: its name, how many, and their memory.
    pub left_behind: Vec<(String, u32, u64)>,
}

/// The facts of now and this computer, as one request carries them.
#[derive(Clone, Debug)]
pub struct Environment {
    /// Now and what the computer is.
    pub clock: ClockEnv,
    /// How the computer is doing.
    pub machine: MachineStatus,
}

const GIB: f64 = 1_073_741_824.0;

/// The nouns the computer's own line ("This Mac: model …, 96 GB of
/// memory") is spoken of with, per language code: a line of it is read
/// with them (bot-v3 §3.6, the reviewer's ruling (a): "I don't have memory
/// details for the machine" resolves to it).
pub const MACHINE_NOUNS: &[(&str, &[&str])] = &[
    ("en", &["machine", "computer", "mac", "memory", "ram"]),
    (
        "de",
        &["rechner", "computer", "mac", "speicher", "arbeitsspeicher"],
    ),
];

/// Whether `line` is the computer's own line ("This Mac: …"), as
/// [`Environment::clock_lines`] writes it.
#[must_use]
pub fn is_machine_line(line: &str) -> bool {
    let t = line.trim_start_matches(['-', ' ']);
    t.strip_prefix("This ").is_some_and(|rest| {
        rest.split_once(':')
            .is_some_and(|(noun, _)| !noun.is_empty() && noun.chars().all(char::is_alphanumeric))
    })
}

/// The computer's facts, read once: they don't change while the app runs.
fn computer_facts() -> &'static computer::Facts {
    static FACTS: OnceLock<computer::Facts> = OnceLock::new();
    FACTS.get_or_init(computer::facts)
}

/// The locale, read once (a report's reader's language reads it too).
pub(crate) fn locale() -> Option<&'static computer::Locale> {
    static LOCALE: OnceLock<Option<computer::Locale>> = OnceLock::new();
    LOCALE.get_or_init(computer::locale).as_ref()
}

/// D-162's `clock_env` (AJ-E3829, D-160): now, at `now_ms` (the records'
/// clock), in the local zone, with the region and the computer's facts.
/// No permission, no network, no other process is read.
#[must_use]
pub fn clock_env(now_ms: i64) -> ClockEnv {
    let zone = crate::features::schedule::zone::local();
    let locale = locale().cloned();
    let zone_country = zone.iana_name().and_then(|name| {
        juggler_platform::system::zone_table()
            .and_then(|table| computer::zone_country(name, &table))
    });
    ClockEnv {
        now_ms,
        zone,
        region: locale
            .as_ref()
            .and_then(|l| l.region_code.clone().map(|c| (l.region_name.clone(), c))),
        locale: locale.map(|l| l.id),
        zone_country,
        noun: juggler_platform::system::computer_noun().0,
        computer: computer_facts().clone(),
        app_version: env!("CARGO_PKG_VERSION").to_owned(),
    }
}

/// The monitor's summary with its cause, as This Mac's line names it
/// ("Getting tight (swap almost full)"): the words alone read as a claim
/// about memory beside "pressure normal" (the coordinating session's read
/// of the real-model report, 2026-11-30); with the cause, the facts never
/// carry two readings that seem to disagree.
#[must_use]
pub fn room_line(words: &str, cause: Option<&str>) -> String {
    match cause {
        Some(cause) if !cause.is_empty() => format!("{words} ({cause})"),
        _ => words.to_owned(),
    }
}

/// D-162's `machine_status` (AJ-E3829, D-160): the CPU, memory, pressure
/// and disks from AI Juggler's own monitor, as This Mac shows them.
#[must_use]
pub fn machine_status(state: &Arc<AppState>) -> MachineStatus {
    // The final bank (must 37: "fans are going nuts" ranked This Mac's
    // load, and its line was empty): the Processes page's facts are
    // known before the health monitor's first sample (right after
    // launch, and in the harness), so they never wait on it.
    let graph = state.processes.graph();
    let processes = MachineStatus {
        heaviest: heaviest(&graph),
        left_behind: left_behind(&graph),
        ..MachineStatus::default()
    };
    let Some(health) = crate::machine_health::machine_health_impl(state)
        .ok()
        .filter(|h| h.sampled)
    else {
        return processes;
    };
    MachineStatus {
        cpu_pct: health.cpu_pct,
        memory_used: health.memory_used,
        pressure: health.pressure,
        room: Some(room_line(
            &health.summary.words,
            health.summary.cause.as_deref(),
        )),
        disks: health
            .volumes
            .into_iter()
            .map(|v| DiskStatus {
                name: v.name,
                total_bytes: v.total_bytes,
                available_bytes: v.available_bytes,
            })
            .collect(),
        thermal: health.thermal,
        ..processes
    }
}

/// The processes left behind (closed sessions' still running), by the
/// session that left them, the most memory first.
fn left_behind(graph: &crate::features::processes::model::Graph) -> Vec<(String, u32, u64)> {
    use crate::features::processes::model::ProcState;
    let mut out: Vec<(String, u32, u64)> = graph
        .apps
        .iter()
        .flat_map(|app| app.sessions.iter())
        .filter_map(|session| {
            let left: Vec<_> = session
                .processes
                .iter()
                .filter(|p| !p.role.ours_internal())
                .filter(|p| matches!(p.state, ProcState::LeftBehind | ProcState::LeftBehindClosed))
                .collect();
            let count = u32::try_from(left.len()).ok().filter(|n| *n > 0)?;
            Some((
                session.title.clone(),
                count,
                left.iter().map(|p| p.rss_bytes).sum(),
            ))
        })
        .collect();
    out.sort_by_key(|(_, _, bytes)| std::cmp::Reverse(*bytes));
    out
}

/// How many of the heaviest processes are named.
const HEAVIEST: usize = 3;

/// The Processes page's processes using the most CPU now (AI Juggler's
/// own helpers left out), the most first, those using any.
fn heaviest(graph: &crate::features::processes::model::Graph) -> Vec<(String, f64)> {
    let mut all: Vec<(String, f64)> = super::world::shown_processes(graph)
        .filter_map(|node| {
            node.cpu_pct
                .filter(|c| *c >= 1.0)
                .map(|c| (node.name.clone(), c))
        })
        .collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    all.truncate(HEAVIEST);
    all
}

impl Environment {
    /// Reads the facts now, at `now_ms` (the records' clock).
    #[must_use]
    pub fn gather(state: &Arc<AppState>, now_ms: i64) -> Self {
        Self {
            clock: clock_env(now_ms),
            machine: machine_status(state),
        }
    }

    /// 0.5.6: the local zone's whole hours from UTC now, so a record's
    /// time reads in the same clock as the line of now.
    #[must_use]
    pub fn offset_hours(&self) -> Option<i64> {
        self.local()
            .map(|local| i64::from(local.offset().seconds()).div_euclid(3600))
    }

    /// The local date and time now.
    fn local(&self) -> Option<jiff::Zoned> {
        Timestamp::from_millisecond(self.clock.now_ms)
            .ok()
            .map(|t| t.to_zoned(self.clock.zone.clone()))
    }

    /// Physical memory in GB (the system's binary gigabytes, as it shows
    /// them: "48 GB").
    fn memory_total_gb(&self) -> Option<f64> {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a memory size in GB, shown rounded"
        )]
        self.clock.computer.memory_bytes.map(|b| b as f64 / GIB)
    }

    fn memory_used_gb(&self) -> Option<f64> {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a memory size in GB, shown rounded"
        )]
        self.machine.memory_used.map(|b| b as f64 / GIB)
    }

    fn memory_used_pct(&self) -> Option<f64> {
        Some(self.memory_used_gb()? / self.memory_total_gb().filter(|t| *t > 0.0)? * 100.0)
    }

    /// The facts as the model reads them, in `lang`'s day and month names.
    #[must_use]
    pub fn block(&self, lang: BotLang) -> String {
        let mut out = String::from(
            "Facts about now and this computer (read by AI Juggler just now; they are true; use them when the message asks):\n",
        );
        out.push_str(&self.clock_lines(lang));
        out.push_str(&self.machine_lines());
        out.trim_end().to_owned()
    }

    /// Bot v3 §3.1: the `<now>` block's clock lines, the date and time,
    /// then the zone, one a line (never joined by "; "), without the
    /// facts' `- `.
    #[must_use]
    pub fn now_lines(&self, lang: BotLang) -> String {
        self.clock_lines(lang)
            .lines()
            .filter(|l| l.starts_with("- Now") || l.starts_with("- Time zone"))
            .map(|l| l.trim_start_matches("- ").to_owned())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// ADR-0040 §3.4's `clock_env` facts, one `- ` line each: now, the
    /// zone, the region, this computer and AI Juggler's version.
    #[must_use]
    pub fn clock_lines(&self, lang: BotLang) -> String {
        let mut out = String::new();
        if let Some(local) = self.local() {
            let (hour12, ampm) = twelve(local.hour());
            let _ = writeln!(
                out,
                "- Now: {}, {} {} {}, {hour12}:{:02} {ampm}",
                weekday_name(local.weekday(), lang),
                local.day(),
                month_name(local.month(), lang),
                local.year(),
                local.minute(),
            );
            let offset = local.offset().seconds();
            let _ = writeln!(
                out,
                "- Time zone: {}, UTC{}",
                self.clock.zone.iana_name().unwrap_or("UTC"),
                offset_words(offset)
            );
        }
        if let Some((name, code)) = &self.clock.region {
            let name = name.as_deref().unwrap_or(code);
            let _ = write!(
                out,
                "- Region: {name} ({code}), from the language and region settings"
            );
            if let Some(country) = &self.clock.zone_country {
                let _ = write!(out, "; the time zone is in {country}");
            }
            out.push('\n');
        } else if let Some(country) = &self.clock.zone_country {
            let _ = writeln!(out, "- Region: the time zone is in {country}");
        }
        let mut machine = Vec::new();
        if let Some(model) = &self.clock.computer.model {
            machine.push(format!("model {model}"));
        }
        if let Some(chip) = &self.clock.computer.chip {
            machine.push(format!("{chip} chip"));
        }
        if let Some(gb) = self.memory_total_gb() {
            machine.push(format!("{} GB of memory", gb.round()));
        }
        if let Some(system) = &self.clock.computer.system {
            machine.push(system.clone());
        }
        if !machine.is_empty() {
            let _ = writeln!(out, "- This {}: {}", self.clock.noun, machine.join(", "));
        }
        let _ = writeln!(
            out,
            "- AI Juggler, this app (not you, the model): version {}",
            self.clock.app_version
        );
        out
    }

    /// ADR-0040 §3.4's `machine_status` facts, one `- ` line each: how
    /// the computer is doing now (CPU, memory and its pressure, the
    /// monitor's summary) and its disks.
    #[must_use]
    pub fn machine_lines(&self) -> String {
        let mut out = String::new();
        let mut now = Vec::new();
        if let Some(cpu) = self.machine.cpu_pct {
            now.push(format!("CPU {}% of all cores", cpu.round()));
        }
        if let (Some(used), Some(total)) = (self.memory_used_gb(), self.memory_total_gb()) {
            now.push(format!(
                "memory {used:.1} GB of {} GB in use ({}%)",
                total.round(),
                self.memory_used_pct().unwrap_or_default().round()
            ));
        }
        if let Some(pressure) = &self.machine.pressure {
            now.push(format!("memory pressure {pressure}"));
        }
        if let Some(room) = &self.machine.room {
            now.push(format!("AI Juggler's summary: {room}"));
        }
        // Bot v3 (principle 2): one fact a line, never "; "-joined (each a
        // fact of its own for the machine tool too).
        for fact in &now {
            let _ = writeln!(out, "- Right now: {fact}");
        }
        let disks: Vec<String> = self
            .machine
            .disks
            .iter()
            .map(|d| {
                format!(
                    "{} {} GB free of {} GB",
                    d.name,
                    gb_decimal(d.available_bytes).round(),
                    gb_decimal(d.total_bytes).round()
                )
            })
            .collect();
        for disk in &disks {
            let _ = writeln!(out, "- Disk: {disk}");
        }
        out
    }

    /// This computer's memory in all, as a `- ` line (the
    /// `machine_status` tool's first line: "how much memory" is answered
    /// with it and the pressure).
    #[must_use]
    pub fn memory_line(&self) -> Option<String> {
        self.memory_total_gb().map(|gb| {
            format!(
                "- This {}'s memory: {} GB in all\n",
                self.clock.noun,
                gb.round()
            )
        })
    }
}

/// Bytes as decimal GB, as the system shows a disk's size.
fn gb_decimal(bytes: u64) -> f64 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a disk size in GB, shown rounded"
    )]
    let gb = bytes as f64 / 1e9;
    gb
}

const fn twelve(hour: i8) -> (i8, &'static str) {
    match hour {
        0 => (12, "AM"),
        1..=11 => (hour, "AM"),
        12 => (12, "PM"),
        _ => (hour - 12, "PM"),
    }
}

fn offset_words(seconds: i32) -> String {
    let sign = if seconds < 0 { '-' } else { '+' };
    let minutes = seconds.unsigned_abs() / 60;
    format!("{sign}{:02}:{:02}", minutes / 60, minutes % 60)
}

const WEEKDAYS_EN: [&str; 7] = [
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];
const WEEKDAYS_DE: [&str; 7] = [
    "montag",
    "dienstag",
    "mittwoch",
    "donnerstag",
    "freitag",
    "samstag",
    "sonntag",
];
const MONTHS_EN: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];
const MONTHS_DE: [&str; 12] = [
    "januar",
    "februar",
    "märz",
    "april",
    "mai",
    "juni",
    "juli",
    "august",
    "september",
    "oktober",
    "november",
    "dezember",
];

fn capital(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

fn weekday_index(day: jiff::civil::Weekday) -> usize {
    usize::try_from(day.to_monday_zero_offset()).unwrap_or(0)
}

/// "7:44 PM today", "7:44 PM yesterday", "7:44 PM on 1 Dec", in this
/// computer's own time zone (the gate's run said UTC from the clock's
/// offset, which a test clock doesn't hold).
#[must_use]
pub fn time_words(at_ms: i64, now_ms: i64) -> String {
    let zone = crate::features::schedule::zone::local();
    let zoned = |ms: i64| {
        jiff::Timestamp::from_millisecond(ms)
            .ok()
            .map(|t| t.to_zoned(zone.clone()))
    };
    let (Some(at), Some(now)) = (zoned(at_ms), zoned(now_ms)) else {
        return String::new();
    };
    let h = i64::from(at.hour());
    let (h12, half) = match h {
        0 => (12, "AM"),
        1..=11 => (h, "AM"),
        12 => (12, "PM"),
        _ => (h - 12, "PM"),
    };
    let clock = format!("{h12}:{:02} {half}", at.minute());
    let days = at
        .date()
        .until(now.date())
        .map_or(i32::MAX, |span| span.get_days());
    match days {
        0 => format!("{clock} today"),
        1 => format!("{clock} yesterday"),
        _ => format!(
            "{clock} on {} {}",
            at.day(),
            crate::features::ai::world::outcome_reason::month_short(at.month())
        ),
    }
}

/// A weekday's name in `lang`.
#[must_use]
pub fn weekday_name(day: jiff::civil::Weekday, lang: BotLang) -> String {
    let names = match lang {
        BotLang::En => WEEKDAYS_EN,
        BotLang::De => WEEKDAYS_DE,
    };
    capital(names[weekday_index(day)])
}

/// A month's name in `lang` (`month` 1–12).
#[must_use]
pub fn month_name(month: i8, lang: BotLang) -> String {
    let names = match lang {
        BotLang::En => MONTHS_EN,
        BotLang::De => MONTHS_DE,
    };
    let at = usize::try_from(month.clamp(1, 12) - 1).unwrap_or(0);
    capital(names[at])
}

fn weekday_of(word: &str) -> Option<usize> {
    WEEKDAYS_EN
        .iter()
        .position(|d| *d == word)
        .or_else(|| WEEKDAYS_DE.iter().position(|d| *d == word))
}

fn month_of(word: &str) -> Option<usize> {
    if word == "may" {
        // "may" is also a verb; only a month beside a day number counts.
        return None;
    }
    MONTHS_EN
        .iter()
        .position(|m| *m == word)
        .or_else(|| MONTHS_DE.iter().position(|m| *m == word))
}

/// Times and values a reply may state besides now's (a reset time the
/// usage reading worked out, its weekday and date).
#[derive(Clone, Debug, Default)]
pub struct Also {
    /// Minutes after local midnight.
    pub clock: Vec<i64>,
    /// Weekdays, Monday zero.
    pub weekdays: Vec<usize>,
    /// (month 1–12, day).
    pub dates: Vec<(i8, i8)>,
    /// Percentages.
    pub percents: Vec<u32>,
    /// J22's follow-up: sizes the reads stated (move backups' "340 MB"),
    /// in GB.
    pub sizes: Vec<f64>,
}

/// A token of a reply: a word (lower case) or a number with what follows.
#[derive(Clone, Debug, PartialEq)]
enum Token {
    Word(String),
    Number(String),
    Punct(char),
}

fn tokenize(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_digit() {
            let mut n = String::new();
            while i < chars.len()
                && (chars[i].is_ascii_digit()
                    || (matches!(chars[i], '.' | ',' | ':')
                        && chars.get(i + 1).is_some_and(char::is_ascii_digit)))
            {
                n.push(chars[i]);
                i += 1;
            }
            out.push(Token::Number(n));
        } else if c.is_alphabetic() {
            let mut w = String::new();
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '\'') {
                w.extend(chars[i].to_lowercase());
                i += 1;
            }
            out.push(Token::Word(w));
        } else {
            if !c.is_whitespace() {
                out.push(Token::Punct(c));
            }
            i += 1;
        }
    }
    out
}

fn parse_decimal(n: &str) -> Option<f64> {
    n.replace(',', ".").parse().ok()
}

/// What a reply states that [`check`] reads: why it was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrong(pub String);

/// Whether `text` states any fact [`check`] reads (a clock time, a
/// weekday, a month, an amount of memory, a percentage, a chip, a system
/// version or a UTC offset).
#[must_use]
pub fn states_a_fact(text: &str) -> bool {
    let tokens = tokenize(text);
    (0..tokens.len()).any(|i| fact_at(&tokens, i))
}

/// 0.5.6: whether every fact `text` states (its clock times, weekdays,
/// months, amounts) is quoted from `read`, what the step's tools and
/// context gave besides now: a session's start time or a report's hour
/// said back is that record's, not a claim about now.
#[must_use]
pub fn quotes_read(text: &str, read: &str) -> bool {
    let tokens = tokenize(text);
    let held = tokenize(read);
    let mut any = false;
    for (i, t) in tokens.iter().enumerate() {
        if fact_at(&tokens, i) {
            any = true;
            if !held.contains(t) && !month_held(t, &held) {
                return false;
            }
        }
    }
    any
}

/// 0.5.10 (run 11: "Your last session, “api · started 10:09 AM,” started
/// on Tuesday, 15 December 2026, at 10:09 AM." went back as a time the
/// facts don't hold, its date today's and its time the record's own):
/// `text` without each clock time ("10:09 AM") that `read` says too, so
/// what is left is held to now as before.
#[must_use]
pub fn without_read_times(text: &str, read: &str) -> String {
    let lower_read = read.to_lowercase();
    let mut out = text.to_owned();
    // From the last colon back, so each cut leaves the earlier places be.
    for (at, _) in text.match_indices(':').rev() {
        let hour = text[..at]
            .chars()
            .rev()
            .take_while(char::is_ascii_digit)
            .count();
        let minutes = text[at + 1..]
            .chars()
            .take(2)
            .filter(char::is_ascii_digit)
            .count();
        if !(1..=2).contains(&hour) || minutes != 2 {
            continue;
        }
        let (start, mut end) = (at - hour, at + 3);
        let tail = text[end..].to_lowercase();
        if tail.starts_with(" am") || tail.starts_with(" pm") {
            end += 3;
        }
        if lower_read.contains(&text[start..end].to_lowercase()) {
            out.replace_range(start..end, "");
        }
    }
    out
}

/// 0.5.10 (AJ-E3888, the memory rows: "since 2 December" of a context
/// line's "since 2 Dec" was refused as a fact not read): a month said
/// whole is held by its short form too ("Dec", "Sept").
fn month_held(token: &Token, held: &[Token]) -> bool {
    let Token::Word(word) = token else {
        return false;
    };
    let Some(month) = month_of(word) else {
        return false;
    };
    held.iter().any(|h| {
        matches!(h, Token::Word(h) if month_of(h) == Some(month)
            || (h.len() >= 3 && MONTHS_EN[month].starts_with(h.as_str())))
    })
}

fn fact_at(tokens: &[Token], i: usize) -> bool {
    match &tokens[i] {
        Token::Number(n) => {
            n.contains(':')
                || n.matches('.').count() >= 2
                || matches!(tokens.get(i + 1), Some(Token::Punct('%')))
                || matches!(tokens.get(i + 1), Some(Token::Word(w)) if unit(w).is_some() || matches!(w.as_str(), "am" | "pm" | "percent" | "prozent" | "uhr"))
        }
        Token::Word(w) => {
            weekday_of(w).is_some()
                || month_of(w).is_some()
                || chip_word(w)
                || matches!(
                    w.as_str(),
                    "utc" | "gmt" | "pressure" | "speicherdruck" | "macos"
                )
        }
        Token::Punct(_) => false,
    }
}

/// GB per unit.
fn unit(word: &str) -> Option<f64> {
    Some(match word {
        "gb" | "gib" | "gigabyte" | "gigabytes" => 1.0,
        "tb" | "tib" | "terabyte" | "terabytes" => 1024.0,
        "mb" | "mib" | "megabyte" | "megabytes" => 1.0 / 1024.0,
        _ => return None,
    })
}

fn chip_word(word: &str) -> bool {
    word.len() >= 2 && word.starts_with('m') && word[1..].chars().all(|c| c.is_ascii_digit())
}

const MINUTES_OF_DAY: i64 = 24 * 60;

fn near_clock(a: i64, b: i64, within: i64) -> bool {
    let d = (a - b).rem_euclid(MINUTES_OF_DAY);
    d <= within || MINUTES_OF_DAY - d <= within
}

/// How far a stated clock may be from now, in minutes (the reply is
/// written a few seconds after the facts are read).
const CLOCK_SLACK: i64 = 3;

/// The check: every fact `text` states is one these facts hold, or one
/// the question itself says, or one in `also`.
///
/// # Errors
///
/// The [`Wrong`] piece.
#[expect(
    clippy::too_many_lines,
    reason = "one reading per kind of fact, in order"
)]
pub fn check(text: &str, env: &Environment, question: &str, also: &Also) -> Result<(), Wrong> {
    let tokens = tokenize(text);
    let asked = tokenize(question);
    let asked_numbers: Vec<String> = asked
        .iter()
        .filter_map(|t| match t {
            Token::Number(n) => Some(n.clone()),
            _ => None,
        })
        .collect();
    let asked_words: Vec<String> = asked
        .iter()
        .filter_map(|t| match t {
            Token::Word(w) => Some(w.clone()),
            _ => None,
        })
        .collect();
    let Some(local) = env.local() else {
        return if states_a_fact(text) {
            Err(Wrong("no clock".to_owned()))
        } else {
            Ok(())
        };
    };
    let now_minutes = i64::from(local.hour()) * 60 + i64::from(local.minute());
    let today = weekday_index(local.weekday());
    let words: Vec<&str> = tokens
        .iter()
        .filter_map(|t| match t {
            Token::Word(w) => Some(w.as_str()),
            _ => None,
        })
        .collect();
    let shifted = |days: i64| {
        usize::try_from((i64::try_from(today).unwrap_or(0) + days).rem_euclid(7)).unwrap_or(0)
    };
    let mut weekdays = vec![today];
    weekdays.extend(also.weekdays.iter().copied());
    if words.iter().any(|w| matches!(*w, "tomorrow" | "morgen")) {
        weekdays.push(shifted(1));
    }
    if words.iter().any(|w| matches!(*w, "yesterday" | "gestern")) {
        weekdays.push(shifted(-1));
    }
    for (i, token) in tokens.iter().enumerate() {
        let next = tokens.get(i + 1);
        let prev = i.checked_sub(1).and_then(|p| tokens.get(p));
        let after_utc = i >= 2
            && matches!(tokens[i - 1], Token::Punct('+' | '-' | '\u{2212}'))
            && matches!(&tokens[i - 2], Token::Word(w) if w == "utc" || w == "gmt");
        match token {
            Token::Number(n) if asked_numbers.contains(n) || after_utc => {}
            Token::Number(n) if n.contains(':') => {
                let (h, m) = n.split_once(':').unwrap_or_default();
                let (Ok(h), Ok(m)) = (h.parse::<i64>(), m.parse::<i64>()) else {
                    return Err(Wrong(n.clone()));
                };
                let meridiem = match next {
                    Some(Token::Word(w)) if w == "am" => Some(false),
                    Some(Token::Word(w)) if w == "pm" => Some(true),
                    // "a.m." / "p.m.": a lone letter then a dot.
                    Some(Token::Word(w)) if w == "a" => Some(false),
                    Some(Token::Word(w)) if w == "p" => Some(true),
                    _ => None,
                };
                let candidates: Vec<i64> = match meridiem {
                    Some(pm) => vec![(h % 12 + if pm { 12 } else { 0 }) * 60 + m],
                    None if h < 12 => vec![h * 60 + m, (h + 12) * 60 + m],
                    None => vec![h * 60 + m],
                };
                let held = candidates.iter().any(|c| {
                    near_clock(*c, now_minutes, CLOCK_SLACK)
                        || also.clock.iter().any(|a| near_clock(*c, *a, 0))
                });
                if !held {
                    return Err(Wrong(n.clone()));
                }
            }
            // A version with two dots (AI Juggler's, the system's).
            Token::Number(n) if n.matches('.').count() >= 2 => {
                let system = env.clock.computer.system.as_deref().unwrap_or_default();
                if n != &env.clock.app_version && !system.ends_with(n.as_str()) {
                    return Err(Wrong(n.clone()));
                }
            }
            Token::Number(n) => {
                let Some(value) = parse_decimal(n) else {
                    continue;
                };
                // An amount of memory.
                if let Some(Token::Word(w)) = next
                    && let Some(per) = unit(w)
                {
                    let gb = value * per;
                    let held = [
                        (env.memory_total_gb(), 0.6),
                        (env.memory_used_gb(), 1.5),
                        (
                            env.memory_total_gb()
                                .zip(env.memory_used_gb())
                                .map(|(t, u)| t - u),
                            1.5,
                        ),
                    ]
                    .iter()
                    .any(|(fact, slack)| fact.is_some_and(|f| (f - gb).abs() <= *slack))
                        || also
                            .sizes
                            .iter()
                            .any(|s| (s - gb).abs() <= (s * 0.05).max(0.001))
                        || env.machine.disks.iter().any(|d| {
                            [d.total_bytes, d.available_bytes].iter().any(|b| {
                                (gb_decimal(*b) - gb).abs() <= 2.0
                                    || (gb_decimal(*b) * 1e9 / GIB - gb).abs() <= 2.0
                            })
                        });
                    if !held {
                        return Err(Wrong(format!("{n} {w}")));
                    }
                    continue;
                }
                // A percentage.
                let percent = matches!(next, Some(Token::Punct('%')))
                    || matches!(next, Some(Token::Word(w)) if w == "percent" || w == "prozent");
                if percent {
                    let held = [env.machine.cpu_pct, env.memory_used_pct()]
                        .iter()
                        .flatten()
                        .any(|f| (f - value).abs() <= 3.0)
                        || also
                            .percents
                            .iter()
                            .any(|p| (f64::from(*p) - value).abs() < 0.5);
                    if !held {
                        return Err(Wrong(format!("{n} %")));
                    }
                    continue;
                }
                // A clock hour ("3 PM", "15 Uhr").
                if let Some(Token::Word(w)) = next
                    && matches!(w.as_str(), "am" | "pm" | "uhr")
                {
                    #[expect(clippy::cast_possible_truncation, reason = "a whole hour")]
                    let h = value as i64;
                    let minutes = match w.as_str() {
                        "am" => (h % 12) * 60,
                        "pm" => (h % 12 + 12) * 60,
                        _ => h * 60,
                    };
                    if !(near_clock(minutes, now_minutes, CLOCK_SLACK)
                        || also.clock.iter().any(|a| near_clock(minutes, *a, 0)))
                    {
                        return Err(Wrong(format!("{n} {w}")));
                    }
                    continue;
                }
                // A year, in a sentence about the date.
                let dated = words.iter().any(|w| {
                    weekday_of(w).is_some()
                        || month_of(w).is_some()
                        || matches!(*w, "year" | "jahr" | "date" | "datum" | "today" | "heute")
                });
                if dated && !n.contains(['.', ',']) && (1900.0..=2200.0).contains(&value) {
                    #[expect(clippy::cast_possible_truncation, reason = "a whole year")]
                    let year = value as i16;
                    if year != local.year() {
                        return Err(Wrong(n.clone()));
                    }
                    continue;
                }
                // A day of the month beside a month's name.
                let month_beside = [prev, next, tokens.get(i + 2)]
                    .into_iter()
                    .flatten()
                    .find_map(|t| match t {
                        Token::Word(w) => month_of(w).or_else(|| (w == "may").then_some(4)),
                        _ => None,
                    });
                if let Some(month) = month_beside {
                    #[expect(clippy::cast_possible_truncation, reason = "a day of a month")]
                    let day = value as i8;
                    let month = i8::try_from(month + 1).unwrap_or(0);
                    if !((month == local.month() && day == local.day())
                        || also.dates.contains(&(month, day)))
                    {
                        return Err(Wrong(n.clone()));
                    }
                    continue;
                }
                // A system version right after its name.
                if let Some(Token::Word(w)) = prev
                    && w == "macos"
                {
                    let own = env
                        .clock
                        .computer
                        .system
                        .as_deref()
                        .and_then(|s| s.split_whitespace().last())
                        .unwrap_or_default();
                    if !(own == n || own.starts_with(&format!("{n}."))) {
                        return Err(Wrong(format!("system {n}")));
                    }
                }
            }
            Token::Word(w) => {
                if asked_words.contains(w) {
                    continue;
                }
                if let Some(day) = weekday_of(w)
                    && !weekdays.contains(&day)
                {
                    return Err(Wrong(w.clone()));
                }
                if let Some(month) = month_of(w) {
                    let month = i8::try_from(month + 1).unwrap_or(0);
                    if month != local.month() && !also.dates.iter().any(|(m, _)| *m == month) {
                        return Err(Wrong(w.clone()));
                    }
                }
                if chip_word(w) {
                    let own = env
                        .clock
                        .computer
                        .chip
                        .as_deref()
                        .unwrap_or_default()
                        .to_lowercase();
                    if !own.split_whitespace().any(|part| part == w) {
                        return Err(Wrong(w.clone()));
                    }
                }
                if matches!(w.as_str(), "utc" | "gmt") {
                    let offset = local.offset().seconds();
                    if let Some(said) = said_offset(&tokens[i + 1..])
                        && said != offset
                    {
                        return Err(Wrong(w.clone()));
                    }
                }
            }
            Token::Punct(_) => {}
        }
    }
    pressure_agrees(text, env.machine.pressure.as_deref())
}

/// The UTC offset written after "UTC" ("+1", "+01:00", "-5:30"), in
/// seconds; none when no sign follows (plain "UTC" is no claim).
fn said_offset(after: &[Token]) -> Option<i32> {
    let sign = match after.first()? {
        Token::Punct('+') => 1,
        Token::Punct('-' | '\u{2212}') => -1,
        _ => return None,
    };
    let Token::Number(n) = after.get(1)? else {
        return None;
    };
    let (h, m) = n.split_once(':').unwrap_or((n.as_str(), "0"));
    let hours: i32 = h.parse().ok()?;
    let minutes: i32 = m.parse().ok()?;
    Some(sign * (hours * 3600 + minutes * 60))
}

/// A sentence naming the memory pressure gives the level the system
/// reports ("normal", "warning", "critical"), never another.
fn pressure_agrees(text: &str, pressure: Option<&str>) -> Result<(), Wrong> {
    for sentence in text.split(['.', '!', '?', ';', '\n']) {
        let words: Vec<String> = tokenize(sentence)
            .into_iter()
            .filter_map(|t| match t {
                Token::Word(w) => Some(w),
                _ => None,
            })
            .collect();
        if !words
            .iter()
            .any(|w| w == "pressure" || w == "speicherdruck")
        {
            continue;
        }
        let level = |w: &str| -> Option<&'static str> {
            Some(match w {
                "normal" | "low" | "niedrig" | "fine" | "healthy" => "normal",
                "moderate" | "elevated" | "high" | "warning" | "hoch" | "erhöht" => "warning",
                "critical" | "severe" | "kritisch" => "critical",
                _ => return None,
            })
        };
        for word in &words {
            if let Some(said) = level(word)
                && pressure != Some(said)
            {
                return Err(Wrong(format!("pressure {word}")));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "environment_tests.rs"]
pub(crate) mod tests;
