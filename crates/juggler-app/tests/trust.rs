//! AJ-E1518: the Privacy page's own checks.
//!
//! Every line on the Privacy page (`ui/src/lib/trust-claims.json`, drawn by
//! the app and by `docs/guide/trust.md`) is bound there to the tests that
//! prove it; neither the page nor the guide shows them (J38, D-168). The
//! first test here proves each named test exists. The others are the
//! guarantees no earlier test made:
//! - where the network can be reached from, and which addresses;
//! - that the window reaches only the app;
//! - that no tool is pointed at another address;
//! - that crash reports have nowhere to go, and go only through one file's
//!   use of Sentry's SDK, with its defaults off;
//! - that no switch starts by itself.

// Test crates are pragmatic by policy (QUALITY.md §2).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use common::source::{code_only, functions, product, sources, without_comments};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn read(path: &str) -> String {
    std::fs::read_to_string(repo().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// A crate's shipped code, file by file: its `src/`, without test files
/// (`tests.rs`, `*_tests.rs`, anything under a `tests/` folder) or
/// `#[cfg(test)]` modules.
fn shipped(crate_name: &str) -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    sources(
        &repo().join("crates").join(crate_name).join("src"),
        &mut files,
    );
    files.sort();
    files
        .into_iter()
        .filter(|path| {
            let name = path.file_name().unwrap().to_string_lossy();
            name != "tests.rs"
                && !name.ends_with("_tests.rs")
                && !path.components().any(|part| part.as_os_str() == "tests")
        })
        .map(|path| {
            let text = product(&std::fs::read_to_string(&path).unwrap());
            (path, text)
        })
        .collect()
}

fn workspace_crates() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(repo().join("crates"))
        .unwrap()
        .flatten()
        .filter(|entry| entry.path().join("Cargo.toml").is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

// ---------------------------------------------------------------------
// The claims

#[derive(serde::Deserialize)]
struct Claims {
    groups: Vec<Group>,
}

#[derive(serde::Deserialize)]
struct Group {
    title: String,
    claims: Vec<Claim>,
}

#[derive(serde::Deserialize)]
struct Claim {
    id: String,
    text: String,
    tests: Vec<String>,
}

fn claims() -> Claims {
    serde_json::from_str(&read("ui/src/lib/trust-claims.json")).unwrap()
}

/// Whether `source` defines a test named `name` that runs:
/// - in Rust, `fn name(` with `#[test]` or `#[tokio::test…]` among the
///   attribute and doc lines just above it, and no `#[ignore]` there;
/// - in TypeScript, `it("name"` or `test("name"`, not `.skip`ped.
fn defines_test(path: &str, source: &str, name: &str) -> bool {
    if path.ends_with(".ts") || path.ends_with(".tsx") {
        return [format!("it(\"{name}\""), format!("test(\"{name}\"")]
            .iter()
            .any(|call| {
                source
                    .match_indices(call.as_str())
                    .any(|(at, _)| !source[..at].ends_with('.') && !source[..at].ends_with("skip"))
            });
    }
    let lines: Vec<&str> = source.lines().collect();
    lines.iter().enumerate().any(|(n, line)| {
        let line = line.trim_start();
        if !(line.starts_with(&format!("fn {name}("))
            || line.starts_with(&format!("async fn {name}(")))
        {
            return false;
        }
        let above: Vec<&str> = lines[..n]
            .iter()
            .rev()
            .map(|line| line.trim())
            .take_while(|line| line.starts_with("#[") || line.starts_with("///"))
            .collect();
        above
            .iter()
            .any(|line| *line == "#[test]" || line.starts_with("#[tokio::test"))
            && !above.iter().any(|line| line.starts_with("#[ignore"))
    })
}

#[test]
fn every_trust_claim_names_tests_that_exist() {
    let claims = claims();
    let doc = read("docs/guide/trust.md");
    let mut ids = BTreeSet::new();
    for group in &claims.groups {
        assert!(
            doc.contains(&group.title),
            "docs/guide/trust.md lacks the heading {:?}",
            group.title
        );
        for claim in &group.claims {
            assert!(
                ids.insert(claim.id.clone()),
                "two claims are {:?}",
                claim.id
            );
            assert!(!claim.tests.is_empty(), "{:?} names no test", claim.id);
            assert!(
                doc.contains(&claim.text),
                "docs/guide/trust.md doesn't say {:?} word for word",
                claim.text
            );
            for reference in &claim.tests {
                let (path, name) = reference
                    .split_once("::")
                    .unwrap_or_else(|| panic!("{reference}: not path::test"));
                let source = std::fs::read_to_string(repo().join(path))
                    .unwrap_or_else(|_| panic!("{:?} names {path}, which isn't there", claim.id));
                assert!(
                    defines_test(path, &source, name),
                    "{:?} names {name}, which isn't a running test in {path}",
                    claim.id
                );
            }
        }
    }
    assert!(ids.len() >= 15, "the page lost claims: {ids:?}");
}

/// The check above can tell a test from a helper, and an ignored or
/// skipped test from a running one.
#[test]
fn a_claim_needs_a_running_test() {
    let source = "#[test]\nfn real() {}\n\nfn helper() {}\n\n#[test]\n#[ignore]\nfn parked() {}\n\n/// Doc.\n#[tokio::test(flavor = \"multi_thread\")]\nasync fn live() {}\n";
    assert!(defines_test("a.rs", source, "real"));
    assert!(defines_test("a.rs", source, "live"));
    assert!(!defines_test("a.rs", source, "helper"));
    assert!(!defines_test("a.rs", source, "parked"));
    assert!(defines_test(
        "a.tsx",
        "it(\"does it\", () => {});",
        "does it"
    ));
    assert!(!defines_test(
        "a.tsx",
        "it.skip(\"does it\", () => {});",
        "does it"
    ));
}

// ---------------------------------------------------------------------
// The network

/// Crates that can open a connection: HTTP clients and servers, TLS,
/// WebSockets, gRPC, discovery, raw sockets.
const NETWORK_CRATES: &[&str] = &[
    "ureq",
    "reqwest",
    "hyper",
    "hyper-util",
    "isahc",
    "curl",
    "surf",
    "attohttpc",
    "h2",
    "h3",
    "quinn",
    "rustls",
    "tokio-rustls",
    "native-tls",
    "tokio-native-tls",
    "tungstenite",
    "tokio-tungstenite",
    "async-tungstenite",
    "websocket",
    "tonic",
    "mdns-sd",
    "libmdns",
    "zeroconf",
    "socket2",
    "tauri-plugin-http",
    "tauri-plugin-updater",
    "tauri-plugin-websocket",
    "tauri-plugin-upload",
];

/// Which crates may reach the network, through which, and why. A crate
/// added here is a change to the Privacy page: say what it reaches there.
fn network_allowed() -> BTreeMap<&'static str, BTreeSet<&'static str>> {
    BTreeMap::from([
        // The optional Figurehead account, and opt-in usage statistics
        // through it: figurehead.ai and stats.figurehead.ai.
        ("juggler-account", BTreeSet::from(["ureq", "rustls"])),
        // Fleet: only Macs the user paired, with pinned keys (TLS, gRPC),
        // found by announcing on the local network (mDNS); tokio's sockets.
        (
            "juggler-link",
            BTreeSet::from([
                "hyper-util",
                "rustls",
                "tokio-rustls",
                "tonic",
                "mdns-sd",
                "socket2",
            ]),
        ),
        // The update check (GitHub); Tauri's own HTTP client; Fleet's
        // listener (`link.rs`, tokio's sockets). The test bridge's local
        // server (hyper) is off unless the dev-bridge feature is on.
        (
            "juggler-app",
            BTreeSet::from(["tauri-plugin-updater", "reqwest", "socket2"]),
        ),
        // The OS seams' local connection (`local_ipc`): a Unix socket in a
        // folder only this user can open. tokio's `net` (which its Unix
        // listener needs) brings socket2 along; nothing here opens a
        // network socket, so there is nothing new to say on the Privacy page.
        ("juggler-platform", BTreeSet::from(["socket2"])),
    ])
}

/// The first network crate on each path out of each workspace crate,
/// through its normal (shipped) dependencies, with default features, as
/// `cargo metadata` resolves them for this machine's platform (on a Mac,
/// what ships; offline, so only what the build already has is read).
/// Workspace crates are checked as themselves, so a path stops at one.
///
/// D-131: a crate kept out of the app's workspace on purpose (its own
/// `[workspace]`, listed in the root manifest's `exclude`: the local-model
/// helper, whose llama.cpp build stays out of every `--workspace` gate)
/// is resolved through its own manifest and lock, and held to the same
/// list: the helper is listed nowhere, so it may reach nothing.
fn network_reached() -> BTreeMap<String, BTreeMap<String, String>> {
    let mut reached = network_reached_in(None);
    for name in workspace_crates() {
        let manifest = repo().join("crates").join(&name).join("Cargo.toml");
        let own_workspace = std::fs::read_to_string(&manifest)
            .unwrap()
            .lines()
            .any(|line| line.trim() == "[workspace]");
        if own_workspace && !reached.contains_key(&name) {
            assert!(
                read("Cargo.toml").contains(&format!("\"crates/{name}\"")),
                "{name} has its own workspace but the root manifest doesn't exclude it"
            );
            reached.extend(network_reached_in(Some(&manifest)));
        }
    }
    reached
}

/// [`network_reached`] for one workspace: the app's (`None`), or the one
/// whose manifest is `manifest`.
fn network_reached_in(manifest: Option<&Path>) -> BTreeMap<String, BTreeMap<String, String>> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let version = std::process::Command::new(&cargo)
        .arg("-vV")
        .output()
        .unwrap();
    let host = String::from_utf8_lossy(&version.stdout)
        .lines()
        .find_map(|line| line.strip_prefix("host: ").map(str::to_owned))
        .expect("cargo -vV names its host");
    let mut metadata = std::process::Command::new(cargo);
    metadata
        .args([
            "metadata",
            "--format-version",
            "1",
            "--offline",
            "--filter-platform",
            &host,
        ])
        .current_dir(repo());
    if let Some(manifest) = manifest {
        metadata.arg("--manifest-path").arg(manifest);
    }
    let output = metadata.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let names: BTreeMap<&str, &str> = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|package| {
            (
                package["id"].as_str().unwrap(),
                package["name"].as_str().unwrap(),
            )
        })
        .collect();
    let members: BTreeSet<&str> = metadata["workspace_members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap())
        .collect();
    let nodes: BTreeMap<&str, &serde_json::Value> = metadata["resolve"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|node| (node["id"].as_str().unwrap(), node))
        .collect();
    let mut reached = BTreeMap::new();
    for member in &members {
        let mut found = BTreeMap::new();
        let mut seen = BTreeSet::from([*member]);
        let mut stack = vec![(*member, names[member].to_owned())];
        while let Some((id, path)) = stack.pop() {
            for dep in nodes[id]["deps"].as_array().unwrap() {
                let shipped = dep["dep_kinds"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|kind| kind["kind"].is_null());
                let to = dep["pkg"].as_str().unwrap();
                if !shipped || members.contains(to) {
                    continue;
                }
                let name = names[to];
                let via = format!("{path} > {name}");
                if NETWORK_CRATES.contains(&name) {
                    found.entry(name.to_owned()).or_insert(via);
                } else if seen.insert(to) {
                    stack.push((to, via));
                }
            }
        }
        reached.insert(names[member].to_owned(), found);
    }
    reached
}

#[test]
fn only_the_listed_crates_can_reach_the_network() {
    let allowed = network_allowed();
    let reached = network_reached();
    for name in workspace_crates() {
        let found = reached
            .get(&name)
            .unwrap_or_else(|| panic!("{name} isn't a workspace member"));
        let may = allowed.get(name.as_str()).cloned().unwrap_or_default();
        let extra: Vec<&String> = found
            .iter()
            .filter(|(crate_name, _)| !may.contains(crate_name.as_str()))
            .map(|(_, via)| via)
            .collect();
        assert!(
            extra.is_empty(),
            "{name} can reach the network through {extra:?}: say what it reaches on the Privacy page, then list it here"
        );
    }
    // The test bridge's server is in no build that doesn't ask for it.
    assert!(
        !reached["juggler-app"].contains_key("hyper"),
        "the test bridge's hyper is in the default build: {:?}",
        reached["juggler-app"]
    );
    // And no other crate opens a socket of its own, with std or tokio,
    // but the one loopback client named below.
    for name in workspace_crates() {
        if allowed.contains_key(name.as_str()) {
            continue;
        }
        for (path, text) in shipped(&name) {
            // The tests' stand-ins for a tool (`src/bin/fake_*`) are
            // never in the app; `fake-kimi` plays a local server.
            let stand_in = path
                .to_string_lossy()
                .replace('\\', "/")
                .contains("/src/bin/fake_");
            if stand_in || LOOPBACK_ONLY.iter().any(|file| path.ends_with(file)) {
                continue;
            }
            let code = code_only(&text);
            for socket in ["TcpStream", "TcpListener", "UdpSocket", "tokio::net"] {
                assert!(
                    !code.contains(socket),
                    "{} opens a socket ({socket})",
                    path.display()
                );
            }
        }
    }
}

/// D-106: the one socket outside the network crates: the adapters'
/// loopback client, which reaches only a tool's own server on 127.0.0.1
/// (Kimi Code's `kimi web`, the Privacy page's "kimi-usage" line).
const LOOPBACK_ONLY: &[&str] = &["juggler-adapters/src/local_http.rs"];

#[test]
fn the_loopback_client_reaches_only_127_0_0_1() {
    let text = read("crates/juggler-adapters/src/local_http.rs");
    let code = code_only(&product(&text));
    // One address is built, from 127.0.0.1 and a port, and connected to.
    assert_eq!(code.matches("SocketAddr::from(").count(), 1);
    assert!(text.contains("SocketAddr::from((Ipv4Addr::LOCALHOST, port))"));
    assert_eq!(code.matches("TcpStream::connect").count(), 1);
    assert!(code.contains("TcpStream::connect_timeout(&address"));
    for other in [
        "ToSocketAddrs",
        "UdpSocket",
        "TcpListener",
        "lookup_host",
        "to_socket_addrs",
    ] {
        assert!(!code.contains(other), "{other}");
    }
    // Kimi Code's usage is its one caller.
    let callers: Vec<PathBuf> = shipped("juggler-adapters")
        .into_iter()
        .filter(|(_, text)| code_only(text).contains("local_http::get("))
        .map(|(path, _)| path)
        .collect();
    assert_eq!(callers.len(), 1, "{callers:?}");
    assert!(callers[0].ends_with("juggler-adapters/src/kimi_usage.rs"));
}

/// D-106: Kimi Code's `server.token` is named only where a copy leaves it
/// behind and where its usage is asked, and read in one function, for one
/// request: never kept in a field, logged or put in an error.
#[test]
fn the_kimi_server_token_is_read_in_one_place_for_one_request() {
    let mut naming = Vec::new();
    for name in workspace_crates() {
        for (path, text) in shipped(&name) {
            if text.contains("\"server.token\"") {
                naming.push(path);
            }
        }
    }
    naming.sort();
    let names: Vec<String> = naming
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["kimi_environment.rs", "kimi_usage.rs"]);
    let usage = product(&read("crates/juggler-adapters/src/kimi_usage.rs"));
    let code = without_comments(&usage);
    let readers: Vec<String> = functions(&code)
        .into_iter()
        .filter(|(_, body)| body.contains("TOKEN_FILE"))
        .map(|(function, _)| function)
        .collect();
    assert_eq!(readers, ["read_token"]);
    // Held only as a zeroed-on-drop value, never logged.
    assert!(code.contains("fn read_token(home: &Path) -> Option<Zeroizing<String>>"));
    for logger in ["tracing::", "log::", "println!", "eprintln!"] {
        assert!(!code.contains(logger), "{logger}");
    }
    let environment = without_comments(&product(&read(
        "crates/juggler-adapters/src/kimi_environment.rs",
    )));
    for (function, body) in functions(&environment) {
        assert!(
            !body.contains("server.token"),
            "kimi_environment.rs: fn {function} names the token"
        );
    }
}

fn host(url: &str) -> &str {
    url.split("://")
        .nth(1)
        .and_then(|rest| rest.split(['/', ':', '?', '"', ' ']).next())
        .unwrap_or("")
}

/// The hosts the network crates' own code may name: ours, and test or
/// internal names that never leave the Mac.
const OUR_HOSTS: &[&str] = &[
    "figurehead.ai",
    "stats.figurehead.ai",
    "github.com",
    // Debug builds' local endpoints.
    "localhost",
    // Fleet's HTTP authority over a pinned TLS connection to a paired Mac.
    "aijuggler.node",
    // AJ-E1611: the once-a-day check for new tool versions (the Privacy
    // page's "tool-updates" line): npm's public registry, which lists
    // every registered tool's versions (`tool_updates.rs` checks the
    // specs).
    "registry.npmjs.org",
];

/// Every `http://…` or `https://…` in `code`, by host.
fn hosts_in(code: &str) -> Vec<String> {
    let mut out = Vec::new();
    for scheme in ["https://", "http://"] {
        let mut from = 0;
        while let Some(at) = code[from..].find(scheme) {
            let start = from + at;
            out.push(host(&code[start..]).to_owned());
            from = start + scheme.len();
        }
    }
    out
}

#[test]
fn the_app_reaches_only_its_own_addresses() {
    // What the network crates are pointed at.
    assert_eq!(host(juggler_account::PRODUCTION_URL), "figurehead.ai");
    assert_eq!(
        host(juggler_stats::cycle::REPORTS_URL),
        "stats.figurehead.ai"
    );
    assert_eq!(
        host(juggler_stats::cycle::CONFIG_URL),
        "stats.figurehead.ai"
    );
    assert!(
        juggler_app::updates::FEED_BASE.starts_with("https://github.com/figurehead-ai/"),
        "{}",
        juggler_app::updates::FEED_BASE
    );
    // Every address the network code names is one of ours: the crates
    // that make requests, and the app's files that hand requests to them.
    let mut checked = 0;
    for name in ["juggler-account", "juggler-stats", "juggler-link"] {
        for (path, text) in shipped(name) {
            for found in hosts_in(&without_comments(&text)) {
                assert!(
                    found.is_empty() || OUR_HOSTS.contains(&found.as_str()),
                    "{} names {found}",
                    path.display()
                );
                checked += 1;
            }
        }
    }
    for (path, text) in shipped("juggler-app") {
        if !(text.contains("HttpRequest") || text.contains("Transport")) {
            continue;
        }
        for found in hosts_in(&without_comments(&text)) {
            assert!(
                found.is_empty() || OUR_HOSTS.contains(&found.as_str()),
                "{} hands a request {found}",
                path.display()
            );
            checked += 1;
        }
    }
    assert!(
        checked >= 4,
        "the scan found almost no addresses ({checked})"
    );
    // The builds use those: no workflow, script, Cargo config or the
    // justfile points a build at another address.
    for name in [
        "AIJ_UPDATER_ENDPOINT",
        "AIJ_UPDATER_FEED_BASE",
        "AI_JUGGLER_FIGUREHEAD_URL",
    ] {
        assert_eq!(build_settings_naming(name), Vec::<String>::new(), "{name}");
    }
}

/// The build's own settings (CI workflows, scripts, Cargo config, the
/// justfile) that name `variable`.
fn build_settings_naming(variable: &str) -> Vec<String> {
    let mut found = Vec::new();
    for dir in [".github", "scripts", ".cargo"] {
        let mut stack = vec![repo().join(dir)];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if std::fs::read_to_string(&path).is_ok_and(|text| text.contains(variable)) {
                    found.push(path.display().to_string());
                }
            }
        }
    }
    if read("justfile").contains(variable) {
        found.push("justfile".to_owned());
    }
    found
}

/// AJ-E3813 (ADR-0035 §11.2, §11.8): a model download reaches only the
/// compiled model hosts and their file hosts, from one place: the
/// streamed GET is called by the transfer alone, which checks every URL
/// and every redirect hop with the one parser first.
#[test]
fn a_model_download_reaches_only_the_compiled_model_hosts() {
    use juggler_app::features::ai::models::source;
    assert_eq!(
        source::DOWNLOAD_HOSTS,
        &["huggingface.co", "models.figurehead.ai"]
    );
    assert!(
        source::HF_REDIRECT_HOSTS
            .iter()
            .all(|host| host.ends_with(".hf.co")),
        "{:?}",
        source::HF_REDIRECT_HOSTS
    );
    assert_eq!(source::MAX_REDIRECTS, 3);
    let callers: Vec<String> = workspace_crates()
        .into_iter()
        .flat_map(|name| shipped(&name))
        .filter(|(_, text)| code_only(text).contains(".get_stream("))
        .map(|(path, _)| path.to_string_lossy().replace('\\', "/"))
        .collect();
    assert_eq!(callers.len(), 1, "{callers:?}");
    assert!(
        callers[0].ends_with("crates/juggler-app/src/features/ai/models/transfer.rs"),
        "{callers:?}"
    );
}

/// D-108 (AJ-E1107 R5): only the release build is given crash reports'
/// Sentry address (the macOS build workflow, as a named secret for its
/// compile step, passed in by the nightly release), and nothing prints it.
#[test]
fn crash_reports_address_reaches_only_the_release_build() {
    let mut naming: Vec<String> = build_settings_naming("AI_JUGGLER_CRASH_ENDPOINT")
        .iter()
        .map(|path| {
            std::path::Path::new(path)
                .file_name()
                .map_or_else(|| path.clone(), |name| name.to_string_lossy().into_owned())
        })
        .collect();
    naming.sort();
    assert_eq!(naming, ["build-macos.yml", "nightly.yml"]);
    for workflow in ["build-macos.yml", "nightly.yml"] {
        let text = read(&format!(".github/workflows/{workflow}"));
        for line in text.lines().filter(|line| line.contains("CRASH_ENDPOINT")) {
            assert!(
                line.trim_start().starts_with("AI_JUGGLER_CRASH_ENDPOINT:"),
                "{workflow} uses the crash address beyond passing it: {line}"
            );
        }
    }
    // The address is read only to say whether sending is possible, and the
    // crash code holds no way to send.
    let crash = product(&read("crates/juggler-app/src/crash.rs"));
    let code = code_only(&crash);
    let uses: Vec<usize> = code
        .match_indices("service_address()")
        .map(|(at, _)| at)
        .filter(|at| !code[..*at].ends_with("fn "))
        .collect();
    assert_eq!(
        uses.len(),
        1,
        "crash.rs uses the reporting address beyond `can_send`"
    );
    assert!(code[uses[0]..].starts_with("service_address().is_some()"));
    for sender in ["Transport", "HttpRequest", "ureq", "reqwest", "TcpStream"] {
        assert!(!code.contains(sender), "crash.rs can send: {sender}");
    }
    for (path, text) in shipped("juggler-app") {
        if path.ends_with("crash.rs") {
            continue;
        }
        assert!(
            !code_only(&text).contains("service_address"),
            "{} uses the crash reporting address",
            path.display()
        );
    }
}

/// D-108: Sentry's SDK is used in one file (`crash_sentry.rs`), never set
/// up globally (no `sentry::init`, hub or scope, so it captures nothing by
/// itself), with no transport, integrations or sessions of its own and
/// our scrubber as `before_send`; and the crate is pinned with its default
/// features off, so none of the SDK's data collection is built in.
#[test]
fn only_one_file_uses_sentrys_sdk_and_without_its_defaults() {
    for (path, text) in shipped("juggler-app") {
        let code = code_only(&text);
        let uses = code
            .match_indices("sentry::")
            .any(|(at, _)| !code[..at].ends_with("crash_"));
        assert_eq!(
            uses,
            path.ends_with("crash_sentry.rs"),
            "{} uses Sentry's SDK",
            path.display()
        );
    }
    let sdk = code_only(&product(&read("crates/juggler-app/src/crash_sentry.rs")));
    for global in [
        "sentry::init",
        "Hub::",
        "bind_client",
        "configure_scope",
        "with_scope",
        "capture_",
        "add_integration",
        "options.transport",
    ] {
        assert!(!sdk.contains(global), "crash_sentry.rs uses {global}");
    }
    for option in [
        "options.dsn = None;",
        "options.default_integrations = false;",
        "options.integrations = Vec::new();",
        "options.send_default_pii = false;",
        "options.server_name = None;",
        "options.attach_stacktrace = false;",
        "options.auto_session_tracking = false;",
        "options.before_send = Some(Arc::new(move |event| scrubbed(event, &identity)));",
    ] {
        assert!(sdk.contains(option), "crash_sentry.rs lacks {option}");
    }
    // The dependency: exact, no default features, no features added.
    let manifest = read("crates/juggler-app/Cargo.toml");
    let line = manifest
        .lines()
        .find(|line| line.starts_with("sentry ="))
        .expect("the sentry dependency");
    assert!(line.contains(r#"version = "=0."#), "{line}");
    assert!(line.contains("default-features = false"), "{line}");
    assert!(!line.contains("features = ["), "{line}");
    for name in workspace_crates() {
        if name == "juggler-app" {
            continue;
        }
        let other = read(&format!("crates/{name}/Cargo.toml"));
        assert!(
            !other.lines().any(|line| line.starts_with("sentry")),
            "{name} depends on Sentry's SDK"
        );
    }
}

/// AJ-E1516: the sender is its own module, built only into a release
/// build given the address (`build.rs`), never into one without; and it
/// sends only what the user chose to send (`queued/`).
#[test]
fn the_crash_sender_is_built_only_with_an_address() {
    let lib = read("crates/juggler-app/src/lib.rs");
    assert!(
        lib.contains("#[cfg(any(crash_sender, test))]\npub mod crash_send;"),
        "the sender's module is declared without the build's gate"
    );
    let starts: Vec<&str> = lib.matches("crash_send::").collect();
    assert_eq!(starts.len(), 1, "lib.rs reaches the sender once");
    assert!(lib.contains("#[cfg(crash_sender)]\n    crash_send::start(&app_state);"));
    let build = without_comments(&read("crates/juggler-app/build.rs"));
    assert!(build.contains(r#"std::env::var("AI_JUGGLER_CRASH_ENDPOINT")"#));
    assert!(build.contains(r#"profile == "release""#));
    assert!(build.contains(r#"if release && address.starts_with("https://")"#));
    assert_eq!(build.matches("rustc-cfg=crash_sender").count(), 1);
    // Nothing else in the app reaches the sender (`cfg!(crash_sender)`,
    // the build's flag, is no use of it).
    for (path, text) in shipped("juggler-app") {
        if path.ends_with("lib.rs") || path.ends_with("crash_send.rs") {
            continue;
        }
        assert!(
            !code_only(&text).contains("crash_send::"),
            "{} reaches the crash sender",
            path.display()
        );
    }
    // It sends from the queue the user's answers fill, and never under Never.
    let sender = product(&read("crates/juggler-app/src/crash_send.rs"));
    assert!(without_comments(&sender).contains(r#"dir.join("queued")"#));
    assert!(without_comments(&sender).contains(r#"if effective == "never""#));
}

#[test]
fn the_window_can_reach_nothing_but_the_app() {
    let conf: serde_json::Value =
        serde_json::from_str(&read("crates/juggler-app/tauri.conf.json")).unwrap();
    let csp = conf["app"]["security"]["csp"].as_str().unwrap();
    let directives: BTreeMap<&str, &str> = csp
        .split(';')
        .filter_map(|part| part.trim().split_once(' '))
        .collect();
    assert_eq!(directives.get("default-src"), Some(&"'self'"), "{csp}");
    assert_eq!(
        directives.get("connect-src"),
        Some(&"ipc: http://ipc.localhost"),
        "the window may talk to the app and nothing else: {csp}"
    );
    // The other editions change names and icons, never the policy.
    for edition in ["tauri.dev.conf.json", "tauri.nightly.conf.json"] {
        let other: serde_json::Value =
            serde_json::from_str(&read(&format!("crates/juggler-app/{edition}"))).unwrap();
        assert!(
            other["app"]["security"].is_null(),
            "{edition} overrides the window's security"
        );
    }
    // And no window is given a way out: no HTTP, shell, file, WebSocket or
    // opener permission (links out go through the app's own commands).
    for entry in std::fs::read_dir(repo().join("crates/juggler-app/capabilities"))
        .unwrap()
        .flatten()
    {
        let capability: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(entry.path()).unwrap()).unwrap();
        // No remote page is given the app's commands.
        assert!(
            capability.get("remote").is_none(),
            "{} lets remote URLs in",
            entry.path().display()
        );
        for permission in capability["permissions"].as_array().unwrap() {
            let permission = permission
                .as_str()
                .or_else(|| permission["identifier"].as_str())
                .unwrap();
            for denied in ["http:", "shell:", "fs:", "websocket:", "upload:", "opener:"] {
                assert!(
                    !permission.starts_with(denied),
                    "{} grants {permission}",
                    entry.path().display()
                );
            }
        }
    }
}

/// The settings that send a tool's traffic somewhere other than its
/// provider: environment variables and Codex config keys.
const REDIRECTS: &[&str] = &[
    "ANTHROPIC_BASE_URL",
    "ANTHROPIC_API_URL",
    "ANTHROPIC_BEDROCK_BASE_URL",
    "ANTHROPIC_VERTEX_BASE_URL",
    "CLAUDE_CODE_USE_BEDROCK",
    "CLAUDE_CODE_USE_VERTEX",
    "apiKeyHelper",
    "OPENAI_BASE_URL",
    "OPENAI_API_BASE",
    "CODEX_BASE_URL",
    "openai_base_url",
    "chatgpt_base_url",
    "model_providers",
    "HTTPS_PROXY",
    "HTTP_PROXY",
    "ALL_PROXY",
    "https_proxy",
    "http_proxy",
    "all_proxy",
];

/// AJ-E1601 (D-34): the only shipped files that may name a redirect, and
/// the one each may name: the adapters' writers for a profile added
/// "through another service", each setting the one its tool reads.
const SERVICE_WRITERS: &[(&str, &str)] = &[
    (
        "crates/juggler-adapters/src/claude_endpoint.rs",
        "ANTHROPIC_BASE_URL",
    ),
    (
        "crates/juggler-adapters/src/codex_endpoint.rs",
        "model_providers",
    ),
];

/// The only shipped files that may name a redirect to take it AWAY, and
/// the one each may name: a launch started inside another Claude Code
/// session drops that session's routing (`ANTHROPIC_BASE_URL`), so it
/// never goes the host's way. Each names it once, in its list of keys to
/// remove, and sets nothing.
const REDIRECT_REMOVERS: &[(&str, &str, &str)] = &[(
    "crates/juggler-adapters/src/claude_env.rs",
    "ANTHROPIC_BASE_URL",
    "pub const PARENT_SESSION_ROUTING_KEYS: [&str; 1] = [\"ANTHROPIC_BASE_URL\"];",
)];

/// The services' data (`services.json`), as shipped.
fn service_presets() -> &'static [juggler_adapter::endpoint::ServicePreset] {
    juggler_adapters::services::presets()
}

/// Every `http://` or `https://` address in `text`, as written.
fn addresses_in(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for scheme in ["https://", "http://"] {
        let mut rest = text;
        while let Some(at) = rest.find(scheme) {
            let address: String = rest[at..]
                .chars()
                .take_while(|c| !c.is_whitespace() && !matches!(c, '"' | '\'' | '`' | ',' | ')'))
                .collect();
            rest = &rest[at + scheme.len()..];
            out.push(address);
        }
    }
    out
}

#[test]
fn ai_juggler_never_points_a_tool_at_another_address() {
    // AI Juggler's own shipped code never names one, in any file under a
    // crate's `src/` (code, and files it includes), so it can't set one —
    // except the two writers for a profile added through another service,
    // each naming only its tool's own setting (D-34). A value the user
    // typed into a launch setting's environment is theirs.
    let mut found = Vec::new();
    for name in workspace_crates() {
        let mut files = Vec::new();
        let mut stack = vec![repo().join("crates").join(&name).join("src")];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if path.file_name().is_some_and(|dir| dir != "tests") {
                        stack.push(path);
                    }
                } else {
                    files.push(path);
                }
            }
        }
        for path in files {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let file = path.file_name().unwrap().to_string_lossy();
            if file == "tests.rs" || file.ends_with("_tests.rs") {
                continue;
            }
            let text = if file.ends_with(".rs") {
                product(&text)
            } else {
                text
            };
            let rel = path
                .strip_prefix(repo())
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            for redirect in REDIRECTS {
                // A remover names it once, in its list of keys to remove.
                let removes = REDIRECT_REMOVERS.iter().any(|(file, name, line)| {
                    *file == rel
                        && name == redirect
                        && without_comments(&text).matches(redirect).count() == 1
                        && text.contains(line)
                });
                let allowed = removes || SERVICE_WRITERS.contains(&(rel.as_str(), *redirect));
                if !allowed && without_comments(&text).contains(redirect) {
                    found.push(format!("{rel} names {redirect}"));
                }
            }
            // The writers name no address of their own: the address is
            // always a preset's, handed in.
            if SERVICE_WRITERS.iter().any(|(writer, _)| *writer == rel) {
                let code = without_comments(&text);
                if !addresses_in(&code).is_empty() {
                    found.push(format!("{rel} names an address of its own"));
                }
            }
            // The presets are read in one place only, and an address is
            // never built in code: `ServiceEndpoint` comes only from them.
            if file.ends_with(".rs") {
                let code = without_comments(&text);
                if code.contains("services.json")
                    && rel != "crates/juggler-adapters/src/services.rs"
                {
                    found.push(format!("{rel} reads the services' data"));
                }
                let built = code.matches("ServiceEndpoint {").count()
                    - code.matches("struct ServiceEndpoint {").count()
                    - code.matches("impl ServiceEndpoint {").count();
                if built > 0 {
                    found.push(format!("{rel} builds a ServiceEndpoint by hand"));
                }
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_provider_address_is_only_ever_one_a_service_publishes() {
    // The allowed hosts come from the presets' data, never a second list:
    // each address is https, and is written, word for word, in the
    // research the preset was checked against (docs/research/).
    let mut research = String::new();
    for entry in std::fs::read_dir(repo().join("docs/research"))
        .unwrap()
        .flatten()
    {
        if entry.path().extension().is_some_and(|ext| ext == "md") {
            research.push_str(&std::fs::read_to_string(entry.path()).unwrap());
        }
    }
    let mut hosts = BTreeSet::new();
    assert!(!service_presets().is_empty());
    for preset in service_presets() {
        for endpoint in &preset.endpoints {
            let host = endpoint
                .https_host()
                .unwrap_or_else(|| panic!("{}: {} isn't https", preset.id, endpoint.base_url));
            hosts.insert(host.to_owned());
            assert!(
                research.contains(&endpoint.base_url),
                "{}: {} isn't in the research as published",
                preset.id,
                endpoint.base_url
            );
        }
    }

    // What the writers really write: for every preset and every tool that
    // speaks its protocol, the profile's own folder gets that preset's
    // address and no other.
    let tools: Vec<std::sync::Arc<dyn juggler_adapter::HarnessAdapter>> = vec![
        std::sync::Arc::new(juggler_adapters::ClaudeCodeAdapter::with_bin(
            "/nonexistent/claude",
        )),
        std::sync::Arc::new(juggler_adapters::CodexAdapter::with_bin(
            "/nonexistent/codex",
        )),
    ];
    let mut written = 0;
    for preset in service_presets() {
        for tool in &tools {
            let Some(endpoint) = tool.endpoint_wire().and_then(|wire| preset.endpoint(wire)) else {
                continue;
            };
            let dir = tempfile::tempdir().unwrap();
            let profile = dir.path().join("profile");
            tool.prepare_account(&profile).unwrap();
            tool.configure_endpoint(&profile, endpoint, "a-model")
                .unwrap();
            // A fresh profile folder is flat: its writer's files sit at the
            // top.
            for path in std::fs::read_dir(&profile)
                .unwrap()
                .flatten()
                .map(|entry| entry.path())
            {
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                for address in addresses_in(&text) {
                    assert_eq!(address, endpoint.base_url, "{}", path.display());
                    written += 1;
                }
            }
            // Never outside the profile's own folder.
            let outside: Vec<_> = std::fs::read_dir(dir.path())
                .unwrap()
                .flatten()
                .map(|entry| entry.file_name())
                .collect();
            assert_eq!(outside, ["profile"]);
        }
    }
    assert!(
        written >= hosts.len(),
        "every published address was written"
    );
}

// ---------------------------------------------------------------------
// Switching

/// What moves work to another account or Mac: on this Mac, and on this
/// Mac when a paired Mac sends it.
const MOVES: &[&str] = &[
    "session_handover_impl",
    "switch_execute_impl",
    // switch_execute_impl with the ticks the switch carries out (D-51).
    "switch_execute_with",
    "switch_execute_core",
    // 0.3.5: switch_execute_impl continuing in Desktop or CLI (walks).
    "switch_execute_to",
    // D-76: switch_execute_impl leaving out the start (the lab, tests).
    "switch_execute_cut",
    "switch_undo_impl",
    "switch_back_execute_impl",
    "switch_back_execute_to_impl",
    "fleet_switch_execute_impl",
    "fleet_switch_back_execute_impl",
    "take_handover_here",
    "switch_back_here",
];

/// Where they may be called from: the window's commands, each run by a
/// click here; and Fleet's node handler, run by a paired Mac's request
/// (made by a click there).
const ON_CLICK: &[&str] = &[
    "session_handover",
    "switch_execute",
    "switch_undo",
    "switch_back_execute",
    "fleet_switch_execute",
    "fleet_switch_back_execute",
];
const FROM_A_PAIRED_MAC: &[&str] = &["take_handover"];

#[test]
fn nothing_switches_on_its_own() {
    let mut calls = Vec::new();
    let mut commands = BTreeSet::new();
    for (path, text) in shipped("juggler-app") {
        let code = code_only(&text);
        for (function, body) in functions(&code) {
            if ON_CLICK.contains(&function.as_str()) {
                let at = code.find(body).unwrap();
                let above = &code[code[..at].rfind("\n\n").unwrap_or(0)..at];
                assert!(
                    above.contains("#[tauri::command"),
                    "{function} in {} isn't a window command",
                    path.display()
                );
                commands.insert(function.clone());
            }
            for name in MOVES {
                let call = format!("{name}(");
                let mut from = 0;
                while let Some(found) = body[from..].find(&call) {
                    let at = from + found;
                    from = at + call.len();
                    let before = body[..at].chars().next_back();
                    if before.is_some_and(|c| c.is_alphanumeric() || c == '_')
                        || body[..at].trim_end().ends_with("fn")
                    {
                        continue;
                    }
                    calls.push((
                        path.display().to_string(),
                        function.clone(),
                        (*name).to_owned(),
                    ));
                }
            }
        }
    }
    assert_eq!(
        commands.len(),
        ON_CLICK.len(),
        "a window command moved: found {commands:?}"
    );
    let allowed: BTreeSet<&str> = MOVES
        .iter()
        .chain(ON_CLICK)
        .chain(FROM_A_PAIRED_MAC)
        .copied()
        .collect();
    let strays: Vec<_> = calls
        .iter()
        .filter(|(_, caller, _)| !allowed.contains(caller.as_str()))
        .collect();
    assert!(
        strays.is_empty(),
        "work moves from something nobody clicked: {strays:#?}"
    );
    assert!(
        calls.len() >= ON_CLICK.len(),
        "the scan found no calls: {calls:?}"
    );
}

/// The scan above sees past comments and strings, so neither can make a
/// stray call look allowed or hide one.
#[test]
fn the_switch_scan_sees_through_comments_and_strings() {
    let code = code_only(
        "fn ingest() {\n    // like fn switch_execute(\n    let _ = \"fn switch_execute(\";\n    switch_execute_impl(state);\n}\n",
    );
    let found: Vec<(String, bool)> = functions(&code)
        .into_iter()
        .map(|(name, body)| (name, body.contains("switch_execute_impl(")))
        .collect();
    assert_eq!(found, vec![("ingest".to_owned(), true)]);
}

// ---------------------------------------------------------------------
// What starts by itself

/// The calls that start a tool, an app or AI Juggler itself, and where
/// each is looked for: every shipped file of the app and the adapters
/// (`""`), or one folder or file (a name too common to look for
/// everywhere, or every such call in that file).
const START_CALLS: &[(&str, &str)] = &[
    ("start_place(", ""),
    ("start_hidden(", ""),
    ("start_held(", ""),
    ("places::restart(", ""),
    ("restart(", "crates/juggler-app/src/features/places/"),
    ("spawn_watchdog(", ""),
    ("spawn_watchdog_with(", ""),
    (
        "Command::new(",
        "crates/juggler-app/src/features/app/crash.rs",
    ),
    ("run_reading(", ""),
    ("spawn(", "crates/juggler-adapters/src/kimi_usage.rs"),
    ("launch_checked(", ""),
    ("come_back(", ""),
    (
        "start_again(",
        "crates/juggler-app/src/features/sessions/restart.rs",
    ),
];

/// Every place one of those calls may be made: the call, the file, the
/// function it's in, and the Privacy page's line that says so (a claim
/// id in `ui/src/lib/trust-claims.json`).
const STARTS: &[(&str, &str, &str, &str)] = &[
    // Keep alive: an app that stopped, and a profile with no window.
    (
        "start_place(",
        "crates/juggler-app/src/features/places/mod.rs",
        "act",
        "self-start-keep-alive",
    ),
    (
        "restart(",
        "crates/juggler-app/src/features/places/mod.rs",
        "act",
        "self-start-keep-alive",
    ),
    // Your click: Open, Start, Restart, and Continue in Desktop.
    (
        "start_place(",
        "crates/juggler-app/src/features/places/mod.rs",
        "open",
        "profile-start-folder",
    ),
    (
        "start_place(",
        "crates/juggler-app/src/features/places/mod.rs",
        "restart",
        "profile-start-folder",
    ),
    (
        "restart(",
        "crates/juggler-app/src/features/places/commands.rs",
        "places_restart",
        "profile-start-folder",
    ),
    (
        "start_place(",
        "crates/juggler-app/src/features/places/handoff.rs",
        "start",
        "desktop-handoff",
    ),
    // A switch's move reopening the apps it quit.
    (
        "start_held(",
        "crates/juggler-app/src/features/handover/moving_real.rs",
        "start",
        "self-start-move",
    ),
    // A closed Claude app profile opened while you're away.
    (
        "start_hidden(",
        "crates/juggler-app/src/features/quota/app_launch.rs",
        "run",
        "limit-app-launch",
    ),
    // Reopen AI Juggler if it quits unexpectedly: the watchdog and its relaunch.
    (
        "spawn_watchdog(",
        "crates/juggler-app/src/features/app/crash.rs",
        "follow_setting",
        "self-start-reopen",
    ),
    (
        "spawn_watchdog_with(",
        "crates/juggler-app/src/features/app/crash.rs",
        "spawn_watchdog",
        "self-start-reopen",
    ),
    (
        "Command::new(",
        "crates/juggler-app/src/features/app/crash.rs",
        "spawn_watchdog_with",
        "self-start-reopen",
    ),
    (
        "Command::new(",
        "crates/juggler-app/src/features/app/crash.rs",
        "watch",
        "self-start-reopen",
    ),
    // Restart sessions that crash.
    (
        "start_again(",
        "crates/juggler-app/src/features/sessions/restart.rs",
        "restart",
        "self-start-restart-sessions",
    ),
    // Sessions between turns resumed after a quit or a crash; Resume clicked.
    (
        "come_back(",
        "crates/juggler-app/src/features/runtime/pickup.rs",
        "after_restart",
        "self-start-pickup",
    ),
    (
        "come_back(",
        "crates/juggler-app/src/features/runtime/pickup.rs",
        "resume_impl",
        "runtime-launch",
    ),
    // Claude Code's /usage, and Kimi Code's kimi web.
    (
        "run_reading(",
        "crates/juggler-app/src/features/quota/probe.rs",
        "run",
        "limit-check",
    ),
    (
        "spawn(",
        "crates/juggler-adapters/src/kimi_usage.rs",
        "self_started",
        "kimi-usage",
    ),
    // The on-device AI helpers.
    (
        "launch_checked(",
        "crates/juggler-app/src/features/ai/engines/helper.rs",
        "start_checked",
        "self-start-ai-helpers",
    ),
    (
        "launch_checked(",
        "crates/juggler-app/src/features/ai/engines/helper.rs",
        "launch",
        "self-start-ai-helpers",
    ),
];

fn claim_ids() -> BTreeSet<String> {
    claims()
        .groups
        .into_iter()
        .flat_map(|group| group.claims)
        .map(|claim| claim.id)
        .collect()
}

/// Everything that starts a tool, an app or AI Juggler itself without a
/// click is on the Privacy page: each start call is made only where
/// [`STARTS`] says, and each place names a line that's there. A new
/// caller fails until it's listed with its line.
#[test]
fn every_start_is_on_the_privacy_page() {
    let root = repo();
    let mut found = BTreeSet::new();
    for krate in ["juggler-app", "juggler-adapters"] {
        for (path, text) in shipped(krate) {
            let file = path
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let code = code_only(&text);
            let functions = functions(&code);
            for (call, scope) in START_CALLS {
                if !file.starts_with(scope) {
                    continue;
                }
                let mut from = 0;
                while let Some(found_at) = code[from..].find(call) {
                    let at = from + found_at;
                    from = at + call.len();
                    let before = code[..at].chars().next_back();
                    if before.is_some_and(|c| c.is_alphanumeric() || c == '_')
                        || code[..at].trim_end().ends_with("fn")
                    {
                        continue;
                    }
                    // The innermost function it's in.
                    let caller = functions
                        .iter()
                        .filter(|(_, body)| {
                            let start = body.as_ptr() as usize - code.as_ptr() as usize;
                            start <= at && at < start + body.len()
                        })
                        .min_by_key(|(_, body)| body.len())
                        .map(|(name, _)| name.clone())
                        .unwrap_or_default();
                    found.insert(((*call).to_owned(), file.clone(), caller));
                }
            }
        }
    }
    let listed: BTreeSet<(String, String, String)> = STARTS
        .iter()
        .map(|(call, file, function, _)| {
            (
                (*call).to_owned(),
                (*file).to_owned(),
                (*function).to_owned(),
            )
        })
        .collect();
    assert_eq!(
        found, listed,
        "a start was added, moved or removed: say it on the Privacy page and list it in STARTS"
    );
    let ids = claim_ids();
    for (call, file, function, claim) in STARTS {
        assert!(
            ids.contains(*claim),
            "{call} in {file}'s {function} names {claim:?}, which isn't on the Privacy page"
        );
    }
}

/// Each registered tool, the file its adapter's usage reads are in, and
/// the Privacy page's lines that say how its usage is read (none: it has
/// no usage read).
const USAGE_READS: &[(&str, &str, &[&str])] = &[
    (
        "claude-code",
        "crates/juggler-adapters/src/claude_code.rs",
        &["limit-check", "limit-app-launch"],
    ),
    (
        "codex",
        "crates/juggler-adapters/src/codex.rs",
        &["codex-usage"],
    ),
    ("opencode", "crates/juggler-adapters/src/opencode.rs", &[]),
    (
        "kimi-code",
        "crates/juggler-adapters/src/kimi_code.rs",
        &["kimi-usage"],
    ),
    (
        "grok-build",
        "crates/juggler-adapters/src/grok_build.rs",
        &["grok-usage"],
    ),
    ("zcode", "crates/juggler-adapters/src/zcode.rs", &[]),
    (
        "muse-code",
        "crates/juggler-adapters/src/muse.rs",
        &["muse-usage"],
    ),
    (
        "hermes-agent",
        "crates/juggler-adapters/src/hermes.rs",
        &["hermes-usage"],
    ),
];

/// What makes a tool's usage read by asking it: its own usage command
/// (`Ask::Command`), its own service (`Ask::Service`), or its desktop app
/// opened to refresh it.
const USAGE_ASKS: [&str; 3] = [
    "fn limits_probe_spec(",
    "fn plan_usage(",
    "fn limits_app_refreshes(",
];

/// Every tool in the registry whose usage is read by asking it has its
/// line on the Privacy page, and no other adapter file asks: a new tool,
/// or a new usage read, fails until it's said there.
#[test]
fn every_tool_whose_usage_is_asked_has_its_line_on_the_privacy_page() {
    let registry = juggler_app::state::default_registry();
    let registered: BTreeSet<String> = registry
        .ids()
        .iter()
        .filter_map(|id| registry.get(id))
        .map(|adapter| adapter.spec().id.to_string())
        .collect();
    let listed: BTreeSet<String> = USAGE_READS
        .iter()
        .map(|(tool, _, _)| (*tool).to_owned())
        .collect();
    assert_eq!(
        registered, listed,
        "a tool was added or removed: say whether and how its usage is read"
    );
    let ids = claim_ids();
    for (tool, file, lines) in USAGE_READS {
        let code = code_only(&product(&read(file)));
        let asks = USAGE_ASKS.iter().any(|ask| code.contains(ask));
        assert_eq!(
            asks,
            !lines.is_empty(),
            "{tool}: its usage is asked in {file} but the page doesn't say so, or the other way round"
        );
        for line in *lines {
            assert!(
                ids.contains(*line),
                "{tool} names {line:?}, which isn't on the Privacy page"
            );
        }
    }
    let root = repo();
    for (path, text) in shipped("juggler-adapters") {
        let code = code_only(&text);
        if USAGE_ASKS.iter().any(|ask| code.contains(ask)) {
            let file = path
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            assert!(
                USAGE_READS
                    .iter()
                    .any(|(_, listed, lines)| *listed == file && !lines.is_empty()),
                "{file} asks a tool for its usage, and no line on the Privacy page says so"
            );
        }
    }
}

// ---------------------------------------------------------------------
// The vendors' terms

#[test]
fn every_tool_names_its_terms_and_the_preview_matches() {
    let preview = read("ui/src/preview/tools.ts");
    let register = read("docs/qa/evidence/AJ-E1518/terms-claims-register.md");
    let registry = juggler_app::state::default_registry();
    let ids = registry.ids();
    assert!(!ids.is_empty());
    for adapter in ids.iter().filter_map(|id| registry.get(id)) {
        let spec = adapter.spec();
        // D-40: how its sessions run, under the terms, the same way.
        if let Some(note) = adapter.driven().and_then(|driven| driven.terms_note()) {
            let entry = preview
                .split("\n  {\n")
                .find(|entry| entry.contains(&format!("id: \"{}\"", spec.id)))
                .unwrap_or_else(|| panic!("the preview has no {}", spec.id));
            assert!(
                entry.contains(note),
                "the preview's {} entry lacks {note:?}",
                spec.id
            );
            assert!(
                register.contains(note),
                "the register doesn't record {note:?}"
            );
        }
        let terms = spec
            .terms
            .unwrap_or_else(|| panic!("{} names no terms", spec.id));
        assert!(terms.url.starts_with("https://"), "{}", terms.url);
        // The preview shows what the app shows, in the tool's own entry.
        let entry = preview
            .split("\n  {\n")
            .find(|entry| entry.contains(&format!("id: \"{}\"", spec.id)))
            .unwrap_or_else(|| panic!("the preview has no {}", spec.id));
        for text in [&terms.name, &terms.url, &terms.accounts, &terms.checked] {
            assert!(
                entry.contains(text.as_str()),
                "the preview's {} entry doesn't carry {text:?}",
                spec.id
            );
        }
        // The line is research, recorded word for word with its source.
        assert!(
            register.contains(&terms.accounts),
            "the register doesn't record {}'s line word for word",
            spec.id
        );
        assert!(
            register.contains(host(&terms.url)),
            "the register doesn't record {}",
            terms.url
        );
    }
}

// ---------------------------------------------------------------------
// AJ-E2101 (D-37): no process's environment is read

/// What would read another process's environment: sysinfo's environment
/// read, and the refreshes that bring it along.
const ENVIRONMENT_READS: [&str; 5] = [
    "with_environ(",
    ".environ()",
    "ProcessRefreshKind::everything(",
    "System::new_all(",
    "KERN_PROCARGS2",
];

/// The Claude app's sessions carry a sign-in token in their environment:
/// no shipped code of any crate asks for a process's environment. Which
/// profile and app a session runs in come from its own files, its parent
/// chain and its arguments.
#[test]
fn no_process_environment_is_ever_read() {
    let mut found = Vec::new();
    for crate_name in workspace_crates() {
        for (path, text) in shipped(&crate_name) {
            let code = code_only(&text);
            for read in ENVIRONMENT_READS {
                if code.contains(read) {
                    found.push(format!("{}: {read}", path.display()));
                }
            }
        }
    }
    assert!(found.is_empty(), "environment reads: {found:#?}");
}

/// The guardrail sees a read in code, and not in a comment or a string.
#[test]
fn the_environment_guardrail_sees_code_not_words() {
    let code =
        code_only("// never .environ()\nlet a = \"with_environ(\";\nlet b = process.environ();\n");
    assert!(code.contains(".environ()"));
    assert!(!code.contains("with_environ("));
}
