//! H48: the live preview's consent gate reads its session's config folder
//! (the `accounts` row its launch settings run on), and the switch a
//! desktop App's Settings sets is what lets the preview run.

use juggler_core::model::{AccountId, InstanceKind, SessionStatus};
use juggler_core::storage::Storage;

use super::{preview_consent, set_preview_opt_in};
use crate::error::AppError;
use crate::test_support::{account, instance, launch_settings};

/// A desktop session of launch settings `recipe`.
fn desktop_session(id: &str, recipe: &str) -> juggler_core::model::InstanceRecord {
    let mut record = instance(id, recipe, SessionStatus::Running, "/tmp".into());
    record.kind = InstanceKind::Desktop;
    record
}

/// One folder ("work") two desktop Apps share, and another ("side").
fn storage() -> Storage {
    let storage = Storage::open_in_memory().unwrap();
    for (id, label) in [("work", "Work"), ("side", "Side")] {
        storage
            .accounts()
            .insert(&account(
                id,
                "claude-code",
                label,
                format!("/tmp/{id}").into(),
            ))
            .unwrap();
    }
    for (recipe, folder) in [("rec-a", "work"), ("rec-b", "work"), ("rec-c", "side")] {
        storage
            .profiles()
            .insert(&launch_settings(recipe, "fixture", folder))
            .unwrap();
    }
    storage
}

#[test]
fn off_by_default_and_the_refusal_says_where_to_turn_it_on() {
    let storage = storage();
    let refused = preview_consent(&storage, &desktop_session("s1", "rec-a")).unwrap_err();
    assert!(
        matches!(refused, AppError::Validation { .. }),
        "{refused:?}"
    );
    let AppError::Validation { subject, message } = refused else {
        return;
    };
    assert_eq!(subject, "live preview");
    assert!(message.contains("Work"), "{message}");
    assert!(message.contains("the App's Settings"), "{message}");
}

#[test]
fn turning_it_on_lets_the_preview_run_for_every_app_on_that_folder_only() {
    let storage = storage();
    let on = set_preview_opt_in(&storage, &AccountId::new("work"), true).unwrap();
    assert!(on.preview_opt_in);
    // Both desktop Apps on "work" may preview; "side" stays off.
    preview_consent(&storage, &desktop_session("s1", "rec-a")).unwrap();
    preview_consent(&storage, &desktop_session("s2", "rec-b")).unwrap();
    assert!(preview_consent(&storage, &desktop_session("s3", "rec-c")).is_err());
    // Off again refuses again: the switch is the permanent off.
    set_preview_opt_in(&storage, &AccountId::new("work"), false).unwrap();
    assert!(preview_consent(&storage, &desktop_session("s1", "rec-a")).is_err());
}

#[test]
fn an_unknown_folder_is_an_error_not_a_silent_opt_in() {
    let storage = storage();
    assert!(set_preview_opt_in(&storage, &AccountId::new("gone"), true).is_err());
}
