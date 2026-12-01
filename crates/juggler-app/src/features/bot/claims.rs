//! The check's claim words (AJ-E3806, M1 and G11), apart from
//! [`super::check`]'s own rules: outcomes and states the records never
//! hold as said ("deployed", "passed"), refused whoever says them, and
//! words that claim a cause, benefit or outcome, shown only when a cited
//! record's own words say them.

use super::check::Refused;

/// Outcomes and states the records never hold as they are said: claiming
/// one is claiming what no row backs, whatever a name holds (M1).
pub(super) const UNHELD: &[&str] = &[
    "deployed",
    "good",
    "well",
    "great",
    "nice",
    "bad",
    "perfect",
    "smooth",
    "smoothly",
    "gut",
    "alles",
    "deploy",
    "deploys",
    "merged",
    "merge",
    "shipped",
    "released",
    "approved",
    "passed",
    "passes",
    "pass",
    "pushed",
    "committed",
    "tested",
    "fixed",
    "resolved",
    "succeeded",
    "success",
    "successful",
    "successfully",
    "green",
    "red",
    "broken",
    "reverted",
    "live",
    "crashed",
    "crash",
    "crashes",
    "hung",
    "hangs",
    "paused",
    "aborted",
    "killed",
    "timed",
    "timeout",
    "cancelled",
    "canceled",
    "failing",
    "fails",
    "fine",
    "ok",
    "okay",
    "healthy",
    "safe",
    "secure",
    "bestanden",
    "behoben",
    "veröffentlicht",
    "gemergt",
    "deployt",
    "abgestürzt",
    "gescheitert",
    "abgebrochen",
    "pausiert",
    "grün",
    "rot",
];

/// G11: words that claim a cause, a benefit or an outcome. Shown only when
/// a cited record's own words say it (its name, project, App, quote).
pub(super) const CLAIMED: &[&str] = &[
    "so",
    "because",
    "since",
    "therefore",
    "thus",
    "hence",
    "due",
    "caused",
    "causes",
    "causing",
    "means",
    "thanks",
    "improves",
    "improved",
    "ensures",
    "prevents",
    "enables",
    "allows",
    "faster",
    "slower",
    "quicker",
    "reliable",
    "better",
    "worse",
    "cleaner",
    "safer",
    "saves",
    "reduces",
    "weil",
    "deshalb",
    "daher",
    "wegen",
    "dadurch",
    "damit",
    "sodass",
    "schneller",
    "langsamer",
    "besser",
];

/// A state no record holds as said (M1), or a cause, benefit or outcome no
/// cited record's own words say (G11).
pub(super) fn unheld_or_claimed(word: &str, name_words: &[String]) -> Option<Refused> {
    if UNHELD.contains(&word) {
        return Some(Refused::State(word.to_owned()));
    }
    (CLAIMED.contains(&word) && !name_words.iter().any(|n| n == word))
        .then(|| Refused::Claim(word.to_owned()))
}
