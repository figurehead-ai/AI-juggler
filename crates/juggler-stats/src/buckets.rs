//! Rounding and bucketing (the schema's rules): counts become buckets,
//! large totals keep two significant figures, versions keep only
//! `major.minor`, histograms count observations per labelled bucket.

pub use crate::generated::CountBucket;

impl CountBucket {
    /// The bucket a count falls in: `0`, `1`, `2`, `3`, `4-5`, `6-9`,
    /// `10+`.
    #[must_use]
    pub const fn of(count: u64) -> Self {
        match count {
            0 => Self::Zero,
            1 => Self::One,
            2 => Self::Two,
            3 => Self::Three,
            4..=5 => Self::FourToFive,
            6..=9 => Self::SixToNine,
            _ => Self::TenOrMore,
        }
    }
}

/// A Provider CLI version as the report may carry it: `major.minor` with
/// up to four digits each, or `other`. It holds numbers only, so no text
/// from the CLI reaches a report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CliVersion {
    /// `major.minor`.
    Known {
        /// Major version.
        major: u16,
        /// Minor version.
        minor: u16,
    },
    /// Anything that isn't a plain `major.minor` (or wasn't detected).
    Other,
}

/// The first two numeric parts of a version string (`v` and anything
/// after the minor's digits dropped): the major at most four digits, the
/// minor at most `minor_digits`; `None` for anything else.
fn major_minor(raw: &str, minor_digits: usize) -> Option<(u16, u32)> {
    let raw = raw.trim().trim_start_matches('v');
    let mut parts = raw.split('.');
    let (major, minor) = (parts.next()?, parts.next()?);
    let minor = minor
        .split(|c: char| !c.is_ascii_digit())
        .next()
        .unwrap_or_default();
    let digits = |part: &str, most: usize| {
        (!part.is_empty() && part.len() <= most && part.bytes().all(|b| b.is_ascii_digit()))
            .then(|| part.parse::<u32>().ok())
            .flatten()
    };
    Some((
        u16::try_from(digits(major, 4)?).ok()?,
        digits(minor, minor_digits)?,
    ))
}

impl CliVersion {
    /// Reads a version string such as `2.1.37` or `v0.46`; keeps only the
    /// first two numeric parts, each at most four digits.
    #[must_use]
    pub fn parse(raw: &str) -> Self {
        match major_minor(raw, 4) {
            Some((major, minor)) => Self::Known {
                major,
                minor: u16::try_from(minor).unwrap_or(u16::MAX),
            },
            None => Self::Other,
        }
    }

    /// The value the report carries, written as an [`AppVersion`]'s.
    #[must_use]
    pub fn wire(self) -> String {
        let app = match self {
            Self::Known { major, minor } => AppVersion::Known {
                major,
                minor: minor.into(),
            },
            Self::Other => AppVersion::Other,
        };
        app.wire()
    }
}

/// D-183: a desktop app's own version as the report may carry it:
/// `major.minor`, the major up to four digits and the minor up to five
/// (the Claude app's run to five: `18.35363.2` is `18.35363`), or
/// `other`. Numbers only, so no text from the app reaches a report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppVersion {
    /// `major.minor`.
    Known {
        /// Major version.
        major: u16,
        /// Minor version.
        minor: u32,
    },
    /// Anything that isn't a plain `major.minor` (or wasn't read).
    Other,
}

impl AppVersion {
    /// Reads a version string such as `18.35363.2`; keeps only the first
    /// two numeric parts.
    #[must_use]
    pub fn parse(raw: &str) -> Self {
        major_minor(raw, 5).map_or(Self::Other, |(major, minor)| Self::Known { major, minor })
    }

    /// The value the report carries.
    #[must_use]
    pub fn wire(self) -> String {
        match self {
            Self::Known { major, minor } => format!("{major}.{minor}"),
            Self::Other => "other".to_owned(),
        }
    }
}

/// Rounds down to two significant figures (123,456 → 120,000).
#[must_use]
pub fn two_significant(value: u64) -> u64 {
    if value < 100 {
        return value;
    }
    let digits = value.ilog10();
    let scale = 10_u64.pow(digits - 1);
    value / scale * scale
}

/// The lower edge of a bucket label (`<5` → −∞, `5-15` → 5, `60+` → 60,
/// `0` → 0, `0.5-1` → 0.5).
fn lower_edge(label: &str) -> f64 {
    if label.starts_with('<') {
        return f64::NEG_INFINITY;
    }
    let number: String = label
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    number.parse().unwrap_or(f64::NEG_INFINITY)
}

/// The index of the bucket `value` falls in, given the schema's labels in
/// order (each bucket runs from its lower edge up to the next one's).
#[must_use]
pub fn histogram_index(buckets: &[&str], value: f64) -> usize {
    let mut index = 0;
    for (i, label) in buckets.iter().enumerate() {
        if value >= lower_edge(label) {
            index = i;
        }
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_bucket_as_the_schema_says() {
        let got: Vec<&str> = [0, 1, 2, 3, 4, 5, 6, 9, 10, 400]
            .iter()
            .map(|n| CountBucket::of(*n).wire())
            .collect();
        assert_eq!(
            got,
            ["0", "1", "2", "3", "4-5", "4-5", "6-9", "6-9", "10+", "10+"]
        );
    }

    #[test]
    fn versions_keep_major_minor_only() {
        assert_eq!(CliVersion::parse("2.1.37").wire(), "2.1");
        assert_eq!(CliVersion::parse("v0.46.0-beta").wire(), "0.46");
        assert_eq!(CliVersion::parse("1.2rc3").wire(), "1.2");
        assert_eq!(CliVersion::parse("12345.1").wire(), "other");
        assert_eq!(CliVersion::parse("claude 2.1 (my-build)").wire(), "other");
        assert_eq!(CliVersion::parse("").wire(), "other");
        assert_eq!(
            CliVersion::parse("18.35363.2").wire(),
            "other",
            "CLI minors stop at four digits"
        );
    }

    /// D-183: an app's version keeps `major.minor`, the minor up to five
    /// digits; anything else is `other`.
    #[test]
    fn app_versions_keep_major_and_a_five_digit_minor() {
        assert_eq!(AppVersion::parse("18.35363.2").wire(), "18.35363");
        assert_eq!(AppVersion::parse("5.11492.5").wire(), "5.11492");
        assert_eq!(AppVersion::parse("v1.2").wire(), "1.2");
        assert_eq!(AppVersion::parse("18.123456").wire(), "other");
        assert_eq!(AppVersion::parse("18.1-beta x").wire(), "18.1");
        assert_eq!(AppVersion::parse("beta").wire(), "other");
        assert_eq!(AppVersion::parse("").wire(), "other");
    }

    #[test]
    fn totals_keep_two_significant_figures() {
        assert_eq!(two_significant(123_456), 120_000);
        assert_eq!(two_significant(99), 99);
        assert_eq!(two_significant(1_999), 1_900);
        assert_eq!(two_significant(10_000_000_000), 10_000_000_000);
    }

    #[test]
    fn histogram_buckets_follow_their_lower_edges() {
        let switch = ["<5", "5-15", "15-60", "60+"];
        assert_eq!(histogram_index(&switch, 0.4), 0);
        assert_eq!(histogram_index(&switch, 5.0), 1);
        assert_eq!(histogram_index(&switch, 59.9), 2);
        assert_eq!(histogram_index(&switch, 3_600.0), 3);
        let children = ["0", "1-2", "3-5", "6+"];
        assert_eq!(histogram_index(&children, 0.0), 0);
        assert_eq!(histogram_index(&children, 2.0), 1);
        assert_eq!(histogram_index(&children, 3.0), 2);
        assert_eq!(histogram_index(&children, 9.0), 3);
        let cpu = ["<0.5", "0.5-1", "1-3", "3+"];
        assert_eq!(histogram_index(&cpu, 0.49), 0);
        assert_eq!(histogram_index(&cpu, 0.75), 1);
    }
}
