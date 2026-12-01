//! The operating-system seams (the cross-platform audit's C5): the one
//! place where what differs between macOS, Linux and Windows lives, so
//! "where does the Windows version go?" has one answer.
//!
//! - [`ai`]: whether this computer could have the system's own on-device
//!   AI model, and its chip (ADR-0034 §10).
//! - [`user`]: who this process runs as.
//! - [`apps`]: starting an installed app (one of its instances).
//! - [`file_trust`]: whose a file is, and whether a program is safe to run.
//! - [`code_trust`]: where AI Juggler's own helper programs are, and
//!   whether one may run (its owner and its code signature).
//! - [`private_fs`]: folders and files only this user can open.
//! - [`local_ipc`]: a local connection only this user can make.
//! - [`system`]: what this system calls this computer and its user, and
//!   whether the app's icon can carry a count.
//! - [`computer`] (AJ-E3829): what this computer is (model, chip, memory,
//!   system) and the user's locale and region, for Bot's facts.
//! - [`room`]: free disk space and memory, for the local cache's size.
//! - [`process`]: AI Juggler's own helper processes, with only what they need.
//! - [`transfer`]: a file's identity on disk, clones, and renames that never
//!   cross a disk (ADR-0031: a switch by move).
//! - [`os_prompt`] (AJ-E1547): the one gate every system prompt goes
//!   through, told first and never raised by background work.
//! - [`real_path`]: a path's one real spelling (links, `..`, case), so two
//!   spellings of one folder compare alike (AJ-E2315).
//!
//! Each seam has one implementation per platform. Where a platform has no
//! honest implementation yet, the seam says so (an `Unsupported` error, or
//! a type that can't be made there) rather than pretend: a check that
//! can't be made is a refusal, never a pass. On Windows today that is all
//! of [`user`], [`private_fs`] and [`local_ipc`]: telling who is on the
//! other end of a named pipe, or making a file owner-only, needs Win32
//! calls this workspace doesn't make without a vetted wrapper.
//!
//! This crate knows no tool, no product and no UI: adapters and features
//! call it, and keep their own words.
//!
//! Must not know: any tool, product or interface: it is the operating
//! system's seams.

#![cfg_attr(
    test,
    allow(clippy::pedantic, clippy::unwrap_used, clippy::expect_used)
)]

pub mod ai;
pub mod apps;
pub mod clock;
pub mod code_sign;
pub mod code_trust;
pub mod computer;
pub mod file_trust;
pub mod keychain;
pub mod local_ipc;
pub mod open_files;
pub mod os_prompt;
pub mod private_fs;
pub mod process;
pub mod real_path;
pub mod room;
pub mod safe_fs;
pub mod system;
pub mod thread;
pub mod transfer;
pub mod user;
pub mod wait;

/// The error a seam returns where this system has no implementation yet:
/// `what` isn't available here, said plainly.
#[must_use]
pub fn unsupported(what: &str) -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        format!("{what} isn't available on this system yet"),
    )
}

/// A type with no values: what a seam holds on a platform where it can't
/// be made, so code that would need one there can't be reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Never {}
