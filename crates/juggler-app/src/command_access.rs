//! How a command treats the app, the Mac and the user's accounts: the
//! class every IPC command is registered with (`app_commands!` in the
//! crate root).

/// How a command treats the app, the Mac and the user's accounts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandAccess {
    /// Answers a question. It changes nothing the user or a later answer
    /// would see: nothing written to their files, vendor folders or
    /// AI Juggler's settings, no vendor CLI started, no process
    /// signalled, no network call, no secret returned, no one-time token
    /// issued, no permission prompt.
    ///
    /// On the way, some reads do the bookkeeping the app's own timers do
    /// anyway: the spawn-ledger reconcile, a stale cached `git status`, the
    /// search index's incremental pass, a usage-statistics count. The
    /// login-state probe opens a sign-in file only for its expiry, and
    /// asks the Keychain whether an item exists — never for its secret.
    ///
    /// Only reads may be served without the app's window: by the Dev-only
    /// read-only test bridge (`docs/qa/DEV-BRIDGE.md`).
    Read,
    /// Everything else, including reads that touch a secret (the vault
    /// key), return one (a pairing code), or create something on first
    /// use (the Fleet identity).
    Write,
}
