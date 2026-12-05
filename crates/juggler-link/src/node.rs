//! The serving side of the Fleet link (AJ-E703; ADR-0013 contract).
//!
//! A node listens with TLS 1.3 + mandatory Ed25519 client certificates,
//! then authorises EVERY call by looking the TLS-authenticated key up in
//! the peer directory (so an unpair or a permission downgrade applies to
//! the very next call, even on streams already open). Nothing but
//! `Hello` is served until `Hello` succeeds, and the caller's claimed
//! `MachineId` must equal the registry entry for its key.
//!
//! Control commands run through, in order: re-authorisation → console
//! id = TLS peer → Control permission → full service level → per-peer
//! rate limit → nonce shape → measured clock offset → 30 s expiry on the
//! node's clock → strictly increasing sequence + unseen nonce → the
//! node's own handler (which accepts only ids that already exist on the
//! node). Every rejection is audited.

use std::collections::{HashMap, VecDeque};
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio_stream::{Stream, StreamExt};
use tonic::{Request, Response, Status, Streaming};

use crate::cert::{NodeCertificate, ed25519_key_of};
use crate::pairing::{EXPORTER_LABEL, PairingCode, PairingError};
use crate::proto;
use crate::protocol::{PROTOCOL_MAJOR, PROTOCOL_MINOR, ServiceLevel, negotiate};
use crate::registry::Permission;
use crate::verify::{ClientKeyVerifier, provider};

/// Command expiry on the node's clock.
pub const COMMAND_EXPIRY_MS: i64 = 30_000;
/// Clock offsets beyond this are flagged and refuse commands.
pub const MAX_CLOCK_SKEW_MS: i64 = 5 * 60_000;
/// Control commands per second per peer.
pub const COMMANDS_PER_SECOND: u32 = 20;
/// Concurrent TLS handshakes in flight.
pub const MAX_HANDSHAKES: usize = 8;
/// Handshake timeout.
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
/// Open connections.
pub const MAX_CONNECTIONS: usize = 32;
/// HTTP/2 concurrent streams per connection.
pub const MAX_STREAMS: u32 = 32;
/// AJ-E2010: new connections accepted per second at most; the rest are
/// dropped before any TLS work.
pub const ACCEPT_RATE: u32 = 16;
/// AJ-E2010: an idle HTTP/2 connection is pinged this often, and closed
/// when a ping isn't answered within [`KEEPALIVE_TIMEOUT`].
pub const KEEPALIVE_INTERVAL: Duration = Duration::from_secs(30);
/// See [`KEEPALIVE_INTERVAL`].
pub const KEEPALIVE_TIMEOUT: Duration = Duration::from_secs(10);

/// AJ-E2010: the networks a Mac of the Fleet can be on — this computer,
/// a home or office network (private ranges), link-local, and the shared
/// address space a mesh VPN such as Tailscale uses. A connection from
/// anywhere else (the open internet) is dropped before TLS.
#[must_use]
pub fn network_allowed(ip: std::net::IpAddr) -> bool {
    use std::net::IpAddr;
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || (a == 100 && (64..128).contains(&b))
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return network_allowed(IpAddr::V4(v4));
            }
            let first = v6.segments()[0];
            v6.is_loopback() || (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80
        }
    }
}

/// AJ-E2010: at most [`ACCEPT_RATE`] accepts in any one-second window.
#[derive(Debug)]
pub struct AcceptRate {
    window: std::time::Instant,
    taken: u32,
}

impl AcceptRate {
    /// A fresh window starting at `now`.
    #[must_use]
    pub const fn new(now: std::time::Instant) -> Self {
        Self {
            window: now,
            taken: 0,
        }
    }

    /// Whether one more connection may be accepted at `now`.
    pub fn allow(&mut self, now: std::time::Instant) -> bool {
        if now.duration_since(self.window) >= Duration::from_secs(1) {
            self.window = now;
            self.taken = 0;
        }
        self.taken += 1;
        self.taken <= ACCEPT_RATE
    }
}
/// How long [`LinkNode::stop`] lets in-flight calls finish.
pub const STOP_GRACE: Duration = Duration::from_secs(2);
/// Largest decoded message.
pub const MAX_MESSAGE_BYTES: usize = 4 * 1024 * 1024;

/// What a pinned peer may do (looked up per call).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PeerAccess {
    /// The peer's `MachineId` (as pinned).
    pub machine_id: String,
    /// What it may do on this node.
    pub permission: Permission,
}

/// The node's view of its peer registry.
pub trait PeerDirectory: Send + Sync + 'static {
    /// The access for a TLS-authenticated key, or `None` when unpinned
    /// (or trust is broken).
    fn lookup(&self, key: &[u8; 32]) -> Option<PeerAccess>;
    /// AJ-E1206: binds the real `MachineId` of a peer pinned from the
    /// account directory under a provisional id, on its first Hello. The
    /// default binds nothing.
    fn bind_account_peer(&self, _key: &[u8; 32], _machine_id: &str) -> Option<PeerAccess> {
        None
    }
    /// A pinned peer's Hello was accepted: it is paired on its side too
    /// (it only connects to machines it pinned). The default notes nothing.
    fn hello_accepted(&self, _key: &[u8; 32], _machine_id: &str) {}
}

/// What a command the node's handler ran came to.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct CommandDone {
    /// Plain words for the console.
    pub message: String,
    /// AJ-E1515: the session a launch started.
    pub started_instance_id: Option<String>,
}

impl From<String> for CommandDone {
    fn from(message: String) -> Self {
        Self {
            message,
            started_instance_id: None,
        }
    }
}

/// Why the node's handler refused a command.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CommandRejection {
    /// Stable machine code (`unknown_record`, …).
    pub reason_code: String,
    /// Plain words.
    pub message: String,
}

/// AJ-E706: a handover the node took.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HandoverAccepted {
    /// Plain words for the console.
    pub message: String,
    /// The new Instance on this node.
    pub instance_id: String,
}

/// AJ-E706: why the node refused a handover.
#[derive(Clone, PartialEq, Debug)]
pub struct HandoverRejection {
    /// Stable machine code (`unknown_record`, `diverged`, …).
    pub reason_code: String,
    /// Plain words.
    pub message: String,
    /// What changed here since the work left, when refused as diverged.
    pub divergence: Option<proto::Divergence>,
}

/// The largest bundle a Handover may carry.
pub const MAX_HANDOVER_BYTES: u64 = 512 * 1024 * 1024;
/// Progress is reported at least every this many bytes.
const PROGRESS_EVERY_BYTES: u64 = 1024 * 1024;

/// An auditable link event (rejections and executed commands).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LinkAuditEvent {
    /// The peer's machine id (or `unpaired`).
    pub peer: String,
    /// `command_accepted` | `command_rejected` | `hello_rejected`.
    pub kind: String,
    /// The reason code for rejections.
    pub reason_code: String,
    /// The command sequence, when one was involved (for a sync
    /// catch-up: the sequence the console asked from).
    pub sequence: Option<u64>,
    /// How many durable changes a sync catch-up sent (AJ-E708).
    pub count: Option<u64>,
}

/// AJ-E1705 (D-32): whether a delta carries a pool's content, which
/// travels only for a pool switched on to span Macs.
#[must_use]
pub const fn carries_pool_content(delta: &proto::TelemetryDelta) -> bool {
    matches!(
        delta.payload,
        Some(proto::telemetry_delta::Payload::Pool(_))
    )
}

/// What the node actually does — implemented by the app.
pub trait NodeHandler: Send + Sync + 'static {
    /// This node's `MachineId`.
    fn local_machine_id(&self) -> String;
    /// This node's sync epoch (AJ-E708); empty = no durable outbox.
    fn sync_epoch(&self) -> String {
        String::new()
    }
    /// A console caught up from `since`: it holds everything up to it
    /// (AJ-E708 — the node's per-console delivery mark restarts there).
    fn caught_up_from(&self, _peer: &str, _since: u64) {}
    /// A sequenced delta was sent to a console.
    fn delivered(&self, _peer: &str, _sequence: u64) {}
    /// Telemetry deltas after `since` (the backlog).
    fn telemetry_since(&self, since: u64) -> Vec<proto::TelemetryDelta>;
    /// Live telemetry after the backlog.
    fn telemetry_live(&self) -> tokio::sync::broadcast::Receiver<proto::TelemetryDelta>;
    /// AJ-E1705 (D-32): whether `delta` may go to `peer` now. Asked for
    /// every item a telemetry stream sends, the backlog's and the live
    /// ones alike, so a pool switched off stops at its very next item.
    /// The default sends everything but pool content: a handler that
    /// knows nothing of pools never lets one out.
    fn may_send(&self, _peer: &PeerAccess, delta: &proto::TelemetryDelta) -> bool {
        !carries_pool_content(delta)
    }
    /// Executes an authorised command. Must accept only ids that already
    /// exist on the node.
    ///
    /// # Errors
    ///
    /// Returns a [`CommandRejection`] naming why.
    fn execute(
        &self,
        peer: &PeerAccess,
        action: &proto::control_command::Action,
    ) -> Result<CommandDone, CommandRejection>;
    /// AJ-E706: takes work a console pushed (`TakeHandover` or
    /// `SwitchBack`), after every command check passed and the bundle's
    /// sha256 matched. Runs on a blocking thread; the default refuses.
    ///
    /// # Errors
    ///
    /// Returns a [`HandoverRejection`] naming why.
    fn take_handover(
        &self,
        _peer: &PeerAccess,
        _action: &proto::control_command::Action,
        _bundle: &[u8],
    ) -> Result<HandoverAccepted, HandoverRejection> {
        Err(HandoverRejection {
            reason_code: "unsupported".to_owned(),
            message: "This computer can't take work over the link.".to_owned(),
            divergence: None,
        })
    }
    /// Records an audit event.
    fn audit(&self, event: LinkAuditEvent);
}

/// Per-console replay state (the app persists it).
pub trait ReplayStore: Send + Sync + 'static {
    /// The highest accepted sequence for a console (0 = none).
    fn high_water(&self, console: &str) -> u64;
    /// Records an accepted sequence.
    fn record(&self, console: &str, sequence: u64);
}

/// An in-memory [`ReplayStore`] (tests; the app persists instead).
#[derive(Default, Debug)]
pub struct MemoryReplayStore(Mutex<HashMap<String, u64>>);

impl ReplayStore for MemoryReplayStore {
    fn high_water(&self, console: &str) -> u64 {
        // A poisoned lock reads as "everything seen" — fail closed.
        self.0
            .lock()
            .map_or(u64::MAX, |map| map.get(console).copied().unwrap_or(0))
    }

    fn record(&self, console: &str, sequence: u64) {
        if let Ok(mut map) = self.0.lock() {
            map.insert(console.to_owned(), sequence);
        }
    }
}

/// What tonic hands each call about its connection.
#[derive(Clone, Debug)]
pub struct LinkConnInfo {
    /// A process-unique connection id.
    pub conn_id: u64,
    /// The TLS-authenticated Ed25519 key of the peer.
    pub peer_key: [u8; 32],
    /// The peer's address.
    pub addr: SocketAddr,
    /// This TLS session's exporter value ([`EXPORTER_LABEL`]) — what
    /// pairing binds its confirmation to.
    pub exporter: [u8; 32],
}

/// A machine that finished the code exchange and awaits the users'
/// confirmation (shown with its label and fingerprint).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairCandidate {
    /// Its `MachineId`.
    pub machine_id: String,
    /// The label it reported.
    pub label: String,
    /// The key seen in THIS TLS session (what gets pinned).
    pub key: [u8; 32],
    /// Where its node can be reached (the address this exchange used,
    /// with its listening port), when known.
    pub reach: Option<std::net::SocketAddr>,
    /// That key's fingerprint.
    pub fingerprint: String,
}

/// The host side of pairing — implemented by the app (the window, the
/// guard, the user's confirmation, and the pin).
pub trait PairingHost: Send + Sync + 'static {
    /// Admits one session (window open, not busy, not locked out).
    ///
    /// # Errors
    ///
    /// Returns why pairing can't start.
    fn begin(&self) -> Result<PairingCode, PairingError>;
    /// A session failed (wrong code, malformed): count it and rotate.
    fn failed(&self);
    /// A session ended without a failure (cancel, timeout).
    fn released(&self);
    /// This Mac's label for the other screen.
    fn local_label(&self) -> String;
    /// This Mac's identity key.
    fn local_key(&self) -> [u8; 32];
    /// Asks this Mac's user to confirm `candidate`; resolves to the
    /// permission to grant, or `None` for Cancel.
    fn confirm(
        &self,
        candidate: PairCandidate,
    ) -> tokio::sync::oneshot::Receiver<Option<Permission>>;
    /// Both users confirmed: pin `candidate` with `permission`. `false`
    /// when it wasn't pinned (Link went off): the joiner is told, and
    /// pins nothing either.
    fn succeeded(&self, candidate: &PairCandidate, permission: Permission) -> bool;
}

/// The server-side TLS stream, carrying its connection info.
pub struct LinkStream {
    inner: tokio_rustls::server::TlsStream<TcpStream>,
    info: LinkConnInfo,
    sessions: Arc<Mutex<HashMap<u64, Session>>>,
    open: Arc<AtomicUsize>,
    /// Resolves when the node stops: reads then see EOF and writes
    /// fail, so every connection really closes (hyper owns the
    /// per-connection tasks; cutting the IO is how they end).
    closed: Pin<Box<dyn std::future::Future<Output = ()> + Send>>,
    /// `closed` resolved — never poll it again (a finished `async`
    /// block panics if resumed).
    is_closed: bool,
}

impl LinkStream {
    /// Whether the node stopped (polls the signal at most until it
    /// resolves).
    fn stopped(&mut self, cx: &mut Context<'_>) -> bool {
        if !self.is_closed && self.closed.as_mut().poll(cx).is_ready() {
            self.is_closed = true;
        }
        self.is_closed
    }
}

fn closed_signal(
    mut closing: tokio::sync::watch::Receiver<bool>,
) -> Pin<Box<dyn std::future::Future<Output = ()> + Send>> {
    Box::pin(async move {
        let _ = closing.wait_for(|closed| *closed).await;
    })
}

impl Drop for LinkStream {
    fn drop(&mut self) {
        if let Ok(mut sessions) = self.sessions.lock() {
            sessions.remove(&self.info.conn_id);
        }
        self.open.fetch_sub(1, Ordering::SeqCst);
    }
}

impl tonic::transport::server::Connected for LinkStream {
    type ConnectInfo = LinkConnInfo;

    fn connect_info(&self) -> Self::ConnectInfo {
        self.info.clone()
    }
}

impl AsyncRead for LinkStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        if self.stopped(cx) {
            return Poll::Ready(Ok(())); // EOF: the node stopped
        }
        Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

impl AsyncWrite for LinkStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        if self.stopped(cx) {
            return Poll::Ready(Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe)));
        }
        Pin::new(&mut self.inner).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

/// A connection's state after `Hello`.
#[derive(Clone, Debug)]
struct Session {
    machine_id: String,
    level: ServiceLevel,
    /// node clock − peer clock, ms (from heartbeats).
    offset_ms: Option<i64>,
}

/// Token bucket per console.
#[derive(Debug)]
struct Bucket {
    tokens: f64,
    at: Instant,
}

/// Seen nonces per console, kept for the expiry window.
type NonceCache = HashMap<String, VecDeque<(Instant, [u8; 16])>>;

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}

/// The gRPC service implementation.
struct LinkService<H, D, R, P> {
    handler: Arc<H>,
    directory: Arc<D>,
    replay: Arc<R>,
    pairing: Arc<P>,
    sessions: Arc<Mutex<HashMap<u64, Session>>>,
    buckets: Arc<Mutex<HashMap<String, Bucket>>>,
    nonces: Arc<Mutex<NonceCache>>,
    /// Consoles with a Handover in flight (one at a time each).
    handovers: Arc<Mutex<std::collections::HashSet<String>>>,
    /// The tasks serving peers' calls, which [`LinkNode::stop`] ends.
    tasks: Tasks,
}

/// Tasks a node started for its peers' calls.
type Tasks = Arc<Mutex<Vec<tokio::task::JoinHandle<()>>>>;

/// Keeps `task` with the node's others (the finished ones go).
fn track(tasks: &Tasks, task: tokio::task::JoinHandle<()>) {
    if let Ok(mut tasks) = tasks.lock() {
        tasks.retain(|task| !task.is_finished());
        tasks.push(task);
    }
}

impl<H, D, R, P> Clone for LinkService<H, D, R, P> {
    fn clone(&self) -> Self {
        Self {
            handler: self.handler.clone(),
            directory: self.directory.clone(),
            replay: self.replay.clone(),
            pairing: self.pairing.clone(),
            sessions: self.sessions.clone(),
            buckets: self.buckets.clone(),
            nonces: self.nonces.clone(),
            handovers: self.handovers.clone(),
            tasks: self.tasks.clone(),
        }
    }
}

impl<H: NodeHandler, D: PeerDirectory, R: ReplayStore, P: PairingHost> LinkService<H, D, R, P> {
    fn conn<T>(request: &Request<T>) -> Result<LinkConnInfo, Status> {
        request
            .extensions()
            .get::<LinkConnInfo>()
            .cloned()
            .ok_or_else(|| Status::unauthenticated("no link identity"))
    }

    /// Re-authorises a call: pinned key, finished Hello, same machine.
    fn authorize(&self, conn: &LinkConnInfo) -> Result<(PeerAccess, Session), Status> {
        let access = self.directory.lookup(&conn.peer_key).ok_or_else(|| {
            Status::permission_denied("This computer isn't paired with that one.")
        })?;
        let session = self
            .sessions
            .lock()
            .map_err(|_| Status::internal("link state"))?
            .get(&conn.conn_id)
            .cloned()
            .ok_or_else(|| Status::failed_precondition("Hello first"))?;
        if session.machine_id != access.machine_id {
            return Err(Status::unauthenticated("machine identity mismatch"));
        }
        Ok((access, session))
    }

    fn reject(&self, peer: &str, kind: &str, reason: &str, sequence: Option<u64>) {
        self.handler.audit(LinkAuditEvent {
            peer: peer.to_owned(),
            kind: kind.to_owned(),
            reason_code: reason.to_owned(),
            sequence,
            count: None,
        });
    }

    fn take_token(&self, console: &str) -> bool {
        let Ok(mut buckets) = self.buckets.lock() else {
            return false;
        };
        let now = Instant::now();
        let bucket = buckets.entry(console.to_owned()).or_insert(Bucket {
            tokens: f64::from(COMMANDS_PER_SECOND),
            at: now,
        });
        let refill = now.duration_since(bucket.at).as_secs_f64() * f64::from(COMMANDS_PER_SECOND);
        bucket.tokens = (bucket.tokens + refill).min(f64::from(COMMANDS_PER_SECOND));
        bucket.at = now;
        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            true
        } else {
            false
        }
    }

    /// Every command check — identity, permission, service level, rate,
    /// nonce, clock, expiry, replay. `Ok` = admitted (its sequence is
    /// recorded); `Err` = the result to send back (already audited).
    fn admit(
        &self,
        conn: &LinkConnInfo,
        command: &proto::ControlCommand,
    ) -> Result<PeerAccess, proto::CommandResult> {
        let sequence = command.sequence;
        let rejected = |code: &str, message: &str| proto::CommandResult {
            sequence,
            outcome: "rejected".to_owned(),
            reason_code: code.to_owned(),
            message: message.to_owned(),
            started_instance_id: None,
        };
        let (access, session) = match self.authorize(conn) {
            Ok(pair) => pair,
            Err(status) => {
                self.reject(
                    "unpaired",
                    "command_rejected",
                    "not_authorised",
                    Some(sequence),
                );
                return Err(rejected("not_authorised", status.message()));
            }
        };
        let fail = |code: &str, message: &str| {
            self.reject(&access.machine_id, "command_rejected", code, Some(sequence));
            Err(rejected(code, message))
        };
        if command.console_machine_id != access.machine_id {
            return fail(
                "wrong_console",
                "The command names a different machine than the connection.",
            );
        }
        if access.permission != Permission::Control {
            return fail(
                "permission_denied",
                "View-only pairing — change it in Fleet on this computer.",
            );
        }
        if session.level != ServiceLevel::Full {
            return fail(
                "degraded",
                "Commands need both Macs on the same AI Juggler release.",
            );
        }
        if !self.take_token(&access.machine_id) {
            return fail("rate_limited", "Too many commands — slow down.");
        }
        let Ok(nonce) = <[u8; 16]>::try_from(command.nonce.as_slice()) else {
            return fail("malformed", "The command is malformed.");
        };
        let Some(offset) = session.offset_ms else {
            return fail("clock_unmeasured", "Waiting for the first heartbeat.");
        };
        if offset.abs() > MAX_CLOCK_SKEW_MS {
            return fail(
                "clock_skew",
                "The two Macs' clocks are more than 5 minutes apart.",
            );
        }
        let age = now_ms() - command.issued_at_ms.saturating_add(offset);
        if !(-COMMAND_EXPIRY_MS..=COMMAND_EXPIRY_MS).contains(&age) {
            return fail("expired", "The command expired before it arrived.");
        }
        if sequence <= self.replay.high_water(&access.machine_id) {
            return fail("replayed", "That command was already received.");
        }
        {
            let Ok(mut nonces) = self.nonces.lock() else {
                return fail("internal", "Link state unavailable.");
            };
            let seen = nonces.entry(access.machine_id.clone()).or_default();
            let window =
                Duration::from_millis(u64::try_from(COMMAND_EXPIRY_MS * 2).unwrap_or(60_000));
            while seen.front().is_some_and(|(at, _)| at.elapsed() > window) {
                seen.pop_front();
            }
            if seen.iter().any(|(_, used)| *used == nonce) {
                return fail("replayed", "That command was already received.");
            }
            seen.push_back((Instant::now(), nonce));
        }
        self.replay.record(&access.machine_id, sequence);
        if command.action.is_none() {
            return fail("malformed", "The command has no action.");
        }
        Ok(access)
    }

    /// Runs every check on one command; returns the result to stream.
    fn handle_command(
        &self,
        conn: &LinkConnInfo,
        command: &proto::ControlCommand,
    ) -> proto::CommandResult {
        let sequence = command.sequence;
        let access = match self.admit(conn, command) {
            Ok(access) => access,
            Err(result) => return result,
        };
        let fail = |code: &str, message: &str| {
            self.reject(&access.machine_id, "command_rejected", code, Some(sequence));
            proto::CommandResult {
                sequence,
                outcome: "rejected".to_owned(),
                reason_code: code.to_owned(),
                message: message.to_owned(),
                started_instance_id: None,
            }
        };
        let Some(action) = &command.action else {
            return fail("malformed", "The command has no action.");
        };
        if matches!(
            action,
            proto::control_command::Action::TakeHandover(_)
                | proto::control_command::Action::SwitchBack(_)
        ) {
            return fail("malformed", "Handovers go through the Handover call.");
        }
        match self.handler.execute(&access, action) {
            Ok(done) => {
                self.handler.audit(LinkAuditEvent {
                    peer: access.machine_id.clone(),
                    kind: "command_accepted".to_owned(),
                    reason_code: String::new(),
                    sequence: Some(sequence),
                    count: None,
                });
                proto::CommandResult {
                    sequence,
                    outcome: "accepted".to_owned(),
                    reason_code: String::new(),
                    message: done.message,
                    started_instance_id: done.started_instance_id,
                }
            }
            Err(rejection) => fail(&rejection.reason_code, &rejection.message),
        }
    }

    /// AJ-E706: one Handover call — admit the header command, receive
    /// the declared bytes (capped, progress reported), check the sha256,
    /// re-check the permission, then let the handler take it.
    async fn serve_handover(
        &self,
        conn: LinkConnInfo,
        mut inbound: Streaming<proto::HandoverPart>,
        sender: tokio::sync::mpsc::Sender<Result<proto::HandoverProgress, Status>>,
    ) {
        let (access, command, declared) = match self.handover_header(&conn, &mut inbound).await {
            Ok(header) => header,
            Err(refused) => {
                let _ = sender.send(Ok(*refused)).await;
                return;
            }
        };
        let sequence = command.sequence;
        let inserted = self
            .handovers
            .lock()
            .is_ok_and(|mut set| set.insert(access.machine_id.clone()));
        if !inserted {
            let refused = self.refuse(
                &access,
                sequence,
                "busy",
                "Another handover from that computer is still running.",
            );
            let _ = sender.send(Ok(refused)).await;
            return;
        }
        let received = receive_bundle(&mut inbound, &sender, declared).await;
        let outcome = match received {
            Received::Bytes(bytes) => {
                self.finish_handover(&conn, &access, command, declared, bytes)
                    .await
            }
            Received::Refused(code, message) => Some(self.refuse(&access, sequence, code, message)),
            Received::Cancelled => {
                self.reject(
                    &access.machine_id,
                    "handover_cancelled",
                    "cancelled",
                    Some(sequence),
                );
                None
            }
        };
        if let Ok(mut set) = self.handovers.lock() {
            set.remove(&access.machine_id);
        }
        if let Some(outcome) = outcome {
            let _ = sender.send(Ok(outcome)).await;
        }
    }

    /// A refused handover, audited.
    fn refuse(
        &self,
        access: &PeerAccess,
        sequence: u64,
        code: &str,
        message: &str,
    ) -> proto::HandoverProgress {
        self.reject(&access.machine_id, "command_rejected", code, Some(sequence));
        refused(sequence, code, message)
    }

    /// The first part: a command that passes every check and is a
    /// handover action within the size cap.
    async fn handover_header(
        &self,
        conn: &LinkConnInfo,
        inbound: &mut Streaming<proto::HandoverPart>,
    ) -> Result<(PeerAccess, proto::ControlCommand, u64), Box<proto::HandoverProgress>> {
        let Some(Ok(proto::HandoverPart {
            part: Some(proto::handover_part::Part::Command(command)),
        })) = inbound.next().await
        else {
            return Err(Box::new(refused(
                0,
                "malformed",
                "A handover starts with its command.",
            )));
        };
        let sequence = command.sequence;
        let access = self
            .admit(conn, &command)
            .map_err(|result| proto::HandoverProgress {
                phase: "rejected".to_owned(),
                result: Some(result),
                ..proto::HandoverProgress::default()
            })?;
        let declared = match &command.action {
            Some(proto::control_command::Action::TakeHandover(take)) => take.bundle_bytes,
            Some(proto::control_command::Action::SwitchBack(back)) => back.bundle_bytes,
            _ => {
                return Err(Box::new(self.refuse(
                    &access,
                    sequence,
                    "malformed",
                    "That isn't a handover.",
                )));
            }
        };
        if declared > MAX_HANDOVER_BYTES {
            return Err(Box::new(self.refuse(
                &access,
                sequence,
                "too_large",
                "That handover is larger than 512 MB.",
            )));
        }
        Ok((access, command, declared))
    }

    /// After a verified transfer: re-check the permission, then run the
    /// handler on a blocking thread and report its verdict.
    async fn finish_handover(
        &self,
        conn: &LinkConnInfo,
        access: &PeerAccess,
        command: proto::ControlCommand,
        declared: u64,
        bytes: Vec<u8>,
    ) -> Option<proto::HandoverProgress> {
        let sequence = command.sequence;
        // Per-item permission re-check: an unpair or downgrade during
        // the transfer stops it here.
        let still = self
            .directory
            .lookup(&conn.peer_key)
            .is_some_and(|now| now.permission == Permission::Control);
        if !still {
            return Some(self.refuse(
                access,
                sequence,
                "permission_denied",
                "Access changed during the handover.",
            ));
        }
        let action = command.action?;
        let handler = self.handler.clone();
        let peer = access.clone();
        let outcome =
            tokio::task::spawn_blocking(move || handler.take_handover(&peer, &action, &bytes))
                .await;
        Some(match outcome {
            Ok(Ok(accepted)) => {
                self.handler.audit(LinkAuditEvent {
                    peer: access.machine_id.clone(),
                    kind: "handover_accepted".to_owned(),
                    reason_code: String::new(),
                    sequence: Some(sequence),
                    count: Some(declared),
                });
                proto::HandoverProgress {
                    received_bytes: declared,
                    phase: "done".to_owned(),
                    result: Some(proto::CommandResult {
                        sequence,
                        outcome: "accepted".to_owned(),
                        reason_code: String::new(),
                        message: accepted.message,
                        started_instance_id: None,
                    }),
                    instance_id: accepted.instance_id,
                    divergence: None,
                }
            }
            Ok(Err(rejection)) => {
                let mut refused =
                    self.refuse(access, sequence, &rejection.reason_code, &rejection.message);
                refused.divergence = rejection.divergence;
                refused
            }
            Err(_) => self.refuse(
                access,
                sequence,
                "internal",
                "The handover failed on this computer.",
            ),
        })
    }
}

/// A handover refusal for the console.
fn refused(sequence: u64, code: &str, message: &str) -> proto::HandoverProgress {
    proto::HandoverProgress {
        phase: "rejected".to_owned(),
        result: Some(proto::CommandResult {
            sequence,
            outcome: "rejected".to_owned(),
            reason_code: code.to_owned(),
            message: message.to_owned(),
            started_instance_id: None,
        }),
        ..proto::HandoverProgress::default()
    }
}

/// What receiving a handover's chunks came to.
enum Received {
    Bytes(Vec<u8>),
    Refused(&'static str, &'static str),
    Cancelled,
}

/// Receives the chunks of a handover up to `declared` bytes, reporting
/// progress, and checks the closing sha256.
async fn receive_bundle(
    inbound: &mut Streaming<proto::HandoverPart>,
    sender: &tokio::sync::mpsc::Sender<Result<proto::HandoverProgress, Status>>,
    declared: u64,
) -> Received {
    use sha2::{Digest, Sha256};
    let mut bytes = Vec::with_capacity(usize::try_from(declared).unwrap_or(0).min(64 << 20));
    let mut hasher = Sha256::new();
    let mut reported = 0_u64;
    let expected = loop {
        match inbound.next().await {
            Some(Ok(proto::HandoverPart {
                part: Some(proto::handover_part::Part::Chunk(chunk)),
            })) => {
                hasher.update(&chunk);
                bytes.extend_from_slice(&chunk);
                let received = bytes.len() as u64;
                if received > declared {
                    return Received::Refused(
                        "malformed",
                        "More bytes than the handover declared.",
                    );
                }
                if received - reported >= PROGRESS_EVERY_BYTES {
                    reported = received;
                    let update = proto::HandoverProgress {
                        received_bytes: received,
                        phase: "receiving".to_owned(),
                        ..proto::HandoverProgress::default()
                    };
                    if sender.send(Ok(update)).await.is_err() {
                        return Received::Cancelled;
                    }
                }
            }
            Some(Ok(proto::HandoverPart {
                part: Some(proto::handover_part::Part::End(end)),
            })) => break end.sha256,
            // Cancelled (the console closed the stream) or broken.
            _ => return Received::Cancelled,
        }
    };
    let digest = hasher
        .finalize()
        .iter()
        .fold(String::new(), |mut out, byte| {
            use std::fmt::Write as _;
            let _ = write!(out, "{byte:02x}");
            out
        });
    if bytes.len() as u64 != declared || digest != expected {
        return Received::Refused(
            "corrupt",
            "The handover arrived incomplete — nothing was changed.",
        );
    }
    let _ = sender
        .send(Ok(proto::HandoverProgress {
            received_bytes: declared,
            phase: "installing".to_owned(),
            ..proto::HandoverProgress::default()
        }))
        .await;
    Received::Bytes(bytes)
}

type BoxStream<T> = Pin<Box<dyn Stream<Item = Result<T, Status>> + Send>>;

#[tonic::async_trait]
impl<H: NodeHandler, D: PeerDirectory, R: ReplayStore, P: PairingHost> proto::link_server::Link
    for LinkService<H, D, R, P>
{
    async fn hello(
        &self,
        request: Request<proto::HelloRequest>,
    ) -> Result<Response<proto::HelloResponse>, Status> {
        let conn = Self::conn(&request)?;
        let hello = request.into_inner();
        let Some(mut access) = self.directory.lookup(&conn.peer_key) else {
            self.reject("unpaired", "hello_rejected", "not_paired", None);
            return Err(Status::permission_denied(
                "This computer isn't paired with that one.",
            ));
        };
        // AJ-E1206: an account-discovered peer says who it is once; TLS
        // has already proved it holds the pinned key.
        if hello.machine_id != access.machine_id
            && access
                .machine_id
                .starts_with(crate::registry::PROVISIONAL_PREFIX)
            && let Some(bound) = self
                .directory
                .bind_account_peer(&conn.peer_key, &hello.machine_id)
        {
            self.handler.audit(LinkAuditEvent {
                peer: bound.machine_id.clone(),
                kind: "account_peer_bound".to_owned(),
                reason_code: String::new(),
                sequence: None,
                count: None,
            });
            access = bound;
        }
        if hello.machine_id != access.machine_id {
            self.reject(
                &access.machine_id,
                "hello_rejected",
                "machine_mismatch",
                None,
            );
            return Err(Status::unauthenticated("machine identity mismatch"));
        }
        let version = hello.version.unwrap_or_default();
        let level = negotiate(version.major, version.minor);
        if let ServiceLevel::Refused { reason } = &level {
            self.reject(&access.machine_id, "hello_rejected", "version", None);
            return Err(Status::failed_precondition(reason.clone()));
        }
        if access.permission == Permission::NoAccess {
            self.reject(&access.machine_id, "hello_rejected", "no_access", None);
            return Err(Status::permission_denied(
                "This computer doesn't share anything with that one.",
            ));
        }
        let degraded_reason = match &level {
            ServiceLevel::Degraded { reason } => reason.clone(),
            _ => String::new(),
        };
        {
            let mut sessions = self
                .sessions
                .lock()
                .map_err(|_| Status::internal("link state"))?;
            // A repeated Hello on the same connection (a console
            // re-checking its permission) keeps the measured offset.
            let offset_ms = sessions
                .get(&conn.conn_id)
                .filter(|session| session.machine_id == access.machine_id)
                .and_then(|session| session.offset_ms);
            sessions.insert(
                conn.conn_id,
                Session {
                    machine_id: access.machine_id.clone(),
                    level: level.clone(),
                    offset_ms,
                },
            );
        }
        self.directory
            .hello_accepted(&conn.peer_key, &access.machine_id);
        Ok(Response::new(proto::HelloResponse {
            version: Some(proto::ProtocolVersion {
                major: PROTOCOL_MAJOR,
                minor: PROTOCOL_MINOR,
            }),
            machine_id: self.handler.local_machine_id(),
            service_level: level.wire().to_owned(),
            degraded_reason,
            permission: match access.permission {
                Permission::NoAccess => "no_access",
                Permission::View => "view",
                Permission::Control => "control",
            }
            .to_owned(),
            sent_at_ms: now_ms(),
            sync_epoch: self.handler.sync_epoch(),
        }))
    }

    async fn heartbeat(
        &self,
        request: Request<proto::Ping>,
    ) -> Result<Response<proto::Pong>, Status> {
        let conn = Self::conn(&request)?;
        self.authorize(&conn)?;
        let ping = request.into_inner();
        let now = now_ms();
        if let Ok(mut sessions) = self.sessions.lock()
            && let Some(session) = sessions.get_mut(&conn.conn_id)
        {
            session.offset_ms = Some(now - ping.sent_at_ms);
        }
        Ok(Response::new(proto::Pong {
            ping_sent_at_ms: ping.sent_at_ms,
            node_time_ms: now,
        }))
    }

    type TelemetryStream = BoxStream<proto::TelemetryDelta>;

    async fn telemetry(
        &self,
        request: Request<proto::TelemetryRequest>,
    ) -> Result<Response<Self::TelemetryStream>, Status> {
        let conn = Self::conn(&request)?;
        let (access, _) = self.authorize(&conn)?;
        let since = request.into_inner().since_sequence;
        // Subscribe before reading the backlog, so nothing appended in
        // between is missed (a repeat is harmless: applying is
        // idempotent). A lagged receiver ends the stream instead of
        // skipping: the console reconnects and catches up from its
        // high-water mark, so a sequenced change is never silently lost.
        let live = tokio_stream::wrappers::BroadcastStream::new(self.handler.telemetry_live())
            .take_while(Result::is_ok)
            .filter_map(Result::ok);
        let backlog = self.handler.telemetry_since(since);
        self.handler.caught_up_from(&access.machine_id, since);
        // The outbox log (AJ-E708): who caught up from where, and how
        // many durable changes that took — never their contents.
        let sent = if access.permission == Permission::NoAccess {
            0
        } else {
            backlog
                .iter()
                .filter(|delta| delta.sequence > 0 && self.handler.may_send(&access, delta))
                .count()
        };
        self.handler.audit(LinkAuditEvent {
            peer: access.machine_id.clone(),
            kind: "sync_catch_up".to_owned(),
            reason_code: String::new(),
            sequence: Some(since),
            count: Some(u64::try_from(sent).unwrap_or(u64::MAX)),
        });
        let directory = self.directory.clone();
        let key = conn.peer_key;
        let handler = self.handler.clone();
        let peer = access.machine_id;
        // Per-item permission re-check: an unpair or NoAccess ends the
        // stream at the next item. Then the handler's say for this peer
        // (AJ-E1705: a pool's content only while it spans Macs).
        let stream = tokio_stream::iter(backlog)
            .chain(live)
            .map(move |delta| (directory.lookup(&key), delta))
            .take_while(|(access, _)| {
                access
                    .as_ref()
                    .is_some_and(|access| access.permission != Permission::NoAccess)
            })
            .filter_map(move |(access, delta)| {
                if !handler.may_send(&access?, &delta) {
                    return None;
                }
                if delta.sequence > 0 {
                    handler.delivered(&peer, delta.sequence);
                }
                Some(Ok(delta))
            });
        Ok(Response::new(Box::pin(stream)))
    }

    type CommandStream = BoxStream<proto::CommandResult>;

    async fn command(
        &self,
        request: Request<Streaming<proto::ControlCommand>>,
    ) -> Result<Response<Self::CommandStream>, Status> {
        let conn = Self::conn(&request)?;
        self.authorize(&conn)?;
        let mut inbound = request.into_inner();
        let (sender, receiver) = tokio::sync::mpsc::channel(16);
        let service = self.clone();
        let task = tokio::spawn(async move {
            while let Some(next) = inbound.next().await {
                let command = match next {
                    Ok(command) => command,
                    Err(status) => {
                        // Oversize or malformed frames end the stream
                        // with the decode error — never silently.
                        let _ = sender.send(Err(status)).await;
                        break;
                    }
                };
                let result = service.handle_command(&conn, &command);
                let stop = result.reason_code == "not_authorised";
                if sender.send(Ok(result)).await.is_err() || stop {
                    break;
                }
            }
        });
        track(&self.tasks, task);
        Ok(Response::new(Box::pin(
            tokio_stream::wrappers::ReceiverStream::new(receiver),
        )))
    }

    type HandoverStream = BoxStream<proto::HandoverProgress>;

    async fn handover(
        &self,
        request: Request<Streaming<proto::HandoverPart>>,
    ) -> Result<Response<Self::HandoverStream>, Status> {
        let conn = Self::conn(&request)?;
        self.authorize(&conn)?;
        let inbound = request.into_inner();
        let (sender, receiver) = tokio::sync::mpsc::channel(16);
        let service = self.clone();
        let task = tokio::spawn(async move {
            service.serve_handover(conn, inbound, sender).await;
        });
        track(&self.tasks, task);
        Ok(Response::new(Box::pin(
            tokio_stream::wrappers::ReceiverStream::new(receiver),
        )))
    }

    type PairStream = BoxStream<proto::PairMessage>;

    async fn pair(
        &self,
        request: Request<Streaming<proto::PairMessage>>,
    ) -> Result<Response<Self::PairStream>, Status> {
        // The one call an unpinned key may make: it grants nothing until
        // both codes match AND both users confirm.
        let conn = Self::conn(&request)?;
        let (receiver, task) = crate::pairing_rpc::serve(
            conn,
            request.into_inner(),
            self.pairing.clone(),
            self.handler.clone(),
        );
        track(&self.tasks, task);
        Ok(Response::new(Box::pin(
            tokio_stream::wrappers::ReceiverStream::new(receiver),
        )))
    }
}

/// A running node.
pub struct LinkNode {
    addr: SocketAddr,
    shutdown: Option<tokio::sync::oneshot::Sender<()>>,
    closing: tokio::sync::watch::Sender<bool>,
    task: tokio::task::JoinHandle<()>,
    /// Holds the listener: ended by `stop` whatever the server did, so
    /// the port is free once it returns.
    accept_loop: tokio::task::JoinHandle<()>,
    tasks: Tasks,
}

impl LinkNode {
    /// The address it listens on.
    #[must_use]
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Stops listening and drops every connection. In-flight calls get
    /// a short grace; long-lived streams (a console's telemetry
    /// subscription never ends by itself) are then cut, so turning Link
    /// off can never hang.
    pub async fn stop(mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        // Cut every open connection's IO (long-lived streams included).
        let _ = self.closing.send(true);
        if tokio::time::timeout(STOP_GRACE, &mut self.task)
            .await
            .is_err()
        {
            self.task.abort();
            let _ = (&mut self.task).await;
        }
        self.accept_loop.abort();
        let _ = (&mut self.accept_loop).await;
        // Every peer call it was still serving ends too.
        let tasks: Vec<_> = self
            .tasks
            .lock()
            .map(|mut tasks| tasks.drain(..).collect())
            .unwrap_or_default();
        for task in &tasks {
            task.abort();
        }
        for task in tasks {
            let _ = task.await;
        }
    }

    /// Starts serving on `listener`.
    ///
    /// # Errors
    ///
    /// Returns an error string when the TLS configuration cannot be
    /// built.
    pub fn start<H: NodeHandler, D: PeerDirectory, R: ReplayStore, P: PairingHost>(
        listener: TcpListener,
        certificate: &NodeCertificate,
        handler: Arc<H>,
        directory: Arc<D>,
        replay: Arc<R>,
        pairing: Arc<P>,
    ) -> Result<Self, String> {
        let addr = listener.local_addr().map_err(|e| e.to_string())?;
        let mut config = rustls::ServerConfig::builder_with_provider(provider())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|e| e.to_string())?
            .with_client_cert_verifier(Arc::new(ClientKeyVerifier::new()))
            .with_single_cert(vec![certificate.cert.clone()], certificate.key.clone_key())
            .map_err(|e| e.to_string())?;
        config.alpn_protocols = vec![b"h2".to_vec()];
        // No resumption: every connection proves its key afresh.
        config.session_storage = Arc::new(rustls::server::NoServerSessionStorage {});
        config.send_tls13_tickets = 0;
        config.max_early_data_size = 0;
        let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));

        let sessions: Arc<Mutex<HashMap<u64, Session>>> = Arc::default();
        let service = LinkService {
            handler,
            directory,
            replay,
            pairing,
            sessions: sessions.clone(),
            buckets: Arc::default(),
            nonces: Arc::default(),
            handovers: Arc::default(),
            tasks: Tasks::default(),
        };
        let tasks = service.tasks.clone();
        let (shutdown, on_shutdown) = tokio::sync::oneshot::channel::<()>();
        let (incoming_tx, incoming_rx) =
            tokio::sync::mpsc::channel::<Result<LinkStream, std::io::Error>>(8);

        let (closing, closing_rx) = tokio::sync::watch::channel(false);
        let accept_loop = tokio::spawn(accept_loop(
            listener,
            acceptor,
            incoming_tx,
            sessions,
            closing_rx,
        ));
        let server = tonic::transport::Server::builder()
            .max_concurrent_streams(MAX_STREAMS)
            .http2_max_pending_accept_reset_streams(Some(16))
            .http2_keepalive_interval(Some(KEEPALIVE_INTERVAL))
            .http2_keepalive_timeout(Some(KEEPALIVE_TIMEOUT))
            .add_service(
                proto::link_server::LinkServer::new(service)
                    .max_decoding_message_size(MAX_MESSAGE_BYTES)
                    .max_encoding_message_size(MAX_MESSAGE_BYTES),
            )
            .serve_with_incoming_shutdown(
                tokio_stream::wrappers::ReceiverStream::new(incoming_rx),
                async move {
                    let _ = on_shutdown.await;
                },
            );
        let ends_accepting = accept_loop.abort_handle();
        let task = tokio::spawn(async move {
            let _ = server.await;
            ends_accepting.abort();
        });
        Ok(Self {
            addr,
            shutdown: Some(shutdown),
            closing,
            task,
            accept_loop,
            tasks,
        })
    }
}

/// Accepts TCP connections, applies the pre-auth caps, runs the TLS
/// handshake with a timeout, and hands authenticated streams to tonic.
async fn accept_loop(
    listener: TcpListener,
    acceptor: tokio_rustls::TlsAcceptor,
    incoming_tx: tokio::sync::mpsc::Sender<Result<LinkStream, std::io::Error>>,
    sessions: Arc<Mutex<HashMap<u64, Session>>>,
    closing: tokio::sync::watch::Receiver<bool>,
) {
    let handshakes = Arc::new(tokio::sync::Semaphore::new(MAX_HANDSHAKES));
    let open = Arc::new(AtomicUsize::new(0));
    let next_id = Arc::new(AtomicU64::new(1));
    let mut rate = AcceptRate::new(std::time::Instant::now());
    loop {
        let Ok((tcp, peer_addr)) = listener.accept().await else {
            continue;
        };
        // AJ-E2010: only from the networks a Fleet Mac is on, and not
        // faster than ACCEPT_RATE: both dropped before any TLS work.
        if !network_allowed(peer_addr.ip()) || !rate.allow(std::time::Instant::now()) {
            drop(tcp);
            continue;
        }
        if open.load(Ordering::SeqCst) >= MAX_CONNECTIONS {
            drop(tcp);
            continue;
        }
        let Ok(permit) = handshakes.clone().try_acquire_owned() else {
            // Too many handshakes in flight: drop before TLS work.
            drop(tcp);
            continue;
        };
        let acceptor = acceptor.clone();
        let tx = incoming_tx.clone();
        let sessions = sessions.clone();
        let open = open.clone();
        let conn_id = next_id.fetch_add(1, Ordering::SeqCst);
        let closing = closing.clone();
        tokio::spawn(async move {
            let handshake = tokio::time::timeout(HANDSHAKE_TIMEOUT, acceptor.accept(tcp)).await;
            drop(permit);
            let Ok(Ok(tls)) = handshake else {
                return;
            };
            let connection = tls.get_ref().1;
            let Some(peer_key) = connection
                .peer_certificates()
                .and_then(|certs| certs.first())
                .and_then(|cert| ed25519_key_of(cert).ok())
            else {
                return;
            };
            let Ok(exporter) = connection.export_keying_material([0_u8; 32], EXPORTER_LABEL, None)
            else {
                return;
            };
            open.fetch_add(1, Ordering::SeqCst);
            let stream = LinkStream {
                inner: tls,
                info: LinkConnInfo {
                    conn_id,
                    peer_key,
                    addr: peer_addr,
                    exporter,
                },
                sessions,
                open,
                closed: closed_signal(closing),
                is_closed: false,
            };
            let _ = tx.send(Ok(stream)).await;
        });
    }
}

#[cfg(test)]
mod listener_hygiene {
    use super::*;

    #[test]
    fn only_the_networks_a_fleet_mac_is_on_may_connect() {
        for ok in [
            "127.0.0.1",
            "10.0.0.5",
            "172.16.3.4",
            "192.168.1.20",
            "169.254.9.9",
            "100.101.102.103",
            "::1",
            "fd7a:115c:a1e0::1",
            "fe80::1",
            "::ffff:192.168.1.2",
        ] {
            assert!(network_allowed(ok.parse().unwrap()), "{ok}");
        }
        for no in [
            "8.8.8.8",
            "100.128.0.1",
            "172.32.0.1",
            "2001:4860:4860::8888",
            "::ffff:8.8.8.8",
        ] {
            assert!(!network_allowed(no.parse().unwrap()), "{no}");
        }
    }

    #[test]
    fn accepts_past_the_rate_wait_for_the_next_second() {
        let start = std::time::Instant::now();
        let mut rate = AcceptRate::new(start);
        assert!((0..ACCEPT_RATE).all(|_| rate.allow(start)));
        assert!(!rate.allow(start));
        assert!(rate.allow(start + Duration::from_secs(1)));
    }
}

#[cfg(test)]
mod pool_content {
    use super::*;

    /// A handler that knows nothing of pools (it keeps every default).
    struct Plain;

    impl NodeHandler for Plain {
        fn local_machine_id(&self) -> String {
            "node-a".into()
        }
        fn telemetry_since(&self, _since: u64) -> Vec<proto::TelemetryDelta> {
            Vec::new()
        }
        fn telemetry_live(&self) -> tokio::sync::broadcast::Receiver<proto::TelemetryDelta> {
            tokio::sync::broadcast::channel(1).1
        }
        fn execute(
            &self,
            _peer: &PeerAccess,
            _action: &proto::control_command::Action,
        ) -> Result<CommandDone, CommandRejection> {
            Err(CommandRejection {
                reason_code: "unknown_record".into(),
                message: String::new(),
            })
        }
        fn audit(&self, _event: LinkAuditEvent) {}
    }

    fn with(payload: proto::telemetry_delta::Payload) -> proto::TelemetryDelta {
        proto::TelemetryDelta {
            origin_machine_id: "node-a".into(),
            sequence: 1,
            hlc_ms: 0,
            hlc_counter: 0,
            payload: Some(payload),
        }
    }

    /// AJ-E1705 (D-32): pool content is held back unless the handler
    /// says the pool spans Macs; everything else goes as before.
    #[test]
    fn a_handler_that_knows_nothing_of_pools_never_sends_one() {
        let peer = PeerAccess {
            machine_id: "console-b".into(),
            permission: Permission::Control,
        };
        let pool = with(proto::telemetry_delta::Payload::Pool(proto::PoolDelta {
            owner_machine_id: "node-a".into(),
            pool_id: "pool-1".into(),
            item: Some(proto::pool_delta::Item::Spec(proto::PoolSpec {
                spans_macs: true,
                ..Default::default()
            })),
        }));
        let numbers = with(proto::telemetry_delta::Payload::Resources(
            proto::MachineResources::default(),
        ));
        assert!(carries_pool_content(&pool));
        assert!(!carries_pool_content(&numbers));
        assert!(!Plain.may_send(&peer, &pool));
        assert!(Plain.may_send(&peer, &numbers));
    }
}
