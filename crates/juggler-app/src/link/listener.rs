//! The Fleet listener's port: the one this Mac used last, else the
//! edition's preferred port unless another app holds it on loopback, else
//! any free one.

use std::time::Duration;

use super::preferred_port;

/// Opens the Fleet listener: the port this Mac used last, else the
/// edition's preferred port, else any free one.
pub(super) async fn bind_listener(
    last_port: Option<u16>,
) -> std::io::Result<tokio::net::TcpListener> {
    // Retried briefly: right after Link off the old listener may not be
    // released yet, and falling back to another port would strand peers
    // paired by address.
    if let Some(port) = last_port.filter(|port| *port != 0) {
        for _ in 0..10 {
            if let Ok(listener) = tokio::net::TcpListener::bind(("0.0.0.0", port)).await {
                return Ok(listener);
            }
            // poll: re-binding the last port after Link off; 10 tries, 2 s at most
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }
    let preferred = preferred_port();
    if !held_on_loopback(preferred)
        && let Ok(listener) = tokio::net::TcpListener::bind(("0.0.0.0", preferred)).await
    {
        return Ok(listener);
    }
    tokio::net::TcpListener::bind(("0.0.0.0", 0)).await
}

/// Whether another app already listens on `127.0.0.1:port`. Binding the
/// wildcard address still succeeds then (tokio sets `SO_REUSEADDR`), but
/// this Mac's own connections to that port reach the other app: on
/// 2026-12-03 `ZCode` held `127.0.0.1:47821` and every same-Mac pairing failed
/// its TLS handshake ("transport error"). An exact bind of the loopback
/// address fails only while another socket listens on it; this app's own
/// wildcard listener doesn't stop it.
fn held_on_loopback(port: u16) -> bool {
    matches!(
        std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)),
        Err(error) if error.kind() == std::io::ErrorKind::AddrInUse
    )
}

#[cfg(test)]
mod tests {
    use super::held_on_loopback;

    /// Another app listening on 127.0.0.1:P holds the port; once it stops,
    /// the port is free again.
    #[test]
    fn a_loopback_listener_holds_its_port() {
        let other = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = other.local_addr().unwrap().port();
        assert!(held_on_loopback(port));
        drop(other);
        assert!(!held_on_loopback(port));
    }

    /// This app's own wildcard listener doesn't count as another app's.
    /// macOS only: Linux refuses an exact loopback bind while any wildcard
    /// listener holds the port. `bind_listener` checks before it binds, so
    /// it never meets its own listener there (CI's Linux run, 0.5.5).
    #[cfg(target_os = "macos")]
    #[test]
    fn this_apps_wildcard_listener_doesnt_hold_its_port() {
        let ours = std::net::TcpListener::bind((std::net::Ipv4Addr::UNSPECIFIED, 0)).unwrap();
        let port = ours.local_addr().unwrap().port();
        assert!(!held_on_loopback(port));
    }
}
