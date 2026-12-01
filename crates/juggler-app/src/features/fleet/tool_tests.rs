//! R13: a peer's launch setting carries its tool's id for the logo; the
//! receiver reads either form a peer sends, the id or the tool's name.

use super::remote_tool;

fn registry() -> juggler_adapter::AdapterRegistry {
    crate::state::default_registry()
}

#[test]
fn the_id_a_peer_sends_comes_through_with_the_tools_name() {
    let (tool, id) = remote_tool(&registry(), "claude-code");
    assert_eq!(tool, "Claude Code");
    assert_eq!(id.as_deref(), Some("claude-code"));
    let (tool, id) = remote_tool(&registry(), "codex");
    assert_eq!(id.as_deref(), Some("codex"));
    assert_ne!(tool, "codex", "the name, not the id: {tool}");
}

#[test]
fn a_sender_that_sent_only_the_name_still_gets_the_id() {
    let (tool, id) = remote_tool(&registry(), "Claude Code");
    assert_eq!(tool, "Claude Code");
    assert_eq!(id.as_deref(), Some("claude-code"));
    // Read by the name however it's cased or spaced.
    assert_eq!(
        remote_tool(&registry(), " claude code").1.as_deref(),
        Some("claude-code")
    );
}

#[test]
fn a_tool_this_mac_lacks_keeps_its_id_and_an_unknown_name_has_none() {
    // A newer peer's tool: an id all the same, its logo the generic one.
    assert_eq!(
        remote_tool(&registry(), "new-tool"),
        ("new-tool".to_owned(), Some("new-tool".to_owned()))
    );
    // A name no tool here has: no id; the window maps the name if it can.
    assert_eq!(
        remote_tool(&registry(), "Some Tool"),
        ("Some Tool".to_owned(), None)
    );
    assert_eq!(remote_tool(&registry(), ""), (String::new(), None));
}
