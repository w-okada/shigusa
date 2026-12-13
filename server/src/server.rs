use crate::{
    animator::*,
    avatar::Avatar,
    deform::deform,
    frame::{DEFAULT_QUALITY, Encoder, Format, monotonic_us},
    params::*,
    raster::*,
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
use serde_json::{Value, json};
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
pub fn size(n: usize) -> usize {
    n.clamp(64, 2048) & !1
}
pub struct Session {
    pub index: usize,
    pub settings: Settings,
    pub animator: Animator,
    pub visible: Vec<bool>,
    pub fps: usize,
    pub format: Format,
    pub jpeg_quality: u8,
}
impl Session {
    pub fn new(a: &Avatar) -> Self {
        Self {
            index: 0,
            settings: Settings {
                view: View::for_avatar(a),
                ..Settings::default()
            },
            animator: Animator::default(),
            visible: a.parts.iter().map(|p| p.visible).collect(),
            fps: 30,
            format: Format::Jpeg,
            jpeg_quality: DEFAULT_QUALITY,
        }
    }
    fn hello(&self, cast: &[Avatar]) -> Message {
        let a = &cast[self.index];
        let s = self.settings;
        let characters: Vec<_> = cast
            .iter()
            .map(|c| json!({"id":c.id,"name":c.name}))
            .collect();
        let parts: Vec<_> = a
            .parts
            .iter()
            .zip(&self.visible)
            .map(|(p, v)| json!({"id":p.id,"visible":v}))
            .collect();
        let config = json!({
            "width": s.width, "height": s.height, "fps": self.fps,
            "threads": s.threads, "simd": s.simd, "maxError": s.error,
            "format": self.format, "jpegQuality": self.jpeg_quality
        });
        let message = json!({
            "type": "hello", "character": a.id, "characters": characters,
            "canvas": [a.canvas.width,a.canvas.height], "params": describe(a.can_walk()),
            "canWalk": a.can_walk(),
            "expressions": EXPRESSIONS.map(|e|e.0), "mouthShapes": MOUTHS.map(|e|e.0),
            "parts": parts, "config": config, "view": s.view,
            "cores": thread::available_parallelism().map_or(1,usize::from)
        });
        Message::Text(message.to_string())
    }
    // Some(true) requests a fresh hello. None rejects malformed messages.
    pub fn apply(&mut self, text: &str, cast: &[Avatar]) -> Option<bool> {
        let v = serde_json::from_str::<Value>(text).ok()?;
        let obj = v.as_object()?;
        let num = |k: &str, default: f64| obj.get(k).map_or(Some(default), Value::as_f64);
        let boolean = |k: &str, default: bool| obj.get(k).map_or(Some(default), Value::as_bool);
        let id = || v["id"].as_str();
        let a = &mut self.animator;
        let s = &mut self.settings;
        match v["type"].as_str()? {
            "config" => {
                let next = Settings {
                    width: size(num("width", s.width as f64)? as usize),
                    height: size(num("height", s.height as f64)? as usize),
                    simd: boolean("simd", s.simd)?,
                    threads: num("threads", s.threads as f64)?.clamp(1., 32.) as usize,
                    error: num("maxError", s.error as f64)?.clamp(0., 4.) as f32,
                    ..*s
                };
                let format = match obj.get("format") {
                    Some(value) => Format::deserialize(value).ok()?,
                    None => self.format,
                };
                let quality = match obj.get("jpegQuality") {
                    Some(value) => value.as_i64()?.clamp(1, 100) as u8,
                    None => self.jpeg_quality,
                };
                self.fps = num("fps", self.fps as f64)?.clamp(1., 120.) as usize;
                self.format = format;
                self.jpeg_quality = quality;
                *s = next;
            }
            "view" => {
                s.view = View {
                    zoom: num("zoom", s.view.zoom)?.clamp(0.2, 4.),
                    pan_x: num("panX", s.view.pan_x)?.clamp(-2., 2.),
                    pan_y: num("panY", s.view.pan_y)?.clamp(-2., 2.),
                }
            }
            "pointer" => {
                a.pointer = [
                    v["x"].as_f64()?.clamp(-1., 1.),
                    v["y"].as_f64()?.clamp(-1., 1.),
                ]
            }
            "mode" => {
                a.mode = match v["value"].as_str()? {
                    "demo" => Mode::Demo,
                    "manual" => Mode::Manual,
                    "pointer" => Mode::Pointer,
                    _ => return None,
                }
            }
            "expression" => a.preset(id()?, false)?,
            "mouthShape" => a.preset(id()?, true)?,
            "param" => {
                if index(id()?)? >= LEG_L && !cast[self.index].can_walk() {
                    return None;
                }
                a.set(id()?, v["value"].as_f64()?)?
            }
            "walk" if cast[self.index].can_walk() => {
                let action = match obj.get("action") {
                    Some(value) => Some(value.as_str()?),
                    None if obj.contains_key("speed") || obj.contains_key("softness") => None,
                    _ => return None,
                };
                let optional = |key: &str| match obj.get(key) {
                    Some(value) => value.as_f64().map(Some),
                    None => Some(None),
                };
                a.walk
                    .configure(action, optional("speed")?, optional("softness")?)?;
                if action == Some("reset") {
                    a.manual[LEG_L..].fill(0.);
                }
            }
            "reset" => a.reset(),
            "character" => {
                let name = id()?;
                self.index = cast.iter().position(|c| c.id == name)?;
                let avatar = &cast[self.index];
                self.visible = avatar.parts.iter().map(|p| p.visible).collect();
                s.view = View::for_avatar(avatar);
                a.springs = Springs::default();
                a.walk = crate::walk::Walk::default();
                a.manual[LEG_L..].fill(0.);
                return Some(true);
            }
            "part" => {
                let name = id()?;
                let i = cast[self.index].parts.iter().position(|p| p.id == name)?;
                self.visible[i] = v["visible"].as_bool()?;
            }
            "motion" => {
                (a.auto_blink, a.breath, a.sway) = (
                    boolean("autoBlink", a.auto_blink)?,
                    boolean("breath", a.breath)?,
                    boolean("sway", a.sway)?,
                )
            }
            _ => return None,
        }
        Some(false)
    }
}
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
    let mut session = Session {
        format,
        ..Session::new(&cast.read().unwrap()[0])
    };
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
        let hello = announce.then(|| session.hello(&cast));
        let a = &cast[session.index];
        let s = session.settings;
        let now = Instant::now();
        let timestamp_us = monotonic_us()?;
        let params = session.animator.step((now - prev).as_secs_f64());
        let action = session.animator.walk.action();
        let walk = (last_walk != action || (announce && announced != 0)).then(|| {
            Message::Text(json!({"type":"walk","action":action,"character":a.id}).to_string())
        });
        announced = cast.len();
        last_walk = action;
        prev = now;
        let poses = deform(a, &params);
        let t1 = Instant::now();
        let rgba = render(a, &poses, &session.visible, s);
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
            get(|| async {
                (
                    [("content-type", "text/javascript")],
                    include_str!("../static/generation.js"),
                )
            }),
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
