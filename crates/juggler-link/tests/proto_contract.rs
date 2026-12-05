//! AJ-E703 protocol contract gates (they replace `buf lint` +
//! `buf breaking`, which would need a third-party CLI in CI):
//!
//! 1. **Breaking-change check** — every field recorded in the committed
//!    snapshot (`proto/link.v1.snapshot`) must still exist with the same
//!    number and type. Additions are fine; removal or renumbering fails.
//!    Regenerate the snapshot with `AIJ_BLESS=1` after an ADDITIVE change.
//! 2. **Payload allowlist** — no message field may be named like a
//!    credential, key, token, or transcript (the pack fetch, AJ-E706, is
//!    the one sanctioned exception and is not in v1); pool content
//!    (D-32, AJ-E1705) is exactly the listed fields, inside `PoolDelta`.
//! 3. **Decode robustness** — random and mutated frames never panic the
//!    decoder (an in-CI stand-in for the 60 s fuzz run; the libFuzzer
//!    target lives in `fuzz/fuzz_targets/link_frame_decode.rs`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::pedantic,
    missing_docs
)]

use std::path::PathBuf;

use prost::Message;

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// `package.Message.field = number:type` lines, sorted.
fn current_fields() -> Vec<String> {
    let pool =
        protox::compile(["juggler/link/v1/link.proto"], [crate_dir().join("proto")]).unwrap();
    let mut lines = Vec::new();
    for file in &pool.file {
        let package = file.package();
        for message in &file.message_type {
            for field in &message.field {
                lines.push(format!(
                    "{package}.{}.{} = {}:{:?}{}",
                    message.name(),
                    field.name(),
                    field.number(),
                    field.r#type(),
                    if field.type_name().is_empty() {
                        String::new()
                    } else {
                        format!(" {}", field.type_name())
                    }
                ));
            }
        }
    }
    lines.sort();
    lines
}

#[test]
fn no_field_was_removed_or_renumbered() {
    let path = crate_dir().join("proto/link.v1.snapshot");
    let current = current_fields();
    if std::env::var_os("AIJ_BLESS").is_some() {
        std::fs::write(&path, current.join("\n") + "\n").unwrap();
    }
    let committed = std::fs::read_to_string(&path).expect("the snapshot is committed");
    for line in committed.lines().filter(|line| !line.trim().is_empty()) {
        assert!(
            current.iter().any(|now| now == line),
            "breaking change: `{line}` was removed, renumbered or retyped — reserve the field instead"
        );
    }
}

#[test]
fn no_field_can_carry_a_secret_or_a_transcript() {
    let forbidden = [
        "token",
        "password",
        "secret",
        "credential",
        "cookie",
        "private",
        "keychain",
        "transcript",
        "auth",
        "bearer",
        "api_key",
        "seed",
        // AJ-E706: a path never crosses the link (project roots travel
        // as digests; the one transcript-bearing message is the
        // user-clicked handover bundle, whose files have flat names).
        "path",
        "cwd",
        "dir",
    ];
    for line in current_fields() {
        let field = line
            .split(" = ")
            .next()
            .unwrap()
            .rsplit('.')
            .next()
            .unwrap()
            .to_ascii_lowercase();
        for word in forbidden {
            assert!(
                !field.contains(word),
                "`{line}` looks like it could carry `{word}`"
            );
        }
    }
}

/// AJ-E1515 (the Privacy page's Fleet line): what a paired Mac adds for
/// starting sessions and usage by machine is numbers and an id — exactly
/// these fields, these types. A new field in them fails here until it's
/// listed, and named on the Privacy page if it says more.
#[test]
fn what_starting_there_and_usage_by_machine_send_is_numbers_and_an_id() {
    let allowed = [
        "juggler.link.v1.CatalogDelta.last_day = 4:Message .juggler.link.v1.UsageTotals",
        "juggler.link.v1.CommandResult.started_instance_id = 5:String",
        "juggler.link.v1.UsageTotals.sessions = 3:Uint32",
        "juggler.link.v1.UsageTotals.since_ms = 4:Int64",
        "juggler.link.v1.UsageTotals.usd_est = 2:Double",
        "juggler.link.v1.UsageTotals.used_units = 1:Uint64",
    ];
    let current = current_fields();
    let added: Vec<&String> = current
        .iter()
        .filter(|line| {
            line.starts_with("juggler.link.v1.UsageTotals.")
                || line.starts_with("juggler.link.v1.CommandResult.started_instance_id ")
                || line.starts_with("juggler.link.v1.CatalogDelta.last_day ")
        })
        .collect();
    assert_eq!(added, allowed.iter().collect::<Vec<_>>());
    // Totals are numbers; the started session is an id (the node's own
    // session id, which its telemetry already carries).
    for line in &added {
        assert!(
            line.ends_with(":Uint32")
                || line.ends_with(":Int64")
                || line.ends_with(":Double")
                || line.ends_with(":Uint64")
                || line.ends_with("_instance_id = 5:String")
                || line.ends_with(".UsageTotals"),
            "{line}"
        );
    }
}

/// AJ-E1705 (D-32; the Privacy page's Fleet line): a pool's content
/// travels in exactly these fields, all inside `PoolDelta`, which only
/// `TelemetryDelta.pool` carries, and only for a pool its owner switched
/// on to span Macs (the node's per-item check, `transport.rs`). A new
/// field here fails until it's listed, and named on the Privacy page if
/// it says more. A message's words (`subject`, `body`) are pool content
/// and appear nowhere else.
#[test]
fn pool_content_travels_only_in_pool_delta_in_exactly_these_fields() {
    let allowed = [
        "juggler.link.v1.PoolDelta.message = 12:Message .juggler.link.v1.PoolMessage",
        "juggler.link.v1.PoolDelta.owner_machine_id = 1:String",
        "juggler.link.v1.PoolDelta.pool_id = 2:String",
        "juggler.link.v1.PoolDelta.roster = 11:Message .juggler.link.v1.PoolRoster",
        "juggler.link.v1.PoolDelta.spec = 10:Message .juggler.link.v1.PoolSpec",
        "juggler.link.v1.PoolMemberRule.custom_actions = 4:String",
        "juggler.link.v1.PoolMemberRule.level = 3:String",
        "juggler.link.v1.PoolMemberRule.member_ref = 1:String",
        "juggler.link.v1.PoolMemberRule.role = 2:String",
        "juggler.link.v1.PoolMessage.body = 5:String",
        "juggler.link.v1.PoolMessage.hops = 13:Uint32",
        "juggler.link.v1.PoolMessage.kind = 4:String",
        "juggler.link.v1.PoolMessage.message_id = 1:String",
        "juggler.link.v1.PoolMessage.reply_to = 12:String",
        "juggler.link.v1.PoolMessage.sender_name = 8:String",
        "juggler.link.v1.PoolMessage.sender_ref = 7:String",
        "juggler.link.v1.PoolMessage.sender_role = 9:String",
        "juggler.link.v1.PoolMessage.sender_session_id = 6:String",
        "juggler.link.v1.PoolMessage.sent_at_ms = 14:Int64",
        "juggler.link.v1.PoolMessage.subject = 3:String",
        "juggler.link.v1.PoolMessage.thread_id = 2:String",
        "juggler.link.v1.PoolMessage.to = 10:String",
        "juggler.link.v1.PoolMessage.to_machine_id = 11:String",
        "juggler.link.v1.PoolRoster.members = 1:Message .juggler.link.v1.PoolRosterEntry",
        "juggler.link.v1.PoolRosterEntry.account_label = 7:String",
        "juggler.link.v1.PoolRosterEntry.agent_tools = 9:Bool",
        "juggler.link.v1.PoolRosterEntry.member_ref = 2:String",
        "juggler.link.v1.PoolRosterEntry.name = 5:String",
        "juggler.link.v1.PoolRosterEntry.role = 4:String",
        "juggler.link.v1.PoolRosterEntry.session_id = 1:String",
        "juggler.link.v1.PoolRosterEntry.status_line = 8:String",
        "juggler.link.v1.PoolRosterEntry.tool_id = 6:String",
        "juggler.link.v1.PoolRosterEntry.via_ref = 3:String",
        "juggler.link.v1.PoolSpec.always_allowed = 13:String",
        "juggler.link.v1.PoolSpec.custom_actions = 4:String",
        "juggler.link.v1.PoolSpec.delivery_stopped = 6:Bool",
        "juggler.link.v1.PoolSpec.hop_limit = 5:Uint32",
        "juggler.link.v1.PoolSpec.level = 3:String",
        "juggler.link.v1.PoolSpec.members = 11:Message .juggler.link.v1.PoolMemberRule",
        "juggler.link.v1.PoolSpec.name = 2:String",
        "juggler.link.v1.PoolSpec.scope_every = 8:Bool",
        "juggler.link.v1.PoolSpec.scope_no_project = 10:Bool",
        "juggler.link.v1.PoolSpec.scope_root_digests = 9:String",
        "juggler.link.v1.PoolSpec.sealed = 7:Bool",
        "juggler.link.v1.PoolSpec.spans_macs = 1:Bool",
        "juggler.link.v1.PoolSpec.talk = 12:Message .juggler.link.v1.PoolTalkRule",
        "juggler.link.v1.PoolTalkRule.from_ref = 1:String",
        "juggler.link.v1.PoolTalkRule.rule = 3:String",
        "juggler.link.v1.PoolTalkRule.to_ref = 2:String",
        "juggler.link.v1.TelemetryDelta.pool = 15:Message .juggler.link.v1.PoolDelta",
    ];
    let current = current_fields();
    let pool: Vec<&String> = current
        .iter()
        .filter(|line| {
            line.starts_with("juggler.link.v1.Pool") || line.contains(" .juggler.link.v1.Pool")
        })
        .collect();
    assert_eq!(pool, allowed.iter().collect::<Vec<_>>());
    for line in &current {
        let field = line
            .split(" = ")
            .next()
            .unwrap()
            .rsplit('.')
            .next()
            .unwrap();
        if field == "body" || field == "subject" {
            assert!(
                line.starts_with("juggler.link.v1.PoolMessage."),
                "a message's words travel only as pool content: {line}"
            );
        }
    }
}

#[test]
fn random_and_mutated_frames_never_panic_the_decoder() {
    // A deterministic xorshift so failures reproduce.
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let valid = juggler_link::proto::ControlCommand {
        console_machine_id: "console-b".into(),
        nonce: vec![1; 16],
        sequence: 7,
        issued_at_ms: 1,
        action: Some(juggler_link::proto::control_command::Action::StopInstance(
            juggler_link::proto::StopInstance {
                instance_id: "inst-1".into(),
            },
        )),
    }
    .encode_to_vec();
    for round in 0..20_000 {
        let frame: Vec<u8> = if round % 2 == 0 {
            let len = (next() % 512) as usize;
            (0..len).map(|_| next() as u8).collect()
        } else {
            let mut mutated = valid.clone();
            let flips = 1 + (next() % 4) as usize;
            for _ in 0..flips {
                let at = (next() as usize) % mutated.len();
                mutated[at] ^= next() as u8;
            }
            mutated
        };
        let _ = juggler_link::proto::ControlCommand::decode(frame.as_slice());
        let _ = juggler_link::proto::TelemetryDelta::decode(frame.as_slice());
        let _ = juggler_link::proto::HelloRequest::decode(frame.as_slice());
    }
}
