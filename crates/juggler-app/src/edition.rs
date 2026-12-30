//! D-23: the editions of AI Juggler. Three can be installed side by side
//! on one Mac — like a browser and its preview build — and never share
//! anything:
//!
//! | Edition | App | Bundle id | Data folder | Updates from |
//! |---|---|---|---|---|
//! | Main | AI Juggler | `ai.figurehead.juggler` | `AI Juggler` | beta or stable |
//! | Nightly | AI Juggler Nightly | `….nightly` | `AI Juggler Nightly` | nightly |
//! | Dev | AI Juggler Dev | `….dev` | `AI Juggler Dev` | never (built locally) |
//!
//! The edition follows the bundle identifier the app was built with
//! (`tauri.conf.json`, or an edition overlay passed with `--config`). From
//! it come the data folder, the Keychain services, the Fleet port and the
//! single-instance lock (keyed by the identifier), so a second edition
//! can never open, change or lock the first one's data.
//!
//! A debug build is always Dev, whatever its identifier: `cargo tauri
//! dev` without the overlay must still never touch a real install.

use std::sync::OnceLock;

use juggler_account::{KeychainStore, VaultKeychain};

/// AI Juggler's (the main edition's) bundle identifier.
pub const MAIN_IDENTIFIER: &str = "ai.figurehead.juggler";

/// One edition of the app.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edition {
    /// AI Juggler: the one for daily use (beta or stable channel).
    Main,
    /// AI Juggler Nightly: built from `main` every night.
    Nightly,
    /// AI Juggler Dev: built locally by developers; never updates.
    Dev,
}

impl Edition {
    /// The edition a build with `identifier` is. Anything that isn't
    /// exactly the main or nightly identifier is Dev, so an unexpected
    /// build can only ever reach the Dev data folder.
    #[must_use]
    pub fn from_identifier(identifier: &str, debug_build: bool) -> Self {
        if debug_build {
            return Self::Dev;
        }
        match identifier.strip_prefix(MAIN_IDENTIFIER) {
            Some("") => Self::Main,
            Some(".nightly") => Self::Nightly,
            _ => Self::Dev,
        }
    }

    /// The wire name: `main` | `nightly` | `dev`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Nightly => "nightly",
            Self::Dev => "dev",
        }
    }

    /// The app's name, as in Finder and the Dock.
    #[must_use]
    pub fn app_name(self) -> &'static str {
        match self {
            Self::Main => "AI Juggler",
            Self::Nightly => "AI Juggler Nightly",
            Self::Dev => "AI Juggler Dev",
        }
    }

    /// The bundle identifier.
    #[must_use]
    pub fn identifier(self) -> &'static str {
        match self {
            Self::Main => MAIN_IDENTIFIER,
            Self::Nightly => "ai.figurehead.juggler.nightly",
            Self::Dev => "ai.figurehead.juggler.dev",
        }
    }

    /// AJ-E3822: the identifier this edition's helper `suffix` (`apple-ai`,
    /// `local-ai`) is signed as, and so what the app requires of it, the
    /// name of its sandbox container and of its cache. AI Juggler and
    /// Nightly share the team's signer, so their helpers share one
    /// identifier under AI Juggler's (unchanged since the helpers
    /// shipped); Dev's are signed ad hoc, so they carry Dev's own prefix,
    /// as the app does: one identifier under two signers made macOS's
    /// app-data protection ask about the helper. The build side is
    /// `scripts/helper_identity.sh`; `scripts/helper_identity_lint.py`
    /// keeps the two in step.
    #[must_use]
    pub fn helper_identifier(self, suffix: &str) -> String {
        let prefix = match self {
            Self::Main | Self::Nightly => MAIN_IDENTIFIER,
            Self::Dev => self.identifier(),
        };
        format!("{prefix}.{suffix}")
    }

    /// The data folder's name under the OS data directory (Application
    /// Support on macOS). AI Juggler's is unchanged from before editions.
    #[must_use]
    pub fn data_dir_name(self) -> &'static str {
        self.app_name()
    }

    /// The Keychain item holding the Figurehead device token.
    #[must_use]
    pub fn keychain(self) -> KeychainStore {
        KeychainStore::for_service(self.identifier())
    }

    /// The Keychain item holding the vault key.
    #[must_use]
    pub fn vault_keychain(self) -> VaultKeychain {
        VaultKeychain::for_service(match self {
            Self::Main => juggler_account::vault::VAULT_SERVICE,
            Self::Nightly => "ai.figurehead.juggler.nightly.vault",
            Self::Dev => "ai.figurehead.juggler.dev.vault",
        })
    }

    /// AJ-E1601 (D-34): the Keychain items holding the keys of accounts
    /// added through another service, one per account. AI Juggler makes
    /// them, so reading its own never asks.
    #[must_use]
    pub fn service_keys(self) -> KeychainStore {
        KeychainStore::for_item(
            match self {
                Self::Main => "ai.figurehead.juggler.service-keys",
                Self::Nightly => "ai.figurehead.juggler.nightly.service-keys",
                Self::Dev => "ai.figurehead.juggler.dev.service-keys",
            },
            "save the key",
        )
    }

    /// The Fleet port this edition listens on first (any free port when
    /// it's taken).
    #[must_use]
    pub fn preferred_link_port(self) -> u16 {
        match self {
            Self::Main => 47_821,
            Self::Nightly => 47_822,
            Self::Dev => 47_823,
        }
    }
}

static CURRENT: OnceLock<Edition> = OnceLock::new();

/// Fixes the running edition (once, first thing at startup).
pub fn set_current(edition: Edition) {
    let _ = CURRENT.set(edition);
}

/// The running edition. Before [`set_current`] (unit and integration
/// tests, which use their own temporary data folders) it is Main, so the
/// tests see AI Juggler's names.
#[must_use]
pub fn current() -> Edition {
    CURRENT.get().copied().unwrap_or(Edition::Main)
}

/// Why this run keeps AI Juggler's secrets in private files instead of
/// the system keychain, or `None` to use the keychain. Decided once at
/// start ([`keep_secrets`]), in this order, so a lab never reaches the
/// keychain even to ask whether it's there:
/// - the keychain is off for the whole run (`keychain_off`:
///   `AIJ_NO_KEYCHAIN=1` in a debug or test build, or a `HOME` that isn't
///   the user's, as for a lab, a replica or the Floor harness;
///   `juggler_platform::keychain::off`);
/// - a Dev build: each rebuild is a new ad-hoc signature, which the
///   keychain item's access list doesn't trust, so it asked on every read;
/// - no keychain reachable at all.
#[must_use]
pub fn secrets_in_files(
    edition: Edition,
    keychain_off: Option<&'static str>,
    keychain_reachable: &dyn Fn() -> bool,
) -> Option<&'static str> {
    if let Some(why) = keychain_off {
        return Some(why);
    }
    if edition == Edition::Dev {
        return Some("a Dev build");
    }
    if !keychain_reachable() {
        return Some("no keychain could be reached");
    }
    None
}

/// Why this run keeps its secrets in files, once [`keep_secrets`] chose.
static IN_FILES: std::sync::OnceLock<Option<&'static str>> = std::sync::OnceLock::new();

/// Chooses, once, where this run keeps its secrets: the system keychain,
/// or owner-only files under `<data>/secrets` ([`secrets_in_files`]).
/// Returns why it chose files, if it did.
pub fn keep_secrets(data_dir: &std::path::Path) -> Option<&'static str> {
    *IN_FILES.get_or_init(|| {
        let why = secrets_in_files(
            current(),
            juggler_platform::keychain::off(),
            &juggler_account::keychain_reachable,
        )?;
        juggler_account::use_files(data_dir.join("secrets"));
        tracing::info!("secrets kept in private files, not the keychain: {why}");
        Some(why)
    })
}

/// Why this run's secrets are in files, if they are (after [`keep_secrets`]).
#[must_use]
pub fn secrets_kept_in_files() -> Option<&'static str> {
    IN_FILES.get().copied().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The keychain must not be reached, even to ask, unless the run is
    /// the user's own install under their own home: this probe counts the
    /// times it was asked.
    static ASKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    fn never() -> bool {
        ASKED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        true
    }

    #[test]
    fn a_lab_a_replica_or_a_dev_build_never_reaches_the_keychain() {
        // The keychain off for the run (a replica HOME, AIJ_NO_KEYCHAIN):
        // files, unasked.
        assert_eq!(
            secrets_in_files(Edition::Main, Some("HOME isn't this user's home"), &never),
            Some("HOME isn't this user's home")
        );
        assert_eq!(
            secrets_in_files(Edition::Nightly, Some("AIJ_NO_KEYCHAIN is set"), &never),
            Some("AIJ_NO_KEYCHAIN is set")
        );
        // A Dev build: files, unasked.
        assert_eq!(
            secrets_in_files(Edition::Dev, None, &never),
            Some("a Dev build")
        );
        assert_eq!(
            ASKED.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "the keychain was asked"
        );
        // The user's own install: the keychain, when one is there.
        assert_eq!(secrets_in_files(Edition::Main, None, &|| true), None);
        assert_eq!(
            secrets_in_files(Edition::Main, None, &|| false),
            Some("no keychain could be reached")
        );
    }

    const ALL: [Edition; 3] = [Edition::Main, Edition::Nightly, Edition::Dev];

    #[test]
    fn the_identifier_decides_the_edition_and_anything_unexpected_is_dev() {
        assert_eq!(
            Edition::from_identifier(MAIN_IDENTIFIER, false),
            Edition::Main
        );
        assert_eq!(
            Edition::from_identifier("ai.figurehead.juggler.nightly", false),
            Edition::Nightly
        );
        assert_eq!(
            Edition::from_identifier("ai.figurehead.juggler.dev", false),
            Edition::Dev
        );
        for other in [
            "com.vuxtra.ai-juggler",
            "ai.figurehead.jugglerx",
            "",
            "ai.figurehead.juggler.beta",
        ] {
            assert_eq!(
                Edition::from_identifier(other, false),
                Edition::Dev,
                "{other}"
            );
        }
    }

    #[test]
    fn a_debug_build_is_always_dev() {
        for identifier in [MAIN_IDENTIFIER, "ai.figurehead.juggler.nightly"] {
            assert_eq!(Edition::from_identifier(identifier, true), Edition::Dev);
        }
    }

    #[test]
    fn every_edition_identifies_as_itself() {
        for edition in ALL {
            assert_eq!(
                Edition::from_identifier(edition.identifier(), false),
                edition
            );
        }
    }

    #[test]
    fn editions_share_nothing() {
        for (i, a) in ALL.iter().enumerate() {
            for b in &ALL[i + 1..] {
                assert_ne!(a.identifier(), b.identifier());
                assert_ne!(a.data_dir_name(), b.data_dir_name());
                assert_ne!(a.keychain().service(), b.keychain().service());
                assert_ne!(a.vault_keychain().service(), b.vault_keychain().service());
                assert_ne!(a.service_keys().service(), b.service_keys().service());
                assert_ne!(a.preferred_link_port(), b.preferred_link_port());
            }
            assert_ne!(a.keychain().service(), a.vault_keychain().service());
            assert_ne!(a.keychain().service(), a.service_keys().service());
            assert_ne!(a.vault_keychain().service(), a.service_keys().service());
        }
    }

    /// AJ-E3822: the released editions' helpers keep the identifiers they
    /// shipped with (their sandbox containers and caches stay theirs);
    /// Dev's never share one with them.
    #[test]
    fn helpers_follow_the_edition_and_releases_keep_theirs() {
        for edition in [Edition::Main, Edition::Nightly] {
            assert_eq!(
                edition.helper_identifier("apple-ai"),
                "ai.figurehead.juggler.apple-ai"
            );
            assert_eq!(
                edition.helper_identifier("local-ai"),
                "ai.figurehead.juggler.local-ai"
            );
        }
        assert_eq!(
            Edition::Dev.helper_identifier("apple-ai"),
            "ai.figurehead.juggler.dev.apple-ai"
        );
        assert_eq!(
            Edition::Dev.helper_identifier("local-ai"),
            "ai.figurehead.juggler.dev.local-ai"
        );
        for suffix in ["apple-ai", "local-ai", "agent"] {
            assert_ne!(
                Edition::Dev.helper_identifier(suffix),
                Edition::Main.helper_identifier(suffix)
            );
        }
    }

    /// The Privacy page names the folders macOS keeps for the app by its
    /// bundle id (the web view's data); Nightly's carry `.nightly`.
    #[test]
    fn the_bundle_ids_name_the_folders_macos_keeps() {
        assert_eq!(Edition::Main.identifier(), "ai.figurehead.juggler");
        assert_eq!(
            Edition::Nightly.identifier(),
            "ai.figurehead.juggler.nightly"
        );
        assert_eq!(Edition::Nightly.data_dir_name(), "AI Juggler Nightly");
    }

    #[test]
    fn ai_juggler_keeps_its_existing_folder_keychain_items_and_port() {
        // Installs from before editions carry on with no migration.
        assert_eq!(Edition::Main.data_dir_name(), "AI Juggler");
        assert_eq!(
            Edition::Main.keychain().service(),
            juggler_account::secrets::KEYCHAIN_SERVICE
        );
        assert_eq!(
            Edition::Main.vault_keychain().service(),
            juggler_account::vault::VAULT_SERVICE
        );
        assert_eq!(Edition::Main.preferred_link_port(), 47_821);
    }
}
