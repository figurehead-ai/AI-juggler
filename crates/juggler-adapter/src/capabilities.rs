//! Capability flags for harness adapters (spec §4).

/// What a harness integration can do. Adapters advertise their set; the core
/// enables or hides features accordingly and never assumes an unadvertised
/// capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Capabilities(u32);

bitflags::bitflags! {
    impl Capabilities: u32 {
        /// Supports non-interactive single-shot runs (prompt in, result out).
        const HEADLESS = 1 << 0;
        /// Can resume a previous session natively (spec §7 tier T1).
        const RESUME = 1 << 1;
        /// Can export a full transcript in a documented format.
        const TRANSCRIPT_EXPORT = 1 << 2;
        /// Emits live transcript events as sessions write.
        const TRANSCRIPT_WATCH = 1 << 3;
        /// Per-message token usage is available locally.
        const USAGE_TOKENS = 1 << 4;
        /// A vendor quota feed exists (e.g. Claude statusline rate limits).
        const USAGE_QUOTA_FEED = 1 << 5;
        /// AJ-E2302 (ADR-0022): its sessions can be driven through the
        /// tool's own protocol (Codex's app-server, Claude Code's
        /// stream-json): `crate::ToolRuntime::driven` says how.
        const PROTOCOL_SERVER = 1 << 6;
        /// Sessions can be forked natively.
        const FORK = 1 << 7;
        /// Cross-account session transplant is implemented (spec §7 tier T2).
        const TRANSPLANT = 1 << 8;
        /// The provider ships a desktop-class app that can be launched
        /// and tracked as an Instance (AJ-E413).
        const DESKTOP_APP = 1 << 9;
        /// The desktop app is single-account: Juggler tracks it but
        /// cannot isolate accounts inside it (honest label, Req.1).
        const DESKTOP_SINGLE_ACCOUNT = 1 << 10;
        /// The quota feed names its own windows (e.g. Codex's
        /// `window_minutes`): the core shows the windows it reports, never
        /// ones assumed for the tool or plan (P13).
        const LIMIT_WINDOWS_REPORTED = 1 << 11;
        /// Each usage record's key names its own session (Codex:
        /// `thread/turn/response`), so no two sessions ever share one: the
        /// store keeps no record of who holds them (a resumed copy can't
        /// repeat them under another session).
        const USAGE_KEYS_PER_SESSION = 1 << 12;
        /// AJ-E1704 (D-30): its launch options can add AI Juggler's agent
        /// tools as an MCP server, pre-allowed
        /// (`crate::ToolConfig::agent_bridge` says how).
        const AGENT_BRIDGE = 1 << 13;
        /// AJ-E2306 (D-40): its terminal sessions report their exact state
        /// through the tool's own hooks, from a per-launch file in AI
        /// Juggler's folder (`crate::ToolHandover::state_reports` says how).
        const STATE_REPORTS = 1 << 14;
        /// 0.2: its records say which process holds a session open — a
        /// per-session file or lock naming its pid
        /// (`crate::ToolLive::live_sessions`), or the files a running
        /// session process holds open (`crate::ToolLive::held_sessions`).
        /// Without it, nothing tells a session AI Juggler started from one
        /// the user started in their own terminal on the same account, so
        /// an account used in place is never linked by its launch alone.
        const SESSION_PROCESS_RECORDED = 1 << 15;
        /// 0.3: its transcripts record the usage limit a turn stopped at,
        /// while the session stays open (`crate::ToolQuota::limit_hit` reads
        /// it), so an open session can say it hit its limit.
        const LIMIT_HITS = 1 << 16;
        /// AJ-E1605: its limits are its plan's caps, which the user
        /// enters (`ZCode`'s 5-hour and weekly credits); what it used
        /// against them is computed from its own records, never read from
        /// the vendor. The core shows those windows against the caps, as
        /// for a tool that reports its limits, each reading labelled with
        /// its own confidence (no vendor reading is ever claimed).
        const LIMITS_FROM_PLAN_CAPS = 1 << 17;
        /// AJ-E3705 (0.5.3): its desktop app's conversations are written
        /// as the same transcripts its conversation reader reads (the
        /// Claude app's Code tab: the CLI's `projects/*.jsonl` under the
        /// profile's folder, linked by the app's `cliSessionId`; the Codex
        /// app: its rollouts), so each turn's end, and what the turn did,
        /// is read from them after the fact, whether or not AI Juggler was
        /// running. A desktop app whose chats live only on the vendor's
        /// servers, or in a store the reader doesn't read, doesn't have it.
        const APP_TRANSCRIPTS = 1 << 18;
        /// AJ-E3705 Part C (0.5.3): its conversations live in one store
        /// (a database for every session), and its adapter reads each
        /// session's turns from it, read-only, after the fact
        /// (`crate::ToolTranscripts::stored_turns`: the request, the
        /// agent's words, its calls with their results and the lines an
        /// edit changed), for every kind of App whose sessions it keeps
        /// there. Declared only for the record shapes the reader knows; a
        /// store in any other shape is refused whole and its posts stay
        /// the honest fallback.
        const STORED_TURNS = 1 << 19;
    }
}

#[cfg(test)]
mod tests {
    use super::Capabilities;

    #[test]
    fn capabilities_combine_and_intersect() {
        let base = Capabilities::HEADLESS | Capabilities::RESUME;
        assert!(base.contains(Capabilities::HEADLESS));
        assert!(!base.contains(Capabilities::TRANSPLANT));
        let all = Capabilities::all();
        assert!(all.contains(base));
    }
}
