//! The files a tool keeps its sign-in in (ADR-0003): the one place their
//! names live. Outside this module they're seen only through what it hands
//! out, never a path to open: a file's metadata (presence, size), the
//! presence-only shape of Codex's `auth.json` (which fields are filled, its
//! mode and account id; every token is skipped while parsing and never
//! stored), the kinds of OpenCode's sign-ins (`oauth`, `api`), Grok
//! Build's modes (`web_login`, `api_key`), which of Kimi Code's
//! sign-in files are there, whether `ZCode`'s is, and whether Muse Code's
//! sign-in record is there and its Keychain item exists (by its name only), and whether Hermes Agent's sign-in files are there. The name constants are the crate's own, for the copy rules
//! that keep these files back. `juggler-app/tests/no_bare_tools.rs` fails
//! when the names appear anywhere else, when a function outside the lists
//! uses the constants, or when this module reads any other way.

use std::path::Path;

use crate::presence::Present;

/// Claude Code's file-based sign-in (its OAuth tokens).
pub(crate) const CLAUDE_CREDENTIALS: &str = ".credentials.json";
/// Codex's sign-in (its tokens, or an API key).
pub(crate) const CODEX_AUTH: &str = "auth.json";
/// OpenCode's sign-ins (AJ-E1602): one entry per provider, in its data
/// folder (v1; v2 imports it into its database).
pub(crate) const OPENCODE_AUTH: &str = "auth.json";
/// OpenCode's MCP servers' sign-ins.
pub(crate) const OPENCODE_MCP_AUTH: &str = "mcp-auth.json";
/// Grok Build's sign-ins (AJ-E1604): one entry per scope, each with its
/// mode, in its home.
pub(crate) const GROK_AUTH: &str = "auth.json";
/// Grok Build's MCP servers' sign-ins.
pub(crate) const GROK_MCP_AUTH: &str = "mcp_credentials.json";
/// Kimi Code's sign-ins folder (AJ-E1603): one file per sign-in, owner
/// only, and its MCP servers' sign-ins under `mcp/`.
pub(crate) const KIMI_CREDENTIALS: &str = "credentials";
/// Kimi Code's membership (OAuth) sign-in, in that folder.
pub(crate) const KIMI_MEMBERSHIP: &str = "kimi-code.json";
/// Kimi Code 2.5's membership sign-in, one per environment, in that folder:
/// `kimi-code-env-<hash>.json` (its `config.toml` names it as the
/// `managed:kimi-code` provider's `oauth/kimi-code-env-<hash>` key; seen in
/// the AJ-E1612 lab sign-in, 2.5.3).
pub(crate) const KIMI_MEMBERSHIP_ENV_PREFIX: &str = "kimi-code-env-";
/// `ZCode`'s sign-ins (AJ-E1605): its Z.ai tokens and provider keys, in
/// the `v2/` folder of its tree (`<ZCODE_DATA_BASE_DIR>/.zcode/v2/`).
pub(crate) const ZCODE_CREDENTIALS: &str = "credentials.json";
/// The folder of `ZCode`'s tree that holds it.
const ZCODE_SIGN_IN_DIR: &str = "v2";
/// Its path in the tree, for the copy rules' lists (a copy never takes it).
pub(crate) const ZCODE_SIGN_IN_PATH: &str = "v2/credentials.json";
/// Muse Code's sign-in record (AJ-E1608), in its config folder
/// (`$XDG_CONFIG_HOME/muse/`): on macOS it points at the Keychain item
/// below, which holds the sign-in itself.
pub(crate) const MUSE_AUTH: &str = "auth.json";
/// Hermes Agent's provider sign-ins (AJ-E1607), in its home
/// (`$HERMES_HOME/auth.json`: every provider's login and its credential
/// pool; `hermes_cli/auth.py`, `_auth_file_path`).
pub(crate) const HERMES_AUTH: &str = "auth.json";
/// Hermes' keys and bot tokens, in its home (`.env`).
pub(crate) const HERMES_ENV: &str = ".env";
/// Hermes' Nous Portal sign-in shared by every profile of one root
/// (`<root>/shared/nous_auth.json`; `hermes_cli/auth_nous.py`).
pub(crate) const HERMES_SHARED_AUTH: &str = "shared";
/// Muse Code's Keychain item (a generic password): its service and its
/// account, fixed (the binary's own strings, 1.4.13): one per Mac, whatever
/// folder Muse runs in.
pub(crate) const MUSE_KEYCHAIN_SERVICE: &str = "ai.meta.dev.credentials";
/// The item's account.
pub(crate) const MUSE_KEYCHAIN_ACCOUNT: &str = "meta";

/// A provider's sign-in file in a config folder, when it's file-based:
/// presence and size only, never its contents.
#[must_use]
pub fn metadata(provider: &str, dir: &Path) -> Option<std::fs::Metadata> {
    let name = match provider {
        crate::codex::CODEX_ID => CODEX_AUTH,
        crate::opencode::OPENCODE_ID => OPENCODE_AUTH,
        crate::grok_build::GROK_BUILD_ID => GROK_AUTH,
        crate::kimi_code::KIMI_CODE_ID => {
            return kimi_membership(&dir.join(KIMI_CREDENTIALS))
                .and_then(|path| std::fs::metadata(path).ok());
        }
        crate::zcode::ZCODE_ID => return zcode_sign_in_metadata(&crate::zcode::tree_of(dir)),
        crate::muse::MUSE_ID => {
            return std::fs::metadata(crate::muse::config_of(dir).join(MUSE_AUTH)).ok();
        }
        crate::hermes::HERMES_ID => HERMES_AUTH,

        _ => CLAUDE_CREDENTIALS,
    };
    std::fs::metadata(dir.join(name)).ok()
}

/// AJ-E1553: a provider's sign-in file's size and time in a config folder
/// (its metadata: never its contents), so a new sign-in written over an
/// old one is seen.
#[must_use]
pub fn stamp(provider: &str, dir: &Path) -> Option<juggler_adapter::SignInStamp> {
    metadata(provider, dir).map(|meta| juggler_adapter::SignInStamp::of(&meta))
}

/// What Codex's `auth.json` says, by shape.
pub(crate) enum CodexAuth {
    /// No file (the Keychain may hold the sign-in).
    Missing,
    /// An empty file: a sign-in abandoned mid-write.
    Empty,
    /// Which fields are filled.
    Shape(AuthShape),
    /// There, but not readable as JSON.
    Unreadable,
}

/// Codex's `auth.json`, streamed into [`AuthShape`]: every value (tokens,
/// keys) is skipped while parsing and never stored, logged or returned.
pub(crate) fn codex_auth(dir: &Path) -> CodexAuth {
    let path = dir.join(CODEX_AUTH);
    let Ok(meta) = std::fs::metadata(&path) else {
        return CodexAuth::Missing;
    };
    if meta.len() == 0 {
        return CodexAuth::Empty;
    }
    let Ok(file) = std::fs::File::open(&path) else {
        return CodexAuth::Unreadable;
    };
    serde_json::from_reader::<_, AuthShape>(std::io::BufReader::new(file))
        .map_or(CodexAuth::Unreadable, CodexAuth::Shape)
}

/// Codex's `tokens.account_id` (an id, not a credential), streamed so
/// every token value is skipped.
pub(crate) fn codex_account_id(dir: &Path) -> Option<String> {
    let file = std::fs::File::open(dir.join(CODEX_AUTH)).ok()?;
    serde_json::from_reader::<_, IdShape>(std::io::BufReader::new(file))
        .ok()
        .and_then(|shape| shape.tokens?.account_id)
        .filter(|id| !id.is_empty())
}

/// What OpenCode's `auth.json` says, by shape.
pub(crate) enum OpenCodeAuth {
    /// No file.
    Missing,
    /// An empty file: a sign-in abandoned mid-write.
    Empty,
    /// Each entry's kind (`oauth`, `api`, `wellknown`: a kind, not a
    /// secret), in the file's order.
    Kinds(Vec<String>),
    /// There, but not readable as JSON.
    Unreadable,
}

/// OpenCode's `auth.json` in the data folder `dir`, streamed into each
/// entry's `type`: every other field (tokens, keys) is skipped while
/// parsing and never stored, logged or returned.
pub(crate) fn opencode_auth(dir: &Path) -> OpenCodeAuth {
    /// One entry: its kind only.
    #[derive(serde::Deserialize)]
    struct Entry {
        #[serde(default, rename = "type")]
        kind: String,
    }
    let path = dir.join(OPENCODE_AUTH);
    let Ok(meta) = std::fs::metadata(&path) else {
        return OpenCodeAuth::Missing;
    };
    if meta.len() == 0 {
        return OpenCodeAuth::Empty;
    }
    let Ok(file) = std::fs::File::open(&path) else {
        return OpenCodeAuth::Unreadable;
    };
    serde_json::from_reader::<_, std::collections::BTreeMap<String, Entry>>(
        std::io::BufReader::new(file),
    )
    .map_or(OpenCodeAuth::Unreadable, |entries| {
        OpenCodeAuth::Kinds(entries.into_values().map(|entry| entry.kind).collect())
    })
}

/// What Grok Build's `auth.json` says, by shape.
pub(crate) enum GrokAuth {
    /// No file.
    Missing,
    /// An empty file: a sign-in abandoned mid-write.
    Empty,
    /// Each entry's mode (`web_login`, `oidc`, `external`, `api_key`: a
    /// kind, not a secret).
    Modes(Vec<String>),
    /// There, but not readable as JSON.
    Unreadable,
}

/// Grok Build's `auth.json` in the home `dir`, streamed into each entry's
/// `auth_mode`: every other field (keys, tokens, email) is skipped while
/// parsing and never stored, logged or returned.
pub(crate) fn grok_auth(dir: &Path) -> GrokAuth {
    /// One entry: its mode only.
    #[derive(serde::Deserialize)]
    struct Entry {
        #[serde(default)]
        auth_mode: String,
    }
    let path = dir.join(GROK_AUTH);
    let Ok(meta) = std::fs::metadata(&path) else {
        return GrokAuth::Missing;
    };
    if meta.len() == 0 {
        return GrokAuth::Empty;
    }
    let Ok(file) = std::fs::File::open(&path) else {
        return GrokAuth::Unreadable;
    };
    serde_json::from_reader::<_, std::collections::BTreeMap<String, Entry>>(
        std::io::BufReader::new(file),
    )
    .map_or(GrokAuth::Unreadable, |entries| {
        GrokAuth::Modes(entries.into_values().map(|entry| entry.auth_mode).collect())
    })
}

/// Which sign-ins a Kimi Code home holds, by the files' presence only:
/// none is ever opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KimiSignIn {
    /// The membership's own sign-in (`kimi-code.json`, or 2.5's
    /// `kimi-code-env-<hash>.json`): a subscription.
    Membership,
    /// Another sign-in file, and no membership one: a Kimi Platform API
    /// key [Inferred from the layout; on the live checklist].
    Other,
    /// No sign-in file.
    None,
}

/// A sign-in file that is there and not empty (never opened).
fn filled(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.len() > 0)
}

/// Whether a file in Kimi Code's sign-ins folder is the membership's:
/// `kimi-code.json`, or 2.5's `kimi-code-env-<hash>.json`.
fn is_kimi_membership(name: &str) -> bool {
    name == KIMI_MEMBERSHIP
        || name
            .strip_prefix(KIMI_MEMBERSHIP_ENV_PREFIX)
            .and_then(|rest| rest.strip_suffix(".json"))
            .is_some_and(|hash| !hash.is_empty())
}

/// The membership's sign-in file in Kimi Code's sign-ins folder (`folder`),
/// when one is there and not empty: the older name first.
fn kimi_membership(folder: &Path) -> Option<std::path::PathBuf> {
    let older = folder.join(KIMI_MEMBERSHIP);
    if filled(&older) {
        return Some(older);
    }
    let mut found: Vec<_> = std::fs::read_dir(folder)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(is_kimi_membership)
                && filled(path)
        })
        .collect();
    found.sort();
    found.into_iter().next()
}

/// See [`KimiSignIn`]. `None` when the home can't be listed.
pub(crate) fn kimi_sign_in(home: &Path) -> Option<KimiSignIn> {
    std::fs::read_dir(home).ok()?;
    let folder = home.join(KIMI_CREDENTIALS);
    if kimi_membership(&folder).is_some() {
        return Some(KimiSignIn::Membership);
    }
    let other = std::fs::read_dir(&folder).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            let path = entry.path();
            path.extension().is_some_and(|ext| ext == "json") && filled(&path)
        })
    });
    Some(if other {
        KimiSignIn::Other
    } else {
        KimiSignIn::None
    })
}

/// `ZCode`'s sign-in file in its tree (`tree`, the `.zcode` folder):
/// presence and size only, never its contents (AJ-E1605 Req.2).
fn zcode_sign_in_metadata(tree: &Path) -> Option<std::fs::Metadata> {
    std::fs::metadata(tree.join(ZCODE_SIGN_IN_DIR).join(ZCODE_CREDENTIALS)).ok()
}

/// Whether `ZCode`'s tree (`tree`) holds a sign-in: its file is there and
/// not empty. Its contents are never opened. `None` when the account's
/// folder (`state_dir`) can't be listed.
pub(crate) fn zcode_signed_in(state_dir: &Path, tree: &Path) -> Option<bool> {
    std::fs::read_dir(state_dir).ok()?;
    Some(zcode_sign_in_metadata(tree).is_some_and(|meta| meta.is_file() && meta.len() > 0))
}

/// Whether Muse Code's config folder `config` holds its sign-in record:
/// the file is there and not empty. Its contents are never opened.
/// `None` when the account's folder (`state_dir`) can't be listed.
pub(crate) fn muse_signed_in(state_dir: &Path, config: &Path) -> Option<bool> {
    std::fs::read_dir(state_dir).ok()?;
    Some(
        std::fs::metadata(config.join(MUSE_AUTH))
            .is_ok_and(|meta| meta.is_file() && meta.len() > 0),
    )
}

/// Whether a Hermes home holds a provider sign-in: its `auth.json` is
/// there and not empty, or its shared Nous Portal sign-in is. Contents are
/// never opened (an API key in `.env` can't be told from other settings
/// without reading it, so it isn't). `None` when the home can't be listed.
pub(crate) fn hermes_signed_in(home: &Path) -> Option<bool> {
    std::fs::read_dir(home).ok()?;
    let filled =
        |path: &Path| std::fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.len() > 0);
    Some(
        filled(&home.join(HERMES_AUTH))
            || filled(&home.join(HERMES_SHARED_AUTH).join("nous_auth.json")),
    )
}

/// Whether this Mac's Keychain holds Muse Code's sign-in item, by its
/// service and account only: its secret is never asked for (no `-w`, no
/// `-g`). Couldn't tell when this run keeps away from the keychain, or it
/// didn't answer (0.5.11).
pub(crate) fn muse_keychain_item() -> juggler_adapter::keychain::Item {
    juggler_adapter::keychain::item(MUSE_KEYCHAIN_SERVICE, Some(MUSE_KEYCHAIN_ACCOUNT))
}

/// The shape of `auth.json` the probe needs — field names and presence;
/// `auth_mode` is a mode name, not a secret.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default)]
pub(crate) struct AuthShape {
    pub(crate) auth_mode: Option<String>,
    #[serde(rename = "OPENAI_API_KEY")]
    pub(crate) api_key: Present,
    pub(crate) tokens: Option<TokenShape>,
    pub(crate) personal_access_token: Present,
    pub(crate) bedrock_api_key: Present,
    pub(crate) bedrock_access_keys: Present,
}

/// The `tokens` object's shape (presence only).
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default)]
pub(crate) struct TokenShape {
    pub(crate) access_token: Present,
    pub(crate) refresh_token: Present,
}

/// The part of `auth.json` the identity probe keeps: the account id.
#[derive(Default, serde::Deserialize)]
#[serde(default)]
struct IdShape {
    tokens: Option<IdTokens>,
}

/// `tokens.account_id` only — the token values are skipped.
#[derive(Default, serde::Deserialize)]
#[serde(default)]
struct IdTokens {
    account_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The copy rules' path is the file the probe looks at.
    #[test]
    fn zcodes_sign_in_path_is_the_probed_file() {
        assert_eq!(
            Path::new(ZCODE_SIGN_IN_PATH),
            Path::new(ZCODE_SIGN_IN_DIR).join(ZCODE_CREDENTIALS)
        );
    }
}
