//! What this computer is and where its settings place the user (AJ-E3829,
//! D-160): the facts Bot is given so it never guesses them. Read by AI
//! Juggler itself from the system (`sysctl` values through `sysinfo`, the
//! system's locale); no other process is asked, nothing is read from any
//! other process's environment (D-37), no location permission and no
//! network.
//!
//! - [`facts`]: the model identifier, the chip, the memory and the
//!   system's name and version. macOS reads `hw.model`,
//!   `machdep.cpu.brand_string` and `hw.memsize`; the other systems give
//!   what `sysinfo` reads there (a model identifier may be missing).
//! - [`locale`]: the user's locale and its region, as the system's
//!   language and region settings name them (macOS: `NSLocale`; elsewhere
//!   the process's own `LANG`, no region name yet).
//! - [`zone_country`]: the country a time zone is in, from the zone table.

/// What this computer is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// The vendor's model identifier ("Mac16,7").
    pub model: Option<String>,
    /// The processor's name ("Apple M4 Pro").
    pub chip: Option<String>,
    /// Physical memory, bytes.
    pub memory_bytes: Option<u64>,
    /// The system's name and version ("macOS 26.1").
    pub system: Option<String>,
}

/// This computer's facts, read now (a few system calls: the caller keeps
/// them, they don't change while the app runs).
#[must_use]
pub fn facts() -> Facts {
    let mut system = sysinfo::System::new();
    system.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
    let chip = system
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_owned())
        .filter(|brand| !brand.is_empty());
    let model = sysinfo::Product::family()
        .map(|m| m.trim().to_owned())
        .filter(|m| !m.is_empty());
    Facts {
        model,
        chip,
        memory_bytes: crate::room::total_memory(),
        system: system_name(
            std::env::consts::OS,
            sysinfo::System::os_version().as_deref(),
            sysinfo::System::long_os_version().as_deref(),
        ),
    }
}

/// The system's own name, for words that say what it will do ("macOS
/// will ask once."): the OS-name seam beside the UI's `SYSTEM_NAME`.
#[must_use]
pub const fn system_word() -> &'static str {
    if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "windows") {
        "Windows"
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else {
        "The system"
    }
}

/// The system's name with its version (pure): "macOS 26.1" on macOS,
/// otherwise the system's own long name.
#[must_use]
pub fn system_name(os: &str, version: Option<&str>, long: Option<&str>) -> Option<String> {
    let version = version.map(str::trim).filter(|v| !v.is_empty());
    match (os, version) {
        ("macos", Some(version)) => Some(format!("macOS {version}")),
        _ => long
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_owned),
    }
}

/// The user's locale and its region.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Locale {
    /// The locale's identifier (`en_US`, `de_DE`).
    pub id: String,
    /// The region's code ("US", "DE"), when the locale names one.
    pub region_code: Option<String>,
    /// The region's name in the user's language ("United States").
    pub region_name: Option<String>,
}

/// The user's locale, as the system's settings name it; none where it
/// can't be read.
#[must_use]
pub fn locale() -> Option<Locale> {
    imp::locale()
}

/// The locale a `LANG` value names ("en_US.UTF-8" → `en_US`, region `US`);
/// none for "C" or "POSIX" (pure).
#[must_use]
pub fn locale_of_lang(lang: &str) -> Option<Locale> {
    let id = lang.split(['.', '@']).next()?.trim();
    if id.is_empty() || id == "C" || id == "POSIX" {
        return None;
    }
    let region_code = id
        .split_once(['_', '-'])
        .map(|(_, region)| region.to_owned())
        .filter(|r| r.len() == 2 && r.chars().all(|c| c.is_ascii_alphabetic()));
    Some(Locale {
        id: id.to_owned(),
        region_code,
        region_name: None,
    })
}

/// The country code the zone table gives `zone` ("Europe/Berlin" → "DE"),
/// from `table` (`zone.tab`'s text: code, coordinates, zone; pure).
#[must_use]
pub fn zone_country(zone: &str, table: &str) -> Option<String> {
    table
        .lines()
        .filter(|line| !line.starts_with('#'))
        .find_map(|line| {
            let mut fields = line.split('\t');
            let code = fields.next()?;
            let _coordinates = fields.next()?;
            (fields.next()? == zone).then(|| code.to_owned())
        })
}

#[cfg(target_os = "macos")]
mod imp {
    use objc2_foundation::NSLocale;

    pub(super) fn locale() -> Option<super::Locale> {
        let current = NSLocale::currentLocale();
        let id = current.localeIdentifier().to_string();
        if id.trim().is_empty() {
            return None;
        }
        let region_code = current.regionCode().map(|code| code.to_string());
        let region_name = region_code
            .as_deref()
            .and_then(|code| {
                current.localizedStringForCountryCode(&objc2_foundation::NSString::from_str(code))
            })
            .map(|name| name.to_string());
        Some(super::Locale {
            id,
            region_code,
            region_name,
        })
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    pub(super) fn locale() -> Option<super::Locale> {
        // The app's own environment (never another process's: D-37).
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|key| std::env::var(key).ok().filter(|v| !v.is_empty()))
            .and_then(|lang| super::locale_of_lang(&lang))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_is_named_with_its_version() {
        assert_eq!(
            system_name("macos", Some("26.1"), Some("macOS 26.1 Tahoe")).as_deref(),
            Some("macOS 26.1")
        );
        assert_eq!(
            system_name("linux", Some("24.04"), Some("Linux (Ubuntu 24.04)")).as_deref(),
            Some("Linux (Ubuntu 24.04)")
        );
        assert_eq!(system_name("macos", None, None), None);
    }

    #[test]
    fn a_lang_value_names_its_locale_and_region() {
        let locale = locale_of_lang("de_DE.UTF-8").unwrap();
        assert_eq!(locale.id, "de_DE");
        assert_eq!(locale.region_code.as_deref(), Some("DE"));
        assert_eq!(locale_of_lang("C"), None);
        assert_eq!(locale_of_lang("en").unwrap().region_code, None);
    }

    #[test]
    fn a_zone_is_in_the_country_the_table_gives() {
        let table =
            "# comment\nDE\t+5230+01322\tEurope/Berlin\nUS\t+404251-0740023\tAmerica/New_York\n";
        assert_eq!(zone_country("Europe/Berlin", table).as_deref(), Some("DE"));
        assert_eq!(zone_country("Asia/Tokyo", table), None);
    }

    #[test]
    fn this_computer_has_facts() {
        // Whatever the machine, reading never fails; memory is known.
        let facts = facts();
        assert!(facts.memory_bytes.is_some_and(|b| b > 0));
        let _ = locale();
    }
}
