//! The isolation types on the wire (exported to TypeScript).

/// AJ-E308 Req.7: one named isolation-checklist row.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct IsolationRowInfo {
    /// Stable row id (`managed_dir_private`, …).
    pub id: &'static str,
    /// The user-facing line (exactly what was checked).
    pub label: String,
    /// True when the check passed; a fail BLOCKS \[Launch\], not \[Done\].
    pub pass: bool,
    /// 0.5.11: the check couldn't be made (the Mac's Keychain couldn't be
    /// asked): not a pass (`pass` is false), yet never a fail: it doesn't
    /// block \[Launch\], is never counted or shown as a pass, and the
    /// check can be run again.
    pub cant_check: bool,
    /// Evidence/note copy (the failing line names itself).
    pub detail: String,
}

impl IsolationRowInfo {
    /// Whether the row blocks \[Launch\]: a fail does; a pass doesn't,
    /// and neither does a check that couldn't be made (0.5.11).
    #[must_use]
    pub const fn blocks_launch(&self) -> bool {
        !self.pass && !self.cant_check
    }
}
