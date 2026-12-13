use crate::{
    animator::*,
    avatar::Avatar,
    deform::deform,
    frame::{DEFAULT_QUALITY, Encoder, Format},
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
    net::{SocketAddr, UdpSocket},
    path::PathBuf,
    sync::{Arc, RwLock},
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
                let format = match (obj.get("format"), obj.get("compression")) {
                    (None, None) => self.format,
                    (Some(value), None) => Format::deserialize(value).ok()?,
                    // Keep the old uncompressed client request working.
                    (None, Some(value)) if value == "none" || value == "raw" => Format::I420,
                    _ => return None,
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
fn stream(
    cast: Cast,
    format: Format,
    mut rx: mpsc::Receiver<String>,
    tx: mpsc::Sender<Message>,
) -> turbojpeg::Result<()> {
    let mut encoder = Encoder::new()?;
    let mut session = Session {
        format,
        ..Session::new(&cast.read().unwrap()[0])
    };
    let mut announced = 0;
    let mut hello = true;
    let mut last_walk = "stop";
    let mut deadline = Instant::now();
    let (mut prev, mut start, mut usage) = (deadline, deadline, cpu());
    let (mut n, mut dropped, mut sums) = (0., 0u64, [0.; 4]);
    while !tx.is_closed() {
        let cast = cast.read().unwrap();
        hello |= announced != cast.len();
        for _ in 0..rx.len() {
            let Ok(text) = rx.try_recv() else { break };
            match session.apply(&text, &cast) {
                Some(change) => hello |= change,
                None => eprintln!("ignored invalid control"),
            }
        }
        if hello {
            // Retry metadata before sending any frames for this character.
            hello = tx.try_send(session.hello(&cast)).is_err();
            announced = cast.len();
        }
        let a = &cast[session.index];
        let s = session.settings;
        let now = Instant::now();
        let params = session.animator.step((now - prev).as_secs_f64());
        let action = session.animator.walk.action();
        if last_walk != action
            && tx
                .try_send(Message::Text(
                    json!({"type":"walk","action":action,"character":a.id}).to_string(),
                ))
                .is_ok()
        {
            last_walk = action;
        }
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
        )?;
        let t3 = Instant::now();
        for (sum, time) in sums.iter_mut().zip([t1 - now, t2 - t1, t3 - t2]) {
            *sum += time.as_secs_f64() * 1000.
        }
        sums[3] += frame.len() as f64;
        n += 1.;
        if hello || tx.try_send(Message::Binary(frame)).is_err() {
            dropped += 1
        }
        let elapsed = (t3 - start).as_secs_f64();
        if elapsed >= 1. {
            let next = cpu();
            let percent = usage.zip(next).map(|(a, b)| (b - a) * 100. / elapsed);
            let stats = json!({
                "type": "stats", "fps": n / elapsed, "dropped": dropped,
                "deformMs": sums[0] / n, "rasterMs": sums[1] / n,
                "encodeMs": sums[2] / n, "format": session.format, "jpegQuality": session.jpeg_quality,
                "bytesPerFrame": sums[3] / n, "processCpuPercent": percent,
                "width": s.width, "height": s.height
            });
            if tx.try_send(Message::Text(stats.to_string())).is_ok() {
                start = t3;
                usage = next;
                n = 0.;
                sums.fill(0.);
                dropped = 0;
            }
        }
        pace(&mut deadline, session.fps, false);
    }
    Ok(())
}
async fn socket(mut ws: WebSocket, cast: Cast, format: Format) {
    let (controls, rx) = mpsc::channel(256);
    let (tx, mut frames) = mpsc::channel(2);
    if thread::Builder::new()
        .name("shigusa-render".into())
        .spawn(move || {
            if let Err(err) = stream(cast, format, rx, tx) {
                eprintln!("frame encoding failed: {err}");
            }
        })
        .is_err()
    {
        return;
    }
    loop {
        tokio::select! {
            packet = frames.recv() => {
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
