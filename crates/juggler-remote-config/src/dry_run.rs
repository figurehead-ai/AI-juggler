//! ADR-0035 §8, §10: the publisher's dry run of a source against an older
//! release's schema, before anything is signed.
//!
//! The strict check ([`crate::Registry::validate`]) holds a source to this
//! build's schema. A file also reaches every app still out there, so the
//! dry run asks, for each of the last released versions (their exported
//! schemas, `config/remote/released/<version>.json`): what would that app
//! take from this file, what would it leave out, and is anything a
//! mistake?
//!
//! - **Sets:** each value that app would read, with the rule it sits in.
//! - **Left out:** what it can't read and drops on its own, as it is
//!   built to (§1, §7): a section or control it doesn't know, a newer
//!   schema (then only kills and narrowings), a `when` with a key it
//!   doesn't know, a value it can't read, a range past its bounds
//!   (clamped). Expected for newer content; listed for the reviewer.
//! - **Blocking:** a rule that app would read and that turns on a switch
//!   it declares `OffOnly` (§8: "blocks a change that would switch a flag
//!   on that's declared `OffOnly`"; that app drops it, so the change can't
//!   do what its author meant there), and a section it can't read at all.
//!   A rule limited to newer app versions (`when.app`) is never read by
//!   an older one, so it never blocks there.
//!
//! The dry run reads with this crate's rules, which an older release
//! shares (tolerant by value since ADR-0035's step-1 review); it evaluates
//! only what a rule's `app` and `channels` say, since the tools, the OS and
//! the bucket differ from Mac to Mac: a rule that could match some Mac
//! running that version is read.

use serde_json::Value;

use crate::publish::Source;
use crate::schema::{Control, Registry, RemoteMode, is_safety};
use crate::target::When;
use crate::version::Version;

/// What an app of one older version would make of a source.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DryRun {
    /// Whether the file applies to that version at all (its `min_app`
    /// and `max_app`).
    pub applies: bool,
    /// Each value it would read: `section.control = value`, with the
    /// rule's `when` if it has one.
    pub sets: Vec<String>,
    /// What it would leave out, and why.
    pub left_out: Vec<String>,
    /// What blocks the publish.
    pub blocking: Vec<String>,
}

impl DryRun {
    /// Whether nothing blocks the publish.
    #[must_use]
    pub const fn passed(&self) -> bool {
        self.blocking.is_empty()
    }
}

/// Dry-runs `source` as an app of `app_version` whose exported schema is
/// `registry` would read it (see the module docs).
#[must_use]
pub fn dry_run(source: &Source, registry: &Registry, app_version: &Version) -> DryRun {
    let mut run = DryRun::default();
    let below = source.min_app.as_ref().is_some_and(|min| app_version < min);
    let past = source
        .max_app
        .as_ref()
        .is_some_and(|max| app_version >= max);
    if below || past {
        run.left_out.push(format!(
            "the file doesn't apply to {app_version} (its min_app or max_app)"
        ));
        return run;
    }
    run.applies = true;
    for (name, raw) in &source.sections {
        let Some(spec) = registry.section(name) else {
            run.left_out
                .push(format!("{name}: {app_version} doesn't read this section"));
            continue;
        };
        let Some(object) = raw.as_object() else {
            run.blocking.push(format!("{name}: a section is an object"));
            continue;
        };
        let full = match object.get("schema").and_then(Value::as_u64) {
            Some(schema) if schema >= 1 && schema <= u64::from(spec.schema()) => true,
            Some(schema) if schema > u64::from(spec.schema()) => {
                run.left_out.push(format!(
                    "{name}: schema {schema} is newer than {app_version} reads ({}): only its kills and narrowings apply there",
                    spec.schema()
                ));
                false
            }
            _ => {
                run.blocking
                    .push(format!("{name}: a section needs a schema number"));
                continue;
            }
        };
        if let (Some(list), Some(items)) = (spec.listed(), object.get("items")) {
            if full {
                let count = items.as_array().map_or(0, Vec::len);
                run.sets.push(format!("{name}: {count} record(s)"));
                for problem in list.validate(items) {
                    run.left_out.push(format!("{name}: {problem}"));
                }
            } else {
                run.left_out
                    .push(format!("{name}: its records aren't read (a newer schema)"));
            }
        }
        let Some(entries) = object.get("values").and_then(Value::as_object) else {
            continue;
        };
        for (control_name, entry) in entries {
            let at = format!("{name}.{control_name}");
            let Some(control) = spec.controls().get(control_name) else {
                run.left_out
                    .push(format!("{at}: {app_version} doesn't have this control"));
                continue;
            };
            let place = Place {
                at: &at,
                control,
                full,
                channel: source.channel.as_str(),
                app_version,
            };
            for (when, value) in rules(entry) {
                rule(&mut run, &place, when, value);
            }
        }
    }
    run
}

/// An entry's rules: `{"rules": [{"when", "value"}…]}`, or one value for
/// everyone.
fn rules(entry: &Value) -> Vec<(Option<&Value>, Option<&Value>)> {
    match entry.as_object().and_then(|o| o.get("rules")) {
        Some(Value::Array(rules)) => rules
            .iter()
            .map(|rule| (rule.get("when"), rule.get("value")))
            .collect(),
        Some(_) => vec![(None, None)],
        None => vec![(None, Some(entry))],
    }
}

/// Where a rule sits, and what the app reading it knows.
struct Place<'a> {
    /// `section.control`.
    at: &'a str,
    /// The control, as that app declares it.
    control: &'a Control,
    /// Whether that app reads the section's schema in full.
    full: bool,
    /// The file's channel.
    channel: &'a str,
    /// That app's version.
    app_version: &'a Version,
}

/// One rule, as that app would read it.
fn rule(run: &mut DryRun, place: &Place<'_>, when: Option<&Value>, value: Option<&Value>) {
    let Place {
        at,
        control,
        full,
        channel,
        app_version,
    } = *place;
    let parsed = match when.map(When::parse) {
        None => When::Always,
        Some(Ok(When::Unknown)) => {
            run.left_out.push(format!(
                "{at}: a rule whose `when` {app_version} can't read is skipped"
            ));
            return;
        }
        Some(Ok(parsed)) => parsed,
        Some(Err(e)) => {
            run.left_out.push(format!("{at}: a rule is skipped ({e})"));
            return;
        }
    };
    if let When::Target(target) = &parsed {
        let app = target
            .app
            .as_ref()
            .is_none_or(|range| range.contains(app_version));
        let channel = target
            .channels
            .as_ref()
            .is_none_or(|names| names.iter().any(|n| n == channel));
        if !(app && channel) {
            // Never read by this version: nothing to say.
            return;
        }
    }
    let shown = when.map_or_else(String::new, |when| format!(" when {when}"));
    let Some(value) = value else {
        run.left_out
            .push(format!("{at}: a rule without a value is skipped"));
        return;
    };
    match control.remote_value(value, parsed.is_bucketed()) {
        Ok(setting) if full || is_safety(control, &setting) => {
            run.sets.push(format!("{at} = {value}{shown}"));
        }
        Ok(_) => run.left_out.push(format!(
            "{at}: {value}{shown} isn't read (only kills and narrowings from a newer schema)"
        )),
        Err(_)
            if matches!(
                control,
                Control::Switch {
                    remote: RemoteMode::OffOnly,
                    ..
                }
            ) && value.as_bool() == Some(true) =>
        {
            run.blocking.push(format!(
                "{at}: {app_version} declares it a kill switch (OffOnly), so the file may only turn it off; limit the rule to the app versions that allow it (`when`: `app`)"
            ));
        }
        Err(unreadable) if unreadable.clamped.is_some() => run.left_out.push(format!(
            "{at}: {value}{shown} is clamped to {app_version}'s compiled bounds"
        )),
        Err(unreadable) => run.left_out.push(format!(
            "{at}: {value}{shown} is dropped ({})",
            unreadable.reason
        )),
    }
}

/// How many released versions a source is dry-run against (§8: the last
/// three).
pub const RELEASED_RUNS: usize = 3;

/// The newest `count` released schemas in `dir` (`<version>.json`, each a
/// [`Registry::export`] as that release shipped it), newest first.
///
/// # Errors
///
/// A folder or file that can't be read, a name that isn't a version, or
/// a schema that can't be imported.
pub fn released_schemas(
    dir: &std::path::Path,
    count: usize,
) -> Result<Vec<(Version, Registry)>, String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let version: Version = stem
            .parse()
            .map_err(|e| format!("{}: the name isn't a version ({e})", path.display()))?;
        found.push((version, path));
    }
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found
        .into_iter()
        .take(count)
        .map(|(version, path)| {
            let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let schema: Value =
                serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
            let registry =
                Registry::import(&schema).map_err(|e| format!("{}: {e}", path.display()))?;
            Ok((version, registry))
        })
        .collect()
}

/// The dry run of one version, as the workflow's summary shows it.
#[must_use]
pub fn report(app_version: &Version, run: &DryRun) -> String {
    use std::fmt::Write as _;
    let verdict = if run.passed() { "passes" } else { "BLOCKED" };
    let mut out = format!("{app_version}: {verdict}\n");
    for (label, lines) in [
        ("blocking", &run.blocking),
        ("sets", &run.sets),
        ("left out", &run.left_out),
    ] {
        for line in lines {
            let _ = writeln!(out, "  {label}: {line}");
        }
    }
    out
}
