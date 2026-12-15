use crate::{
    avatar::Avatar,
    frame::{Encoder, Format, monotonic_us},
};
use axum::{
    Router,
    extract::{
        Query, State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::{Html, IntoResponse},
    routing::get,
};
use serde::Deserialize;
use serde_json::json;
pub use shigusa_core::session::{Session, size};
use std::{
    collections::VecDeque,
    net::{SocketAddr, UdpSocket},
    path::PathBuf,
    sync::{Arc, Mutex, RwLock},
    thread,
    time::{Duration, Instant},
};
use tokio::sync::mpsc;

pub(crate) type Cast = Arc<RwLock<Vec<Avatar>>>;
pub fn pace(deadline: &mut Instant, fps: usize, spin: bool) {
    *deadline += Duration::from_secs_f64(1. / fps as f64);
    let now = Instant::now();
    if *deadline < now {
        *deadline = now
    } else if spin {
        while Instant::now() < *deadline {
            std::hint::spin_loop()
        }
    } else {
        thread::sleep(*deadline - now)
    }
}
#[cfg(target_os = "linux")]
fn cpu() -> Option<f64> {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: valid writable timespec supplied to the process clock.
    (unsafe { libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, &mut t) } == 0)
        .then_some(t.tv_sec as f64 + t.tv_nsec as f64 * 1e-9)
}
#[cfg(not(target_os = "linux"))]
fn cpu() -> Option<f64> {
    None
}

// Only the renderer writes and only the socket consumes. Control snapshots
// get independent slots so a full video queue cannot displace them.
#[derive(Default)]
struct Pending {
    hello: Option<Message>,
    walk: Option<Message>,
    stats: Option<Message>,
    frames: VecDeque<Vec<u8>>,
}

impl Pending {
    fn push(&mut self, hello: Option<Message>, walk: Option<Message>, frame: Vec<u8>) -> u64 {
        let mut dropped = 0;
        if let Some(hello) = hello {
            // Never send a previous character's frame after the new hello.
            dropped = self.frames.len() as u64;
            self.frames.clear();
            self.hello = Some(hello);
            self.walk = None;
        }
        if walk.is_some() {
            self.walk = walk;
        }
        if self.frames.len() == 2 {
            self.frames.pop_front();
            dropped += 1;
        }
        self.frames.push_back(frame);
        dropped
    }

    fn pop(&mut self) -> Option<Message> {
        self.hello
            .take()
            .or_else(|| self.walk.take())
            .or_else(|| self.stats.take())
            .or_else(|| self.frames.pop_front().map(Message::Binary))
    }
}

async fn next_message(pending: &Mutex<Pending>, wake: &mut mpsc::Receiver<()>) -> Option<Message> {
    loop {
        if let Some(msg) = pending.lock().unwrap().pop() {
            return Some(msg);
        }
        wake.recv().await?;
    }
}

fn stream(
    cast: Cast,
    format: Format,
    mut rx: mpsc::Receiver<String>,
    pending: Arc<Mutex<Pending>>,
    wake: mpsc::Sender<()>,
) -> anyhow::Result<()> {
    let mut encoder = Encoder::new()?;
    let mut session = Session::new(&cast.read().unwrap()[0]);
    session.format = format;
    let mut announced = 0;
    let mut last_walk = "stop";
    let mut deadline = Instant::now();
    let (mut prev, mut start, mut usage) = (deadline, deadline, cpu());
    let (mut n, mut dropped, mut sums) = (0., 0u64, [0.; 4]);
    while !wake.is_closed() {
        let cast = cast.read().unwrap();
        let mut announce = announced != cast.len();
        for _ in 0..rx.len() {
            let Ok(text) = rx.try_recv() else { break };
            match session.apply(&text, &cast) {
                Some(change) => announce |= change,
                None => eprintln!("ignored invalid control"),
            }
        }
        let hello = announce.then(|| {
            Message::Text(
                session
                    .hello(
                        &cast,
                        thread::available_parallelism().map_or(1, usize::from),
                    )
                    .to_string(),
            )
        });
        let a = &cast[session.index];
        let s = session.settings;
        let now = Instant::now();
        let timestamp_us = monotonic_us()?;
        let poses = session.step(&cast, (now - prev).as_secs_f64());
        let action = session.animator.walk.action();
        let walk = (last_walk != action || (announce && announced != 0)).then(|| {
            Message::Text(json!({"type":"walk","action":action,"character":a.id}).to_string())
        });
        announced = cast.len();
        last_walk = action;
        prev = now;
        let t1 = Instant::now();
        let rgba = session.render(&cast, &poses);
        drop(cast);
        let t2 = Instant::now();
        let frame = encoder.encode(
            &rgba,
            s.width,
            s.height,
            session.format,
            session.jpeg_quality,
            timestamp_us,
        )?;
        let t3 = Instant::now();
        for (sum, time) in sums.iter_mut().zip([t1 - now, t2 - t1, t3 - t2]) {
            *sum += time.as_secs_f64() * 1000.
        }
        sums[3] += frame.len() as f64;
        n += 1.;
        let mut queue = pending.lock().unwrap();
        dropped += queue.push(hello, walk, frame);
        let elapsed = (t3 - start).as_secs_f64();
        if elapsed >= 1. && queue.stats.is_none() {
            let next = cpu();
            let percent = usage.zip(next).map(|(a, b)| (b - a) * 100. / elapsed);
            let stats = json!({
                "type": "stats", "fps": n / elapsed, "dropped": dropped,
                "deformMs": sums[0] / n, "rasterMs": sums[1] / n,
                "encodeMs": sums[2] / n, "format": session.format, "jpegQuality": session.jpeg_quality,
                "bytesPerFrame": sums[3] / n, "processCpuPercent": percent,
                "width": s.width, "height": s.height
            });
            queue.stats = Some(Message::Text(stats.to_string()));
            start = t3;
            usage = next;
            n = 0.;
            sums.fill(0.);
            dropped = 0;
        }
        drop(queue);
        // A wakeup already in the channel covers all pending messages.
        let _ = wake.try_send(());
        pace(&mut deadline, session.fps, false);
    }
    Ok(())
}
async fn socket(mut ws: WebSocket, cast: Cast, format: Format) {
    let (controls, rx) = mpsc::channel(256);
    let pending = Arc::new(Mutex::new(Pending::default()));
    let outgoing = pending.clone();
    let (wake, mut notifications) = mpsc::channel(1);
    if thread::Builder::new()
        .name("shigusa-render".into())
        .spawn(move || {
            if let Err(err) = stream(cast, format, rx, outgoing, wake) {
                eprintln!("stream failed: {err}");
            }
        })
        .is_err()
    {
        return;
    }
    loop {
        tokio::select! {
            packet = next_message(&pending, &mut notifications) => {
                let Some(msg) = packet else { break };
                if ws.send(msg).await.is_err() { break }
            },
            packet = ws.recv() => match packet {
                Some(Ok(Message::Text(t))) => if controls.send(t).await.is_err() { break },
                None | Some(Err(_)) | Some(Ok(Message::Close(_))) => break,
                _ => {}
            }
        }
    }
}
#[derive(Deserialize)]
struct StreamQuery {
    format: Option<Format>,
}

async fn upgrade(
    ws: WebSocketUpgrade,
    State(cast): State<Cast>,
    Query(query): Query<StreamQuery>,
) -> impl IntoResponse {
    // A raw consumer must be able to use the very first binary message.
    ws.on_upgrade(move |ws| socket(ws, cast, query.format.unwrap_or(Format::Jpeg)))
}
fn viewer_addresses(bound: SocketAddr) -> Vec<SocketAddr> {
    if !bound.ip().is_unspecified() {
        return vec![bound];
    }
    let mut local = bound;
    local.set_ip(if bound.is_ipv4() {
        std::net::Ipv4Addr::LOCALHOST.into()
    } else {
        std::net::Ipv6Addr::LOCALHOST.into()
    });
    let mut addresses = vec![local];
    // Let the OS select the source address for the default route. No data is sent.
    let route = if bound.is_ipv4() {
        "192.0.2.1:9"
    } else {
        "[2001:db8::1]:9"
    };
    if let Ok(mut addr) = UdpSocket::bind(SocketAddr::new(bound.ip(), 0)).and_then(|s| {
        s.connect(route)?;
        s.local_addr()
    }) && !addr.ip().is_loopback()
        && !addr.ip().is_unspecified()
    {
        addr.set_port(bound.port());
        addresses.push(addr);
    }
    addresses
}

fn javascript(script: &'static str) -> impl axum::response::IntoResponse {
    ([("content-type", "text/javascript")], script)
}

// Ship the viewer offline, including language switching in standalone builds.
macro_rules! viewer_i18n {
    ($($locale:literal),+ $(,)?) => {
        concat!(
            "const translations = {",
            $(stringify!($locale), ":", include_str!(concat!("../static/locales/", $locale, ".json")), ",",)+
            "};\n",
            include_str!("../static/i18n.js")
        )
    };
}

pub async fn serve(
    cast: Vec<Avatar>,
    addr: SocketAddr,
    assets: PathBuf,
    root: PathBuf,
) -> anyhow::Result<()> {
    let cast = Arc::new(RwLock::new(cast));
    let app = Router::new()
        .route("/ws", get(upgrade))
        .route(
            "/i18n.js",
            get(|| async {
                javascript(viewer_i18n!(
                    "en", "ja", "zh-Hans", "zh-Hant", "ko", "es", "pt-BR", "fr", "de", "it", "ru",
                    "ar", "hi", "id", "ms", "bn"
                ))
            }),
        )
        .route(
            "/player.js",
            get(|| async { javascript(include_str!("../static/player.js")) }),
        )
        .route(
            "/panes.js",
            get(|| async { javascript(include_str!("../static/panes.js")) }),
        )
        .route(
            "/transfer.js",
            get(|| async { javascript(include_str!("../static/transfer.js")) }),
        )
        .route(
            "/generation.css",
            get(|| async {
                (
                    [("content-type", "text/css")],
                    include_str!("../static/generation.css"),
                )
            }),
        )
        .route(
            "/generation.js",
            get(|| async { javascript(include_str!("../static/generation.js")) }),
        )
        .route(
            "/quality.js",
            get(|| async { javascript(include_str!("../static/quality.js")) }),
        )
        .fallback(|| async { Html(include_str!("../static/index.html")) })
        .with_state(cast.clone())
        .merge(crate::generation::routes(cast, assets, root));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    for address in viewer_addresses(listener.local_addr()?) {
        eprintln!("http://{address}/");
    }
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slow_socket_keeps_recent_frames_and_control_messages() {
        let mut queue = Pending::default();
        let hello = Message::Text("hello".into());
        let walk = Message::Text("walk".into());
        let stats = Message::Text("stats".into());
        assert_eq!(queue.push(Some(hello.clone()), None, vec![100]), 0);
        assert_eq!(queue.push(None, Some(walk.clone()), vec![101]), 0);
        queue.stats = Some(stats.clone());
        assert_eq!(queue.push(None, None, vec![102]), 1);
        for msg in [
            hello,
            walk,
            stats,
            Message::Binary(vec![101]),
            Message::Binary(vec![102]),
        ] {
            assert_eq!(queue.pop(), Some(msg));
        }
        assert_eq!(queue.pop(), None);
    }

    #[tokio::test]
    async fn character_change_discards_pending_images_before_hello() {
        let queue = Mutex::new(Pending::default());
        let (wake, mut notifications) = mpsc::channel(1);
        let hello = Message::Text("new character".into());
        {
            let mut pending = queue.lock().unwrap();
            pending.push(None, Some(Message::Text("old walk".into())), vec![1]);
            wake.try_send(()).unwrap();
            pending.push(None, None, vec![2]);
            assert_eq!(pending.push(Some(hello.clone()), None, vec![3]), 2);
        }
        drop(wake);
        assert_eq!(next_message(&queue, &mut notifications).await, Some(hello));
        assert_eq!(
            next_message(&queue, &mut notifications).await,
            Some(Message::Binary(vec![3]))
        );
        assert_eq!(next_message(&queue, &mut notifications).await, None);
    }
}
