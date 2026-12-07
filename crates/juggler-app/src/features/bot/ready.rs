//! 0.5.7 answer-ready facts (the coordinator's control run: where the
//! prompt held the facts, a strong model answered well): smart context
//! sections whose lines answer their questions without a read. Each is
//! ranked like every section ([`super::seed::seeded_by`]: its own
//! description against the whole question), never by a word list.
//! - **Accounts' room:** each Account's share used and when it resets, the
//!   most room first ([`super::usage::room`]), kept as the run's usage
//!   verdict so the answer's check reads it back (D-160).
//! - **This Mac's load:** CPU, memory and its pressure, heat, and the
//!   processes using the most, from AI Juggler's own monitor.

use super::environment::MachineStatus;
use super::seed::Section;
use super::usage::Verdict;

/// Accounts' room, as a smart context section.
pub const ACCOUNTS: Section = Section {
    key: "accounts_room",
    label: "Accounts' room: how much each account or subscription has left or used, when its limit resets, which has room, usage and spend",
    screens: &["Accounts"],
};

/// This Mac's load, as a smart context section.
pub const MAC: Section = Section {
    key: "mac_load",
    label: "This Mac's load: CPU, memory and heat, fans, a slow or hot computer, the processes using the most",
    screens: &["This Mac", "Processes"],
};

/// The answer-ready sections.
pub const SECTIONS: [Section; 2] = [ACCOUNTS, MAC];

/// The Accounts' room line: the verdict's sentences, each with its
/// Account's handle (`handles`, in the verdict's row order), and why it
/// came in.
#[must_use]
pub fn room_line(verdict: &Verdict, handles: &[String], why: &str) -> Option<String> {
    if verdict.sentences.is_empty() {
        return None;
    }
    let said: Vec<String> = verdict
        .sentences
        .iter()
        .map(|(text, rows)| {
            let cites: Vec<&str> = rows
                .iter()
                .filter_map(|n| handles.get(usize::try_from(n.saturating_sub(1)).ok()?))
                .map(String::as_str)
                .collect();
            if cites.is_empty() {
                text.clone()
            } else {
                format!("{text} [{}]", cites.join(" "))
            }
        })
        .collect();
    Some(format!(
        "Accounts' room now (read by code, complete): {} (why: {why})",
        said.join(" ")
    ))
}

/// This Mac's load line, and why it came in; `None` before the monitor's
/// first sample.
#[must_use]
pub fn load_line(machine: &MachineStatus, why: &str) -> Option<String> {
    let mut now: Vec<String> = Vec::new();
    if let Some(cpu) = machine.cpu_pct {
        now.push(format!("CPU {}% of all cores", cpu.round()));
    }
    if let Some(pressure) = &machine.pressure {
        now.push(format!("memory pressure {pressure}"));
    }
    if let Some(thermal) = &machine.thermal {
        now.push(format!("heat {thermal}"));
    }
    if let Some(room) = &machine.room {
        now.push(format!("AI Juggler's summary: {room}"));
    }
    if !machine.heaviest.is_empty() {
        let heavy: Vec<String> = machine
            .heaviest
            .iter()
            .map(|(name, cpu)| {
                format!(
                    "\u{201c}{}\u{201d} {}% of one core",
                    super::written::neutral(name),
                    cpu.round()
                )
            })
            .collect();
        now.push(format!("using the most: {}", heavy.join(", ")));
    }
    if now.is_empty() {
        return None;
    }
    Some(format!(
        "This Mac's load now (read by code): {}. (why: {why})",
        now.join("; ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_load_line_names_heat_and_the_heaviest() {
        let machine = MachineStatus {
            cpu_pct: Some(87.4),
            pressure: Some("warning".to_owned()),
            thermal: Some("serious".to_owned()),
            heaviest: vec![("node".to_owned(), 182.0), ("cargo".to_owned(), 95.6)],
            ..MachineStatus::default()
        };
        assert_eq!(
            load_line(&machine, "asked from This Mac").as_deref(),
            Some(
                "This Mac's load now (read by code): CPU 87% of all cores; memory pressure warning; heat serious; using the most: \u{201c}node\u{201d} 182% of one core, \u{201c}cargo\u{201d} 96% of one core. (why: asked from This Mac)"
            )
        );
        assert_eq!(load_line(&MachineStatus::default(), "x"), None);
    }
}
