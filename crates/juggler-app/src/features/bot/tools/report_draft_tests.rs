//! ADR-0042 §9's code cases for `draft_report_prefs`, and J22's two new
//! reads: a draft writes nothing and takes a subject only from an issued
//! handle and a time or number only from the user's words; `settings_read`
//! and `pool_messages` read only what they are allowed to.
#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use crate::features::ai::tools::registry::register_all;
use crate::features::ai::tools::{ConfirmDraft, RefTable, ToolCx, ToolError};
use crate::features::bot::dto::BotRowKind;
use crate::features::bot::tools::tests::{Fixture, cx, stop};
use crate::features::bot::world::empty_row;

fn drafted(
    args: serde_json::Value,
    said: &[String],
    refs: &RefTable,
) -> Result<ConfirmDraft, ToolError> {
    let fixture = Fixture::new();
    let stop = stop();
    let registry = register_all().unwrap();
    let cx = ToolCx {
        user_words: said,
        model: None,
        ..cx(&fixture, refs, &stop, true)
    };
    registry
        .get("draft_report_prefs")
        .unwrap()
        .call(&args, &cx)
        .map(|out| out.draft.unwrap())
}

#[test]
fn a_report_setting_is_drafted_from_the_users_words_and_an_issued_handle() {
    let said =
        vec!["only the Team pool in my reports, none before 9, and keep them short".to_owned()];
    let mut refs = RefTable::default();
    let pool = empty_row(BotRowKind::Pool, "pool-team".to_owned(), "Team".to_owned());
    let handle = refs.issue(&pool);
    let only = drafted(
        serde_json::json!({"slot": "scope_only", "subject": handle, "value": ""}),
        &said,
        &refs,
    )
    .unwrap();
    assert!(matches!(
        only,
        ConfirmDraft::ReportPrefs { ref changes } if changes[0].subject.as_ref().is_some_and(|s| s.id == "pool-team" && s.kind == "pool")
    ));
    let short = drafted(
        serde_json::json!({"slot": "length", "subject": "", "value": "short"}),
        &said,
        &refs,
    )
    .unwrap();
    assert!(
        matches!(short, ConfirmDraft::ReportPrefs { ref changes } if changes[0].value == "short")
    );
    let nine = drafted(
        serde_json::json!({"slot": "active_hours", "subject": "", "value": "09:00-19:00"}),
        &["no reports before 9 or after 19".to_owned()],
        &refs,
    )
    .unwrap();
    assert!(
        matches!(nine, ConfirmDraft::ReportPrefs { ref changes } if changes[0].value["from"] == "09:00")
    );
}

#[test]
fn a_time_number_or_subject_traced_only_to_the_model_is_refused() {
    let said = vec!["keep my reports short".to_owned()];
    let refs = RefTable::default();
    // 8 was never written by the user.
    assert!(matches!(
        drafted(
            serde_json::json!({"slot": "times", "subject": "", "value": "08:00"}),
            &said,
            &refs
        ),
        Err(ToolError::Refused(_))
    ));
    assert!(matches!(
        drafted(
            serde_json::json!({"slot": "daily_cap", "subject": "", "value": "4"}),
            &said,
            &refs
        ),
        Err(ToolError::Refused(_))
    ));
    // A handle the run never issued.
    assert!(matches!(
        drafted(
            serde_json::json!({"slot": "scope_only", "subject": "r7", "value": ""}),
            &said,
            &refs
        ),
        Err(ToolError::UnknownRef(_))
    ));
    // Out of the slot's range.
    assert!(matches!(
        drafted(
            serde_json::json!({"slot": "emphasis", "subject": "", "value": "more gossip"}),
            &said,
            &refs
        ),
        Err(ToolError::Refused(_))
    ));
}

#[test]
fn pool_messages_are_read_only_on_this_computer_and_only_with_last_messages_on() {
    let fixture = Fixture::new();
    let stop = stop();
    let registry = register_all().unwrap();
    let mut refs = RefTable::default();
    let handle = refs.issue(&empty_row(
        BotRowKind::Pool,
        "pool-team".to_owned(),
        "Team".to_owned(),
    ));
    let tool = registry.get("pool_messages").unwrap();
    let args = serde_json::json!({"pool": handle});
    let off = tool
        .call(&args, &cx(&fixture, &refs, &stop, false))
        .unwrap();
    assert!(off.quoted.is_empty());
    assert!(off.facts.iter().any(|f| f.contains("Last messages is off")));
    let away = ToolCx {
        on_device: false,
        ..cx(&fixture, &refs, &stop, true)
    };
    assert_eq!(tool.call(&args, &away).unwrap_err(), ToolError::NotOffered);
    let settings = registry.get("settings_read").unwrap();
    assert!(matches!(
        settings.call(
            &serde_json::json!({"area": "secrets"}),
            &cx(&fixture, &refs, &stop, true)
        ),
        Err(ToolError::BadArgs { .. })
    ));
}
