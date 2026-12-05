//! AJ-E2016: building blocks shared by every tool's adapter, so a new tool
//! is mostly data plus a few small impls. Nothing here names a tool.
//!
//! - [`layout`]: what differs between tools' config homes.
//! - [`child`]: a tool's process AI Juggler starts, ended and reaped.
//! - [`driven`]: the terminal launch a driven runtime starts from and
//!   resumes in.
//! - [`file_time`]: when a file changed or was made.
//! - [`home`]: scanning, inspecting, copying and adopting a config home.
//! - [`jsonl`]: reading a file one bounded line at a time.
//! - [`launch`]: the folder a launch runs in; a running tool's command.
//! - [`log_back`]: a session log read back from a point, whole lines only.
//! - [`prelude`]: the traits and types every tool's adapter module names.
//! - [`probe`]: finding an installed tool and asking its version.
//! - [`rpc_codec`]: what the JSON-RPC driven codecs read alike.
//! - [`shipped`]: what a command shipped (a commit, a pull request).
//! - [`sqlite`]: reading another tool's SQLite file without changing it.

#[cfg(test)]
pub(crate) mod bridge_sample;
pub(crate) mod child;
pub(crate) mod driven;
pub(crate) mod file_time;
pub(crate) mod home;
#[cfg(test)]
pub(crate) mod inventory_sample;
pub(crate) mod jsonl;
pub(crate) mod launch;
pub(crate) mod layout;
pub(crate) mod log_back;
pub(crate) mod prelude;
pub(crate) mod probe;
pub(crate) mod rpc_codec;
pub(crate) mod shipped;
pub(crate) mod sqlite;
pub(crate) mod store_turns;
