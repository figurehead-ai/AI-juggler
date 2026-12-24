//! AJ-E1001: Claude Code's identity probe reads only the `oauthAccount`
//! metadata of `.claude.json` — and never a credential file.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::pedantic)]

use juggler_adapter::IdentityProbe;
use juggler_adapters::claude_code::probe_claude_identity;

#[test]
fn a_signed_in_config_dir_reports_its_account_masked() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join(".claude.json"),
        r#"{"numStartups":3,"oauthAccount":{"accountUuid":"acct-123","emailAddress":"sam@example.com","organizationName":"Acme"}}"#,
    )
    .unwrap();
    assert_eq!(
        probe_claude_identity(dir.path()),
        IdentityProbe::SignedIn {
            subject: "acct-123".into(),
            label: "s…@example.com · Acme".into(),
            org: None,
        }
    );
}

/// SK-16: a personal Claude organisation is named after its email; the
/// label never shows that email in full beside its masked form.
#[test]
fn an_organisation_named_after_its_email_is_masked_too() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join(".claude.json"),
        r#"{"oauthAccount":{"accountUuid":"acct-1","emailAddress":"sam@example.com","organizationName":"sam@example.com's Organization"}}"#,
    )
    .unwrap();
    let label = match probe_claude_identity(dir.path()) {
        IdentityProbe::SignedIn { label, .. } => Some(label),
        _ => None,
    };
    assert_eq!(
        label.as_deref(),
        Some("s…@example.com · s…@example.com's Organization")
    );
}

#[test]
fn no_state_file_or_no_account_is_signed_out_and_garbage_is_unverifiable() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(probe_claude_identity(dir.path()), IdentityProbe::SignedOut);
    std::fs::write(dir.path().join(".claude.json"), r#"{"numStartups":1}"#).unwrap();
    assert_eq!(probe_claude_identity(dir.path()), IdentityProbe::SignedOut);
    std::fs::write(dir.path().join(".claude.json"), "not json").unwrap();
    assert!(matches!(
        probe_claude_identity(dir.path()),
        IdentityProbe::Unverifiable { .. }
    ));
}

#[test]
fn credential_content_never_reaches_the_probe_result() {
    let dir = tempfile::tempdir().unwrap();
    // A credentials file beside it, and a token-shaped field inside the
    // state file: neither may surface.
    std::fs::write(
        dir.path().join(".credentials.json"),
        r#"{"claudeAiOauth":{"accessToken":"sk-ant-oat01-SECRET"}}"#,
    )
    .unwrap();
    std::fs::write(
        dir.path().join(".claude.json"),
        r#"{"oauthAccount":{"accountUuid":"acct-9","emailAddress":"a@b.co","accessToken":"sk-ant-oat01-SECRET"}}"#,
    )
    .unwrap();
    let probe = format!("{:?}", probe_claude_identity(dir.path()));
    assert!(!probe.contains("SECRET"), "{probe}");
    assert!(
        !probe.contains("a@b.co"),
        "the full email is never shown: {probe}"
    );
}

#[test]
fn a_personal_plan_and_a_team_seat_on_one_login_name_their_organisations() {
    // D-35: one email, two subscriptions. The subject (the guard's id)
    // is the same; the organisation tells the two accounts apart.
    let probe = |org: &str, name: &str| {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(".claude.json"),
            format!(
                r#"{{"oauthAccount":{{"accountUuid":"acct-1","emailAddress":"sam@example.com","organizationUuid":"{org}","organizationName":"{name}"}}}}"#
            ),
        )
        .unwrap();
        probe_claude_identity(dir.path())
    };
    let seat = |probe: IdentityProbe| match probe {
        IdentityProbe::SignedIn { subject, org, .. } => Some((subject, org)),
        _ => None,
    };
    let personal = seat(probe("org-personal", "Personal"));
    let team = seat(probe("org-team", "Acme"));
    assert_eq!(
        personal,
        Some(("acct-1".to_owned(), Some("org-personal".to_owned())))
    );
    assert_eq!(
        team,
        Some(("acct-1".to_owned(), Some("org-team".to_owned())))
    );
}

/// 0.5.11 (the lost Account links): only a definite answer is a sign-out.
/// A file that can't be read, a folder that isn't there, and a sign-in
/// that names nothing are "couldn't tell"; a missing file in a folder
/// that's there, and a readable file with no sign-in, are signed out.
#[cfg(unix)]
#[test]
fn only_a_definite_answer_is_a_sign_out() {
    use juggler_adapters::claude_code::probe_claude_identity_in;
    use std::os::unix::fs::PermissionsExt;
    let unverifiable = |probe: IdentityProbe| matches!(probe, IdentityProbe::Unverifiable { .. });
    let home = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    // Missing in a folder that's there: signed out.
    assert_eq!(
        probe_claude_identity_in(dir.path(), home.path()),
        IdentityProbe::SignedOut
    );
    // A readable file with no sign-in: signed out.
    let file = dir.path().join(".claude.json");
    std::fs::write(&file, r#"{"numStartups":1}"#).unwrap();
    assert_eq!(
        probe_claude_identity_in(dir.path(), home.path()),
        IdentityProbe::SignedOut
    );
    // A sign-in with no account id and no email: couldn't tell.
    std::fs::write(&file, r#"{"oauthAccount":{"organizationName":"Acme"}}"#).unwrap();
    assert!(unverifiable(probe_claude_identity_in(
        dir.path(),
        home.path()
    )));
    // A file that can't be read: couldn't tell.
    std::fs::write(
        &file,
        r#"{"oauthAccount":{"accountUuid":"subject-a","emailAddress":"you@example.invalid"}}"#,
    )
    .unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    let probe = probe_claude_identity_in(dir.path(), home.path());
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert!(unverifiable(probe));
    // A folder that isn't there (a drive not mounted): couldn't tell.
    assert!(unverifiable(probe_claude_identity_in(
        &dir.path().join("gone"),
        home.path()
    )));
}

/// 0.5.11: the default folder's sign-in lives in `~/.claude.json`; a home
/// that can't be looked in is "couldn't tell", never a look at
/// `~/.claude/.claude.json` that finds nothing and reads a sign-out.
#[cfg(unix)]
#[test]
fn a_default_folder_whose_home_cant_be_looked_in_isnt_signed_out() {
    use juggler_adapters::claude_code::probe_claude_identity_in;
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    let default = home.join(".claude");
    std::fs::create_dir_all(&default).unwrap();
    std::fs::write(
        home.join(".claude.json"),
        r#"{"oauthAccount":{"accountUuid":"subject-a","emailAddress":"you@example.invalid"}}"#,
    )
    .unwrap();
    assert!(matches!(
        probe_claude_identity_in(&default, &home),
        IdentityProbe::SignedIn { .. }
    ));
    std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o000)).unwrap();
    let probe = probe_claude_identity_in(&default, &home);
    std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert!(
        matches!(probe, IdentityProbe::Unverifiable { .. }),
        "{probe:?}"
    );
}
