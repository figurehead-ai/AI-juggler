//! AJ-E3403: the commands Claude Code's `/` takes beyond its own, as its
//! files name them, for the composer's `/` list: a project's
//! `.claude/commands/*.md` and skills (`.claude/skills/<name>/SKILL.md`),
//! then the account's own (`<config>/commands`, `<config>/skills`).
//! Read-only, bounded (a few hundred files, the first lines of each);
//! a file's description is its front matter's `description:`, else its
//! first line of words.

use std::io::{BufRead as _, BufReader};
use std::path::Path;

use juggler_adapter::runtime::compose::SlashCommand;

/// The most commands read from one folder.
const PER_FOLDER: usize = 200;
/// The most lines of a file read for its description.
const HEAD_LINES: usize = 40;
/// The longest description kept.
const DESCRIPTION_MAX: usize = 160;

/// The commands in the project at `cwd` and the account folder `config`,
/// the project's first; one per name.
#[must_use]
pub fn slash_commands(config: &Path, cwd: Option<&Path>) -> Vec<SlashCommand> {
    let mut out: Vec<SlashCommand> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut add = |found: Vec<SlashCommand>| {
        for command in found {
            if seen.insert(command.name.clone()) {
                out.push(command);
            }
        }
    };
    if let Some(cwd) = cwd {
        let project = cwd.join(".claude");
        add(commands_in(&project.join("commands"), "project"));
        add(skills_in(&project.join("skills"), "project"));
    }
    add(commands_in(&config.join("commands"), "user"));
    add(skills_in(&config.join("skills"), "user"));
    out
}

fn sorted_entries(dir: &Path) -> Vec<std::fs::DirEntry> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut entries: Vec<_> = read.flatten().take(PER_FOLDER * 4).collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    entries
}

fn usable_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ':' | '.'))
}

fn commands_in(dir: &Path, source: &str) -> Vec<SlashCommand> {
    sorted_entries(dir)
        .into_iter()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().is_none_or(|ext| ext != "md") {
                return None;
            }
            let name = path.file_stem()?.to_str()?.to_owned();
            usable_name(&name).then(|| SlashCommand {
                name,
                description: description_of(&path),
                source: source.to_owned(),
            })
        })
        .take(PER_FOLDER)
        .collect()
}

fn skills_in(dir: &Path, source: &str) -> Vec<SlashCommand> {
    sorted_entries(dir)
        .into_iter()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| {
            let skill = entry.path().join("SKILL.md");
            if !skill.is_file() {
                return None;
            }
            let name = entry.file_name().to_str()?.to_owned();
            usable_name(&name).then(|| SlashCommand {
                name,
                description: description_of(&skill),
                source: if source == "user" { "skill" } else { source }.to_owned(),
            })
        })
        .take(PER_FOLDER)
        .collect()
}

/// The front matter's `description:`, else the first line of words.
fn description_of(path: &Path) -> Option<String> {
    let file = std::fs::File::open(path).ok()?;
    let lines: Vec<String> = BufReader::new(file)
        .lines()
        .take(HEAD_LINES)
        .map_while(Result::ok)
        .collect();
    let mut in_front = lines.first().is_some_and(|line| line.trim() == "---");
    let mut first_words = None;
    for (n, line) in lines.iter().enumerate() {
        let line = line.trim();
        if in_front {
            if n > 0 && line == "---" {
                in_front = false;
            } else if let Some(said) = line.strip_prefix("description:") {
                return clip(said.trim().trim_matches('"').trim_matches('\''));
            }
            continue;
        }
        if first_words.is_none() && !line.is_empty() {
            first_words = clip(line.trim_start_matches('#').trim());
        }
    }
    first_words
}

fn clip(text: &str) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    let mut out: String = text.chars().take(DESCRIPTION_MAX).collect();
    if text.chars().count() > DESCRIPTION_MAX {
        out.push('\u{2026}');
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::slash_commands;

    #[test]
    fn a_projects_commands_and_skills_come_first_then_the_accounts() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config");
        let project = dir.path().join("project");
        std::fs::create_dir_all(project.join(".claude/commands")).unwrap();
        std::fs::create_dir_all(project.join(".claude/skills/release")).unwrap();
        std::fs::create_dir_all(config.join("commands")).unwrap();
        std::fs::create_dir_all(config.join("skills/tidy")).unwrap();
        std::fs::write(
            project.join(".claude/commands/review.md"),
            "---\ndescription: Review the open diff\n---\nLook at it.",
        )
        .unwrap();
        std::fs::write(
            project.join(".claude/skills/release/SKILL.md"),
            "---\nname: release\ndescription: \"Cut a release\"\n---\n",
        )
        .unwrap();
        std::fs::write(config.join("commands/review.md"), "# Mine, shadowed").unwrap();
        std::fs::write(
            config.join("commands/standup.md"),
            "\n# Write the standup\n",
        )
        .unwrap();
        std::fs::write(config.join("commands/notes.txt"), "not a command").unwrap();
        std::fs::write(config.join("skills/tidy/SKILL.md"), "Tidy the imports").unwrap();
        let found = slash_commands(&config, Some(&project));
        let names: Vec<(&str, &str, Option<&str>)> = found
            .iter()
            .map(|c| (c.name.as_str(), c.source.as_str(), c.description.as_deref()))
            .collect();
        assert_eq!(
            names,
            [
                ("review", "project", Some("Review the open diff")),
                ("release", "project", Some("Cut a release")),
                ("standup", "user", Some("Write the standup")),
                ("tidy", "skill", Some("Tidy the imports")),
            ]
        );
    }

    #[test]
    fn no_folders_no_commands() {
        let dir = tempfile::tempdir().unwrap();
        assert!(slash_commands(dir.path(), None).is_empty());
    }
}
