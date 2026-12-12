//! Two conductors, each in an open space and a gated space.
//!
//! The open space uses the conductor's local rendezvous, with no auth. The
//! gated space points bootstrap and relay at a local `kitsune2_bootstrap_srv`
//! whose auth hook allowlists that relay. A TCP front in front of the server
//! counts `PUT /relay/keepalive`. Kitsune sends that only after the hook has
//! accepted the relay credential, so a bootstrap accept is not enough.
//!
//! The conductor and the bootstrap server both park blocking HTTP on the
//! runtime, so these tests need a multi-thread scheduler.

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use base64::Engine;
use hdk::prelude::ExternIO;
use holochain::sweettest::*;
use holochain_conductor_api::conductor::SpaceNetworkOverride;
use holochain_types::prelude::*;
use holochain_wasm_test_utils::TestWasm;
use kitsune2_bootstrap_srv::{AuthConfig, BootstrapSrv, Config as BootstrapConfig};
use serde::{Deserialize, Serialize};

const OPEN_TIMEOUT: Duration = Duration::from_secs(60);
const KEEPALIVE_TIMEOUT: Duration = Duration::from_secs(30);
const REJECT_TIMEOUT: Duration = Duration::from_secs(60);

const AUTH_MATERIAL: &[u8] = b"gated-relay-auth-material";
const WRONG_RELAY_MATERIAL: &[u8] = b"wrong-relay-credential";
const KEEPALIVE_NEEDLE: &[u8] = b"PUT /relay/keepalive";

#[derive(Serialize, Deserialize, Debug)]
struct SignalMessage {
    value: String,
}

/// Relay credential carried by the gated space override.
enum RelayCredential {
    /// Unset, so the conductor copies the bootstrap login onto that relay.
    BootstrapLogin,
    /// A credential the hook rejects. Bootstrap auth stays the valid login.
    Rejected,
}

struct AuthHook {
    url: String,
    accepted: Arc<AtomicUsize>,
    rejected: Arc<AtomicUsize>,
    last_other: Arc<Mutex<Vec<u8>>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl AuthHook {
    fn spawn() -> Self {
        let accepted = Arc::new(AtomicUsize::new(0));
        let rejected = Arc::new(AtomicUsize::new(0));
        let last_other = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let listener = TcpListener::bind("127.0.0.1:0").expect("auth hook bind");
        let url = format!("http://{}", listener.local_addr().expect("auth hook addr"));
        listener
            .set_nonblocking(true)
            .expect("auth hook nonblocking");

        let accepted_task = Arc::clone(&accepted);
        let rejected_task = Arc::clone(&rejected);
        let last_other_task = Arc::clone(&last_other);
        let stop_task = Arc::clone(&stop);
        let thread = std::thread::spawn(move || {
            while !stop_task.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((sock, _)) => {
                        handle_auth_conn(sock, &accepted_task, &rejected_task, &last_other_task);
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    Err(_) => break,
                }
            }
        });

        Self {
            url,
            accepted,
            rejected,
            last_other,
            stop,
            thread: Some(thread),
        }
    }

    fn accepted(&self) -> usize {
        self.accepted.load(Ordering::SeqCst)
    }

    fn rejected(&self) -> usize {
        self.rejected.load(Ordering::SeqCst)
    }

    async fn wait_for_rejection(&self, bound: Duration) -> bool {
        let deadline = Instant::now() + bound;
        loop {
            if self.rejected() > 0 {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
}

impl Drop for AuthHook {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn handle_auth_conn(
    mut sock: TcpStream,
    accepted: &AtomicUsize,
    rejected: &AtomicUsize,
    last_other: &Mutex<Vec<u8>>,
) {
    sock.set_read_timeout(Some(Duration::from_secs(5))).ok();
    let mut buf = Vec::new();
    let mut tmp = [0u8; 2048];
    let body = loop {
        if buf.len() > 65_536 {
            return;
        }
        match sock.read(&mut tmp) {
            Ok(0) => return,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
            Err(_) => return,
        }
        let Some(header_end) = buf.windows(4).position(|window| window == b"\r\n\r\n") else {
            continue;
        };
        let headers = String::from_utf8_lossy(&buf[..header_end]);
        let Some(len) = content_length(&headers) else {
            return;
        };
        let body_start = header_end + 4;
        if buf.len() < body_start + len {
            continue;
        }
        break buf[body_start..body_start + len].to_vec();
    };

    if body.as_slice() == AUTH_MATERIAL {
        let n = accepted.fetch_add(1, Ordering::SeqCst) + 1;
        let json = format!(r#"{{"authToken":"test-auth-token-{n}"}}"#);
        write_http(&mut sock, "200 OK", &json);
    } else if body.as_slice() == WRONG_RELAY_MATERIAL {
        rejected.fetch_add(1, Ordering::SeqCst);
        write_http(&mut sock, "401 Unauthorized", "Unauthorized");
    } else {
        *last_other.lock().expect("auth hook lock") = body;
        write_http(&mut sock, "401 Unauthorized", "Unauthorized");
    }
}

fn content_length(headers: &str) -> Option<usize> {
    headers.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("content-length")
            .then(|| value.trim().parse().ok())
            .flatten()
    })
}

fn write_http(sock: &mut TcpStream, status: &str, body: &str) {
    let bytes = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = sock.write_all(bytes.as_bytes());
    let _ = sock.flush();
}

/// Counts `PUT /relay/keepalive` while proxying to the gated server.
struct RelayFront {
    url: String,
    keepalives: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl RelayFront {
    fn spawn(upstream: SocketAddr) -> Self {
        let upstream = localhost_if_unspecified(upstream);
        let keepalives = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let listener = TcpListener::bind("127.0.0.1:0").expect("relay front bind");
        let url = format!(
            "http://{}",
            listener.local_addr().expect("relay front addr")
        );
        listener
            .set_nonblocking(true)
            .expect("relay front nonblocking");

        let keepalives_task = Arc::clone(&keepalives);
        let stop_task = Arc::clone(&stop);
        let thread = std::thread::spawn(move || {
            while !stop_task.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((sock, _)) => spawn_proxy(sock, upstream, Arc::clone(&keepalives_task)),
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    Err(_) => break,
                }
            }
        });

        Self {
            url,
            keepalives,
            stop,
            thread: Some(thread),
        }
    }

    fn keepalives(&self) -> usize {
        self.keepalives.load(Ordering::SeqCst)
    }
}

impl Drop for RelayFront {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn localhost_if_unspecified(addr: SocketAddr) -> SocketAddr {
    match addr.ip() {
        IpAddr::V4(ip) if ip.is_unspecified() => {
            SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), addr.port())
        }
        IpAddr::V6(ip) if ip.is_unspecified() => {
            SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), addr.port())
        }
        _ => addr,
    }
}

fn spawn_proxy(client: TcpStream, upstream: SocketAddr, keepalives: Arc<AtomicUsize>) {
    std::thread::spawn(move || {
        let Ok(server) = TcpStream::connect(upstream) else {
            return;
        };
        let Ok(client_read) = client.try_clone() else {
            return;
        };
        let Ok(server_read) = server.try_clone() else {
            return;
        };
        let _ = client.set_nodelay(true);
        let _ = server.set_nodelay(true);
        std::thread::spawn(move || {
            copy_counting(client_read, server, &keepalives);
        });
        copy_bytes(server_read, client);
    });
}

fn copy_counting(mut from: TcpStream, mut to: TcpStream, keepalives: &AtomicUsize) {
    let mut buf = [0u8; 4096];
    let mut pending = Vec::new();
    loop {
        match from.read(&mut buf) {
            Ok(0) => {
                let _ = to.shutdown(std::net::Shutdown::Write);
                break;
            }
            Ok(n) => {
                count_keepalives(&mut pending, &buf[..n], keepalives);
                if to.write_all(&buf[..n]).is_err() {
                    break;
                }
                let _ = to.flush();
            }
            Err(_) => break,
        }
    }
}

fn copy_bytes(mut from: TcpStream, mut to: TcpStream) {
    let mut buf = [0u8; 4096];
    loop {
        match from.read(&mut buf) {
            Ok(0) => {
                let _ = to.shutdown(std::net::Shutdown::Write);
                break;
            }
            Ok(n) => {
                if to.write_all(&buf[..n]).is_err() {
                    break;
                }
                let _ = to.flush();
            }
            Err(_) => break,
        }
    }
}

/// Count `PUT /relay/keepalive` across chunk boundaries.
fn count_keepalives(pending: &mut Vec<u8>, chunk: &[u8], keepalives: &AtomicUsize) {
    pending.extend_from_slice(chunk);
    while pending.len() >= KEEPALIVE_NEEDLE.len() {
        let Some(pos) = pending
            .windows(KEEPALIVE_NEEDLE.len())
            .position(|window| window == KEEPALIVE_NEEDLE)
        else {
            break;
        };
        keepalives.fetch_add(1, Ordering::SeqCst);
        pending.drain(..pos + KEEPALIVE_NEEDLE.len());
    }
    let keep = KEEPALIVE_NEEDLE.len().saturating_sub(1);
    if pending.len() > keep {
        pending.drain(..pending.len() - keep);
    }
}

struct GatedNet {
    hook: AuthHook,
    front: RelayFront,
    _server: BootstrapSrv,
    base_url: String,
    auth_b64: String,
    wrong_relay_b64: String,
}

struct ConductorPair {
    a: SweetConductor,
    b: SweetConductor,
    open_a: SweetCell,
    open_b: SweetCell,
    gated_a: SweetCell,
    gated_b: SweetCell,
    gated: GatedNet,
}

async fn spawn_gated_net() -> GatedNet {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let auth_b64 = base64::engine::general_purpose::STANDARD.encode(AUTH_MATERIAL);
    let wrong_relay_b64 = base64::engine::general_purpose::STANDARD.encode(WRONG_RELAY_MATERIAL);
    let hook = AuthHook::spawn();
    let hook_url = hook.url.clone();
    // BootstrapSrv::new builds its own runtime and must not run on the test runtime.
    let server = tokio::task::spawn_blocking(move || {
        BootstrapSrv::new(BootstrapConfig {
            auth: AuthConfig {
                authentication_hook_server: Some(hook_url),
                ..AuthConfig::default()
            },
            ..BootstrapConfig::testing()
        })
    })
    .await
    .expect("gated bootstrap thread")
    .expect("gated bootstrap server");
    let addr = *server.listen_addrs().first().expect("gated listen addr");
    let front = RelayFront::spawn(addr);
    let base_url = front.url.clone();
    GatedNet {
        hook,
        front,
        _server: server,
        base_url,
        auth_b64,
        wrong_relay_b64,
    }
}

async fn bring_up(relay_credential: RelayCredential) -> ConductorPair {
    let gated = spawn_gated_net().await;
    let open = SweetLocalRendezvous::new().await;

    let (open_dna, _, _) = SweetDnaFile::unique_from_test_wasms(vec![TestWasm::EmitSignal]).await;
    let (gated_dna, _, _) = SweetDnaFile::unique_from_test_wasms(vec![TestWasm::EmitSignal]).await;
    assert_ne!(open_dna.dna_hash(), gated_dna.dna_hash());

    let mut config = SweetConductorConfig::rendezvous(true);
    let space_key = holo_hash::DnaHashB64::from(gated_dna.dna_hash().clone()).to_string();
    let base64_relay_auth_material = match relay_credential {
        // Unset on purpose: the conductor copies the bootstrap login only
        // because this relay URL is the one configured next to it.
        RelayCredential::BootstrapLogin => None,
        // None would take that fallback and present the valid login.
        RelayCredential::Rejected => Some(gated.wrong_relay_b64.clone()),
    };
    config.network.space_overrides.insert(
        space_key,
        SpaceNetworkOverride {
            bootstrap_url: Some(url2::url2!("{}", gated.base_url)),
            relay_url: Some(url2::url2!("{}", gated.base_url)),
            base64_auth_material: Some(gated.auth_b64.clone()),
            base64_relay_auth_material,
        },
    );

    let mut a = SweetConductor::from_config_rendezvous(config.clone(), Arc::clone(&open)).await;
    let mut b = SweetConductor::from_config_rendezvous(config, open).await;

    let (open_a,) = a
        .setup_app("open", std::slice::from_ref(&open_dna))
        .await
        .unwrap()
        .into_tuple();
    let (gated_a,) = a
        .setup_app("gated", std::slice::from_ref(&gated_dna))
        .await
        .unwrap()
        .into_tuple();
    let (open_b,) = b
        .setup_app("open", std::slice::from_ref(&open_dna))
        .await
        .unwrap()
        .into_tuple();
    let (gated_b,) = b
        .setup_app("gated", std::slice::from_ref(&gated_dna))
        .await
        .unwrap()
        .into_tuple();

    ConductorPair {
        a,
        b,
        open_a,
        open_b,
        gated_a,
        gated_b,
        gated,
    }
}

async fn wait_for_keepalive(gated: &GatedNet) {
    let deadline = Instant::now() + KEEPALIVE_TIMEOUT;
    loop {
        if gated.front.keepalives() > 0 {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "gated relay got no keepalive within {KEEPALIVE_TIMEOUT:?}; hook accepted {} rejected {} last other {:?}",
            gated.hook.accepted(),
            gated.hook.rejected(),
            gated.hook.last_other.lock().expect("hook lock")
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

async fn open_space_reaches_peer(pair: &ConductorPair) {
    pair.a
        .wait_for_peer_visible(
            [pair.open_b.agent_pubkey().clone()],
            Some(pair.open_a.cell_id().clone()),
            OPEN_TIMEOUT,
        )
        .await
        .expect("open space did not see its peer");

    let mut rx = pair.b.subscribe_to_app_signals("open".to_string());
    let deadline = Instant::now() + OPEN_TIMEOUT;
    loop {
        let _: () = pair
            .a
            .call(
                &pair.open_a.zome(TestWasm::EmitSignal),
                "signal_others",
                RemoteSignal {
                    agents: vec![pair.open_b.agent_pubkey().clone()],
                    signal: ExternIO::encode(SignalMessage {
                        value: "open-hello".to_string(),
                    })
                    .unwrap(),
                },
            )
            .await;
        let remaining = deadline.saturating_duration_since(Instant::now());
        assert!(
            !remaining.is_zero(),
            "open space sent no signal within {OPEN_TIMEOUT:?}"
        );
        match tokio::time::timeout(Duration::from_secs(2).min(remaining), rx.recv()).await {
            Ok(Ok(Signal::App { signal, .. })) => {
                let message: SignalMessage = signal.into_inner().decode().unwrap();
                if message.value == "open-hello" {
                    return;
                }
            }
            Ok(Ok(_)) => {}
            Ok(Err(err)) => panic!("open signal channel closed: {err}"),
            Err(_) => {}
        }
    }
}

/// The gated relay receives the bootstrap login, and the open space on the
/// same conductor still reaches its peer.
///
/// Relay auth is left unset so the conductor copies `base64_auth_material`
/// onto that relay. Removing the copy onto `auth_material_relay_base64`
/// leaves the keepalive count at zero.
#[tokio::test(flavor = "multi_thread")]
async fn per_space_gated_relay_accepts_credential_and_open_space_works() {
    holochain_trace::test_run();
    let pair = bring_up(RelayCredential::BootstrapLogin).await;
    wait_for_keepalive(&pair.gated).await;
    assert!(
        pair.gated.hook.accepted() > 0,
        "gated auth hook never accepted the bootstrap login"
    );
    open_space_reaches_peer(&pair).await;
}

/// A wrong relay credential is rejected. Bootstrap auth on the same hook
/// stays valid, so the gated peer is still discovered, and the relay
/// receives no keepalive.
#[tokio::test(flavor = "multi_thread")]
async fn per_space_gated_relay_rejects_wrong_credential() {
    holochain_trace::test_run();
    let pair = bring_up(RelayCredential::Rejected).await;

    let (visible, rejected) = tokio::join!(
        pair.a.wait_for_peer_visible(
            [pair.gated_b.agent_pubkey().clone()],
            Some(pair.gated_a.cell_id().clone()),
            REJECT_TIMEOUT,
        ),
        pair.gated.hook.wait_for_rejection(REJECT_TIMEOUT),
    );
    visible.unwrap_or_else(|err| {
        panic!(
            "bootstrap auth did not make the gated peer visible ({err}); accepted {} rejected {}",
            pair.gated.hook.accepted(),
            pair.gated.hook.rejected()
        )
    });
    assert!(
        rejected,
        "relay credential was not rejected within {REJECT_TIMEOUT:?}; accepted {} rejected {} last other {:?}",
        pair.gated.hook.accepted(),
        pair.gated.hook.rejected(),
        pair.gated.hook.last_other.lock().expect("hook lock")
    );
    assert!(
        pair.gated.hook.accepted() > 0,
        "bootstrap login was never accepted"
    );
    assert_eq!(
        pair.gated.front.keepalives(),
        0,
        "gated relay accepted a keepalive after rejecting the credential"
    );
}

#[test]
fn relay_front_counts_keepalive_split_across_reads() {
    let count = AtomicUsize::new(0);
    let mut pending = Vec::new();
    count_keepalives(&mut pending, b"PUT /relay/keep", &count);
    assert_eq!(count.load(Ordering::SeqCst), 0);
    count_keepalives(&mut pending, b"alive HTTP/1.1\r\n", &count);
    assert_eq!(count.load(Ordering::SeqCst), 1);
    count_keepalives(
        &mut pending,
        b"PUT /bootstrap/x PUT /relay/keepalive\r\n",
        &count,
    );
    assert_eq!(count.load(Ordering::SeqCst), 2);
}
