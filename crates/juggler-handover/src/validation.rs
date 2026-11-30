//! AJ-E210 — the ordered-pair validation matrix (D-04): the single
//! source of truth that graduates a pair out of "Beta" labelling.
//!
//! Three layers, never conflated:
//! 1. **`mechanism_green`** — the pair's SHAPE (its E203 disposition
//!    table) is proven end-to-end over the fake harness in CI
//!    (bundle → pack IR → install → rebuild). Green fixtures prove
//!    OUR mechanism; they NEVER promote a fidelity badge (the
//!    handover rule: stub/fake results never validate a pair).
//! 2. **`ci_green`** — both sides' REAL adapters have green fixture
//!    rows (version-tagged corpus). Today that is `claude-code` and
//!    `codex` (AJ-E1304: synthetic 0.163.0 rollouts through the real
//!    adapter and the app's switch); `ZCode` rows record
//!    `ci_green: false` — unproven, never silently skipped.
//! 3. **`dogfood`** — one live cell on real binaries, recorded by a
//!    human on this Mac (before/after sha256 + continuity verdict). A
//!    FAILING cell lowers the advertised ceiling one level until fixed
//!    (Req.4) and holds the pair back.
//!
//! D-127: a pair is **validated**, and the product offers it, when its
//! CI row is green and every area of it was decided live in the AJ-E808
//! register (the lab's runs are the live cells; `Register::pair_validated`).
//! Its badge is then the fidelity words alone. Any other pair is hidden
//! unless the user turned on beta switches (Settings › Switching), and
//! reads "… · Beta" there. Never "proven" or "lossless" on screen (D-11).

use crate::fidelity::FidelityLabel;

/// The live-dogfood verdict for one pair cell (human-recorded).
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum DogfoodVerdict {
    /// Target resumed and its next turn answered a question only
    /// answerable from pre-switch context (the §H8 bar).
    Pass {
        /// What the continuity check asked and got back.
        continuity_note: String,
    },
    /// The cell failed — the pair's advertised ceiling drops one
    /// level until fixed and re-run.
    Fail {
        /// The §9/S-F failure taxonomy id or free-form reason.
        reason: String,
    },
}

/// One recorded live dogfood cell (the matrix's third layer).
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct DogfoodCell {
    /// ISO date the cell ran.
    pub at: String,
    /// Project shape (tiny / monorepo / worktree / compacted-long /
    /// subagent-heavy).
    pub project_shape: String,
    /// sha256 of the source transcript BEFORE the switch.
    pub source_sha256: String,
    /// sha256 of the target transcript AFTER the resume.
    pub target_sha256: String,
    /// The verdict.
    pub verdict: DogfoodVerdict,
}

/// The switch mechanism a pair supports at its researched ceiling.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum PairMechanism {
    /// T2 transplant (bundle → install).
    Transplant,
    /// T3 replay (pack → re-feed).
    Replay,
    /// Pack-only (Gemini CLI / `OpenCode` / future — F0, SPEC:140).
    PackOnly,
}

/// One row of the ordered-pair validation matrix.
#[derive(Clone, PartialEq, Debug, serde::Serialize)]
pub struct PairCell {
    /// Source provider id.
    pub from: String,
    /// Target provider id.
    pub to: String,
    /// The researched ceiling (E203 label) BEFORE validation gating.
    pub researched_ceiling: FidelityLabel,
    /// The pair's switch mechanism at the ceiling.
    pub mechanism: PairMechanism,
    /// The pair's shape is proven over the fake harness in CI.
    pub mechanism_green: bool,
    /// Both sides' REAL adapters have green fixture rows.
    pub ci_green: bool,
    /// The recorded live dogfood cell, when one exists.
    pub dogfood: Option<DogfoodCell>,
    /// Honest notes (blocks, pending adapters) — surfaced verbatim.
    pub notes: Vec<String>,
}

impl PairCell {
    /// The advertised ceiling: the researched ceiling, lowered ONE
    /// level per FAILED dogfood cell until fixed (Req.4). A pending
    /// cell lowers nothing — absence of evidence is not failure.
    /// (A red CI row blocks the release at the gate itself: the
    /// `validation_matrix` test is that gate; it cannot ship.)
    #[must_use]
    pub fn advertised_ceiling(&self) -> FidelityLabel {
        let failed = self
            .dogfood
            .as_ref()
            .is_some_and(|cell| matches!(cell.verdict, DogfoodVerdict::Fail { .. }));
        if failed {
            self.researched_ceiling.lowered()
        } else {
            self.researched_ceiling
        }
    }

    /// Validated (D-127: the product offers it) = the real CI row green,
    /// every area of the pair decided live in the AJ-E808 register, and
    /// no live cell recorded on this Mac failing. Fake-harness mechanism
    /// green never counts (handover rule), and no version number gates it
    /// (D-128: a new major only makes the register's cells due).
    #[must_use]
    pub fn validated(&self) -> bool {
        self.validated_against(crate::register::embedded())
    }

    /// [`Self::validated`] against a given register.
    #[must_use]
    pub fn validated_against(&self, register: &crate::register::Register) -> bool {
        let failed = self
            .dogfood
            .as_ref()
            .is_some_and(|cell| matches!(cell.verdict, DogfoodVerdict::Fail { .. }));
        self.ci_green && !failed && register.pair_validated(&self.from, &self.to)
    }

    /// The wire badge the UI renders: what the switch carries in words
    /// ("Same conversation, another app"), and "· Beta" on one the user
    /// sees only with beta switches on — never "lossless" below F4
    /// (D-11), never "proven" (D-127).
    #[must_use]
    pub fn badge(&self) -> String {
        let words = self.advertised_ceiling().user_label();
        if self.validated() {
            words.to_owned()
        } else {
            format!("{words} · Beta")
        }
    }

    /// The one-line status for the table of which switches are tested
    /// (Accounts), in plain words.
    #[must_use]
    pub fn status_words(&self) -> String {
        if let Some(DogfoodCell {
            at,
            verdict: DogfoodVerdict::Fail { reason },
            ..
        }) = &self.dogfood
        {
            return format!(
                "Failed when tried by hand {at}: {reason}. It promises one level less until fixed"
            );
        }
        if self.validated() {
            return "Tested: every part of the switch was tried with the real tools".to_owned();
        }
        if !self.ci_green {
            return "In beta: the automatic tests with the real tools aren't in place yet"
                .to_owned();
        }
        let decided = crate::register::embedded()
            .pair(&self.from, &self.to)
            .map_or(0, |pair| {
                pair.cells
                    .iter()
                    .filter(|cell| cell.verdict != crate::register::Verdict::Unvalidated)
                    .count()
            });
        format!(
            "In beta: {decided} of {} parts tried with the real tools so far",
            crate::register::AREAS.len()
        )
    }
}

/// Providers whose real adapters carry green fixture rows in CI.
const REAL_ADAPTERS: [&str; 2] = ["claude-code", "codex"];

/// AJ-E1601 (D-34): what a pair's side has after the tool's id when the
/// profile runs that tool through another service (`claude-code+service`).
pub const THROUGH_SERVICE: &str = "+service";

/// The side of a pair for `tool` run through another service.
#[must_use]
pub fn through_service(tool: &str) -> String {
    format!("{tool}{THROUGH_SERVICE}")
}

/// The tool a pair's side runs: the side without [`THROUGH_SERVICE`].
#[must_use]
pub fn side_tool(side: &str) -> &str {
    side.strip_suffix(THROUGH_SERVICE).unwrap_or(side)
}

/// Whether a pair's side runs its tool through another service.
#[must_use]
pub fn is_through_service(side: &str) -> bool {
    side.ends_with(THROUGH_SERVICE)
}

/// The same tool, with another service on one side or both (AJ-E1601).
/// The conversation moves as a same-tool switch's does, but the model
/// behind it changes, and whether the service takes a conversation
/// another provider started is untried: no test with the real tools runs
/// for it, so it is never proven, and never the one-click switch.
fn through_service_rows() -> Vec<PairCell> {
    let mut rows = Vec::new();
    for tool in REAL_ADAPTERS {
        for (from, to) in [
            (tool.to_owned(), through_service(tool)),
            (through_service(tool), tool.to_owned()),
            (through_service(tool), through_service(tool)),
        ] {
            rows.push(PairCell {
                from,
                to,
                researched_ceiling: FidelityLabel::F3,
                mechanism: PairMechanism::Transplant,
                mechanism_green: true,
                ci_green: false,
                dogfood: None,
                notes: vec![
                    "Another service answers on one side: the model changes, and whether it takes the conversation as it is hasn't been tried, so this switch stays in beta".to_owned(),
                ],
            });
        }
    }
    rows
}

/// The researched matrix (pass2/02 §10 pairs). `mechanism_green` and
/// `ci_green` are release facts asserted by the
/// `validation_matrix` test — this table and that test move together.
#[must_use]
pub fn validation_matrix() -> Vec<PairCell> {
    let mut rows = Vec::new();
    let same = |from: &str, to: &str, ceiling, notes| PairCell {
        from: from.to_owned(),
        to: to.to_owned(),
        researched_ceiling: ceiling,
        mechanism: PairMechanism::Transplant,
        mechanism_green: true, // fake-shape fixtures run for every row (the matrix test)
        ci_green: REAL_ADAPTERS.contains(&from) && REAL_ADAPTERS.contains(&to),
        dogfood: None, // live cells are RECORDED, never asserted here
        notes,
    };
    // A same-tool transplant resumes the same conversation on the new
    // account (AJ-E1540): F3, "Same conversation, another app", as the
    // switch screen says, compacted or not (D-03 amendment). The
    // beta words carry how sure that is (AJ-E1543).
    rows.push(same(
        "claude-code",
        "claude-code",
        FidelityLabel::F3,
        vec![],
    ));
    rows.push(same(
        "codex",
        "codex",
        FidelityLabel::F3,
        vec!["Tested on sample Codex 0.163.0 sessions only; resuming a copied long session is unproven until it's tried by hand".to_owned()],
    ));
    // Z Code's transplant is off (below): the row never promises a move
    // that can't run, so it stays at the replay's F1.
    rows.push(same(
        "zcode",
        "zcode",
        FidelityLabel::F1,
        vec![
            "Not available: Z Code keeps the chat in a database whose layout changes between versions, so moving it stays off until it works on two versions".to_owned(),
        ],
    ));
    // Into Z Code the ceiling stays F0 (re-derived 2026-11-28, AJ-E1605
    // R6): it once rested on "its terminal takes no first message", stale
    // since round 3 (Z Code runs only through its app server). It rests now
    // on the switch itself: a replay starts its target with the story as a
    // first message (`LaunchMode::Primed`), and Z Code's driven start takes
    // none (`Plan` carries no prompt; its terminal is refused), so a switch
    // into it can't replay. What does come in is a handover, through Z
    // Code's own import (`importedHistory`, no model call): notes, F0.
    for (from, to, ceiling, note) in [
        (
            "claude-code",
            "codex",
            FidelityLabel::F1,
            "Replays the story into a new Codex session; tested with stand-in tools",
        ),
        (
            "codex",
            "claude-code",
            FidelityLabel::F1,
            "Replays a Codex session's story; tested with stand-in tools",
        ),
        (
            "claude-code",
            "zcode",
            FidelityLabel::F0,
            "Handover notes only: a switch starts its target with the story as a first message, and Z Code takes none (its app ships no terminal, and its app server opens a session empty or with a chat it imports); a handover comes in through Z Code's own import, with no model call",
        ),
        (
            "zcode",
            "claude-code",
            FidelityLabel::F1,
            "A Z Code session's chat is read for a saved handover; switching from it waits for the live check",
        ),
        (
            "codex",
            "zcode",
            FidelityLabel::F0,
            "Handover notes only: a switch starts its target with the story as a first message, and Z Code takes none (its app ships no terminal, and its app server opens a session empty or with a chat it imports); a handover comes in through Z Code's own import, with no model call",
        ),
        (
            "zcode",
            "codex",
            FidelityLabel::F1,
            "A Z Code session's chat is read for a saved handover; switching from it waits for the live check",
        ),
    ] {
        rows.push(PairCell {
            from: from.to_owned(),
            to: to.to_owned(),
            researched_ceiling: ceiling,
            mechanism: PairMechanism::Replay,
            mechanism_green: true,
            ci_green: REAL_ADAPTERS.contains(&from) && REAL_ADAPTERS.contains(&to),
            dogfood: None,
            notes: vec![note.to_owned()],
        });
    }
    for target in ["gemini-cli", "opencode"] {
        rows.push(PairCell {
            from: "claude-code".to_owned(),
            to: target.to_owned(),
            researched_ceiling: FidelityLabel::F0,
            mechanism: PairMechanism::PackOnly,
            mechanism_green: true,
            ci_green: false,
            dogfood: None,
            notes: vec![
                "Handover notes only: starting this tool from a story isn't planned for the beta"
                    .to_owned(),
            ],
        });
    }
    rows.extend(through_service_rows());
    rows
}

/// One pair's cell from the researched matrix.
#[must_use]
pub fn pair_cell(from: &str, to: &str) -> Option<PairCell> {
    validation_matrix()
        .into_iter()
        .find(|row| row.from == from && row.to == to)
}

/// Merges a RECORDED dogfood cell into the researched row (the app
/// read side: static row + persisted cell). A recorded cell for an
/// unknown pair is refused (never silently invented).
#[must_use]
pub fn with_dogfood(mut row: PairCell, cell: DogfoodCell) -> PairCell {
    row.dogfood = Some(cell);
    row
}

/// The advertised badge for an ordered pair as the switch surfaces
/// render it (E209's `pair_badge`, gated by the matrix). Unknown
/// pairs degrade to the honest F0 Beta floor.
#[must_use]
pub fn advertised_badge(from: &str, to: &str, dogfood: Option<&DogfoodCell>) -> String {
    match pair_cell(from, to) {
        Some(row) => {
            let row = match dogfood {
                Some(cell) => with_dogfood(row, cell.clone()),
                None => row,
            };
            row.badge()
        }
        None => "Handover notes · Beta".to_owned(),
    }
}

/// The advertised badge derived straight from the researched E203
/// table (no recorded cells) — the pure-computation path tests pin.
#[must_use]
pub fn researched_badge(from: &str, to: &str) -> String {
    match pair_cell(from, to) {
        Some(row) => row.badge(),
        None => "Handover notes · Beta".to_owned(),
    }
}

/// The ceiling for an ordered pair after validation gating — used by
/// the ranking fidelity slot so a failed cell's lowered ceiling also
/// drops the score input (the label IS the score). Unknown pairs
/// floor at 0.0 (F0).
#[must_use]
pub fn advertised_ceiling_number(from: &str, to: &str, dogfood: Option<&DogfoodCell>) -> f64 {
    match pair_cell(from, to) {
        Some(row) => {
            let row = match dogfood {
                Some(cell) => with_dogfood(row, cell.clone()),
                None => row,
            };
            f64::from(row.advertised_ceiling().wire_index()) / 4.0
        }
        None => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fidelity::FidelityLabel as L;

    fn passing_cell() -> DogfoodCell {
        DogfoodCell {
            at: "2026-10-16".to_owned(),
            project_shape: "tiny".to_owned(),
            source_sha256: "aa".to_owned(),
            target_sha256: "bb".to_owned(),
            verdict: DogfoodVerdict::Pass {
                continuity_note: "asked for the pre-switch file name; answered".to_owned(),
            },
        }
    }

    #[test]
    fn matrix_enumerates_every_researched_pair_exactly_once() {
        let rows = validation_matrix();
        // 3 same-provider + 6 cross + 2 pack-only + 6 through another
        // service (AJ-E1601).
        assert_eq!(rows.len(), 17);
        let mut seen = std::collections::BTreeSet::new();
        for row in &rows {
            assert!(
                seen.insert((row.from.clone(), row.to.clone())),
                "no dup rows"
            );
        }
        for pair in [
            ("claude-code", "claude-code"),
            ("codex", "codex"),
            ("zcode", "zcode"),
            ("claude-code", "codex"),
            ("codex", "claude-code"),
            ("claude-code", "zcode"),
            ("zcode", "claude-code"),
            ("codex", "zcode"),
            ("zcode", "codex"),
            ("claude-code", "gemini-cli"),
            ("claude-code", "opencode"),
        ] {
            assert!(pair_cell(pair.0, pair.1).is_some(), "{pair:?} present");
        }
    }

    #[test]
    fn the_same_tool_through_another_service_is_never_a_proven_switch() {
        for tool in REAL_ADAPTERS {
            let side = through_service(tool);
            assert_eq!(side_tool(&side), tool);
            assert!(is_through_service(&side) && !is_through_service(tool));
            for (from, to) in [(tool, side.as_str()), (side.as_str(), tool), (&side, &side)] {
                let row = with_dogfood(pair_cell(from, to).unwrap(), passing_cell());
                // Even tried by hand, it stays beta: no real-tool CI row.
                assert!(!row.ci_green, "{from}→{to}");
                assert!(!row.validated(), "{from}→{to}");
                assert!(row.badge().ends_with("· Beta"), "{from}→{to}");
                assert!(!row.notes.is_empty());
                // So the fidelity engine caps it below the one-click door.
                let mut input = crate::fidelity::base_dispositions(from, to);
                input.flags.validated = row.validated();
                let scored = crate::fidelity::score_pair(&input);
                assert!(scored.label <= FidelityLabel::F1, "{from}→{to}");
                assert!(
                    scored.caps.iter().any(|cap| cap.cap == "unvalidated-pair"),
                    "{from}→{to}"
                );
            }
        }
    }

    #[test]
    fn another_tool_is_never_the_same_conversation() {
        // The 0.2 re-render: a gallery fixture called a Claude → Codex
        // target "Same conversation, another app". The real badge comes
        // from this matrix, which keeps a cross-tool pair a handover.
        for row in validation_matrix() {
            if side_tool(&row.from) == side_tool(&row.to) {
                continue;
            }
            assert!(
                row.mechanism != PairMechanism::Transplant,
                "{}→{}",
                row.from,
                row.to
            );
            assert!(
                row.advertised_ceiling() <= FidelityLabel::F1,
                "{}→{}",
                row.from,
                row.to
            );
            assert!(
                !row.badge().starts_with("Same conversation"),
                "{}→{}: {}",
                row.from,
                row.to,
                row.badge()
            );
        }
        assert!(
            pair_cell("claude-code", "codex")
                .unwrap()
                .badge()
                .starts_with("Full story, fresh start")
        );
    }

    #[test]
    fn a_row_validates_only_with_real_ci_and_every_area_decided_live() {
        for row in validation_matrix() {
            let decided = crate::register::embedded().pair_validated(&row.from, &row.to);
            assert_eq!(
                row.validated(),
                row.ci_green && decided,
                "{}→{}",
                row.from,
                row.to
            );
            assert_eq!(row.badge().ends_with(" · Beta"), !row.validated());
            for word in ["lossless", "proven"] {
                assert!(
                    !row.badge().to_lowercase().contains(word),
                    "{}",
                    row.badge()
                );
                assert!(
                    !row.status_words().to_lowercase().contains(word),
                    "{}",
                    row.status_words()
                );
            }
        }
    }

    #[test]
    fn a_passing_cell_validates_only_real_ci_rows() {
        let claude = with_dogfood(
            pair_cell("claude-code", "claude-code").unwrap(),
            passing_cell(),
        );
        // AJ-E808: a passing live cell alone doesn't validate — every
        // area must be decided in the register.
        let open = crate::register::Register {
            schema: 1,
            note: String::new(),
            pairs: vec![],
        };
        assert!(!claude.validated_against(&open));
        // With every area PASS, it validates, on any version of the tools
        // (D-128: a new major only makes the cells due).
        let register = crate::register::Register {
            schema: 1,
            note: String::new(),
            pairs: vec![crate::register::Pair {
                from: "claude-code".to_owned(),
                to: "claude-code".to_owned(),
                cells: crate::register::AREAS
                    .iter()
                    .map(|area| crate::register::tests::live_pass(area))
                    .collect(),
            }],
        };
        assert!(claude.validated_against(&register));
        let codex = with_dogfood(pair_cell("codex", "codex").unwrap(), passing_cell());
        assert!(
            !codex.validated_against(&open),
            "no pair validates while its register cells are open"
        );
    }

    #[test]
    fn a_failing_cell_lowers_the_ceiling_one_level_until_fixed() {
        let mut failed = passing_cell();
        failed.verdict = DogfoodVerdict::Fail {
            reason: "S-F4: rules ring lost in translation".to_owned(),
        };
        let row = with_dogfood(pair_cell("claude-code", "claude-code").unwrap(), failed);
        assert_eq!(row.advertised_ceiling(), L::F2, "F3 lowered one level");
        assert!(!row.validated());
        assert_eq!(
            row.badge(),
            "Same conversation, another app (a check failed) · Beta"
        );
        assert!(row.status_words().contains("promises one level less"));
    }

    #[test]
    fn pending_cells_and_zcode_blocks_read_honestly() {
        let rows = validation_matrix();
        let z2z = rows
            .iter()
            .find(|r| r.from == "zcode" && r.to == "zcode")
            .unwrap();
        assert!(z2z.notes.iter().any(|n| n.starts_with("Not available")));
        assert_eq!(z2z.advertised_ceiling(), L::F1, "blocked ≠ lowered");
        let claude_zcode = rows
            .iter()
            .find(|r| r.from == "claude-code" && r.to == "zcode")
            .unwrap();
        assert_eq!(claude_zcode.researched_ceiling, L::F0, "prime stays F0");
        // A real-tool row not decided in every part says how far it got.
        if let Some(pending) = rows.iter().find(|r| r.ci_green && !r.validated()) {
            assert!(
                pending.status_words().starts_with("In beta: "),
                "{}",
                pending.status_words()
            );
            assert!(
                pending
                    .status_words()
                    .contains("parts tried with the real tools")
            );
        }
    }

    #[test]
    fn advertised_badge_degrades_unknown_pairs_to_f0_beta() {
        assert_eq!(
            advertised_badge("claude-code", "unknown-cli", None),
            "Handover notes · Beta"
        );
        // A pair not decided in every part is still in beta …
        assert!(researched_badge("codex", "codex").ends_with(" · Beta"));
        // … and Claude → Claude graduated once its file history passed
        // live (the c2c suite, 2026-11-18, D-127).
        assert_eq!(
            researched_badge("claude-code", "claude-code"),
            "Same conversation, another app"
        );
    }

    #[test]
    fn advertised_ceiling_number_never_exceeds_the_researched_score() {
        // claude→claude researches F3 (0.75, AJ-E1543); the number
        // matches and a failed cell drops it a level.
        let n = advertised_ceiling_number("claude-code", "claude-code", None);
        assert!((n - 0.75).abs() < 1e-9);
        let mut failed = passing_cell();
        failed.verdict = DogfoodVerdict::Fail {
            reason: "S-F6".to_owned(),
        };
        let lowered = advertised_ceiling_number("claude-code", "claude-code", Some(&failed));
        assert!((lowered - 0.5).abs() < 1e-9, "F3 → F2");
        assert_eq!(
            advertised_ceiling_number("claude-code", "unknown-cli", None),
            0.0
        );
    }
}
