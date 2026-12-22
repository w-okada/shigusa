use anyhow::{Context, Result, bail, ensure};
use clap::{Parser, Subcommand};
use shigusa::{
    animator::*,
    avatar::*,
    deform::{deform, deform_classic},
    frame::{DEFAULT_QUALITY, Encoder, Format, monotonic_us},
    params::*,
    raster::*,
    server::*,
};
use std::{
    path::{Path, PathBuf},
    time::Instant,
};

#[derive(Parser)]
#[command(
    version,
    about = "Shigusa — CPU-based 2D avatar animation and streaming"
)]
struct Cli {
    #[arg(long, global = true, default_value = "assets")]
    assets: PathBuf,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    Serve {
        /// IP address to listen on. Use 127.0.0.1 for local access only.
        #[arg(long, default_value = "0.0.0.0")]
        host: std::net::IpAddr,
        #[arg(long, default_value_t = 8090)]
        port: u16,
        /// Project root containing tools/shigusa-gen, work and optional .env.
        #[arg(long)]
        project_root: Option<PathBuf>,
    },
    Bench {
        #[arg(long, default_value = "jpeg")]
        format: Format,
        #[arg(long, default_value_t = DEFAULT_QUALITY, value_parser = clap::value_parser!(u8).range(1..=100))]
        jpeg_quality: u8,
        #[arg(long)]
        character: Option<String>,
        #[arg(long, default_value_t = 300)]
        frames: usize,
        #[arg(long)]
        width: Option<usize>,
        #[arg(long)]
        height: Option<usize>,
        /// Use the framing of a stream instead of the whole canvas.
        #[arg(long, value_parser = ["full", "portrait", "face"])]
        preset: Option<String>,
        #[arg(long)]
        threads: Option<usize>,
        #[arg(long)]
        fps: Option<usize>,
        #[arg(long)]
        spin: bool,
        #[arg(long)]
        no_simd: bool,
        #[arg(long)]
        no_cull: bool,
        #[arg(long, default_value_t = 0.25)]
        max_error: f32,
    },
    Snapshot {
        #[arg(long)]
        character: Option<String>,
        #[arg(long, default_value = "snapshot.png")]
        out: PathBuf,
        #[arg(long, default_value_t = 648)]
        width: usize,
        #[arg(long)]
        height: Option<usize>,
        /// Frame the avatar before applying manual zoom and pan.
        #[arg(long, value_parser = ["full", "portrait", "face"])]
        preset: Option<String>,
        #[arg(long, allow_negative_numbers = true)]
        zoom: Option<f64>,
        #[arg(long, allow_negative_numbers = true)]
        pan_x: Option<f64>,
        #[arg(long, allow_negative_numbers = true)]
        pan_y: Option<f64>,
        #[arg(long, default_value_t = 0.25)]
        max_error: f32,
        params: Vec<String>,
    },
}
fn assets(path: &Path) -> Result<Vec<Avatar>> {
    let mut cast = Vec::new();
    for entry in std::fs::read_dir(path)? {
        let dir = entry?.path();
        if !dir.join("avatar.json").is_file() {
            continue;
        }
        match load_for_viewer(&dir) {
            Ok(a) => {
                eprintln!("{} ({}) {} parts", a.id, a.name, a.parts.len());
                cast.push(a)
            }
            Err(err) => eprintln!("skip {}: {err:#}", dir.display()),
        }
    }
    // Keep the bundled order, followed by any locally created characters.
    #[derive(serde::Deserialize)]
    struct Release {
        characters: Vec<String>,
    }
    let release: Release = serde_json::from_str(include_str!("../../release.json"))?;
    let rank = |a: &Avatar| {
        release
            .characters
            .iter()
            .position(|id| id == &a.id)
            .unwrap_or(usize::MAX)
    };
    cast.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.id.cmp(&b.id)));
    ensure!(!cast.is_empty(), "no avatars in {}", path.display());
    Ok(cast)
}
fn select(cast: &[Avatar], id: Option<String>) -> Result<&Avatar> {
    cast.iter()
        .find(|a| id.as_ref().is_none_or(|id| &a.id == id))
        .with_context(|| format!("unknown character {id:?}"))
}
fn height_for(a: &Avatar, w: usize) -> usize {
    size((w as f64 * a.canvas.height as f64 / a.canvas.width as f64).round() as usize)
}
fn bench(
    a: &Avatar,
    s: Settings,
    frames: usize,
    fps: Option<usize>,
    spin: bool,
    format: Format,
    quality: u8,
) -> Result<()> {
    let mut encoder = Encoder::new()?;
    let mut bytes = 0u64;
    // Reuse textures between frames in the same way as a stream.
    let mut session = Session::new(a);
    session.settings = s;
    session.settings.view.painted &= a.has_portrait_rig();
    session.animator.mode = Mode::Demo;
    session.animator.auto_blink = false;
    let cast = std::slice::from_ref(a);
    let mut sums = [0.; 3];
    let mut deadline = Instant::now();
    for _ in 0..frames {
        let start = Instant::now();
        let timestamp_us = monotonic_us()?;
        let poses = session.step(cast, 1. / 30.);
        let t1 = Instant::now();
        let rgba = session.render(cast, &poses);
        let t2 = Instant::now();
        bytes += encoder
            .encode(&rgba, s.width, s.height, format, quality, timestamp_us)?
            .len() as u64;
        for (sum, t) in sums.iter_mut().zip([t1 - start, t2 - t1, t2.elapsed()]) {
            *sum += t.as_secs_f64() * 1000. / frames as f64
        }
        if let Some(fps) = fps {
            pace(&mut deadline, fps, spin)
        }
    }
    println!(
        "{}x{} {} {} {} {:.4} {:.4} {:.4} {:.4} {:.0}",
        s.width,
        s.height,
        s.threads,
        s.error,
        fps.unwrap_or(0),
        sums[0],
        sums[1],
        sums[2],
        sums.iter().sum::<f64>(),
        bytes as f64 / frames as f64
    );
    Ok(())
}
fn main() -> Result<()> {
    let cli = Cli::parse();
    let cast = assets(&cli.assets)?;
    match cli.command {
        Command::Serve {
            host,
            port,
            project_root,
        } => {
            let root = project_root.unwrap_or_else(|| {
                if Path::new("tools/shigusa-gen").is_dir()
                    || !Path::new("../tools/shigusa-gen").is_dir()
                {
                    ".".into()
                } else {
                    "..".into()
                }
            });
            tokio::runtime::Runtime::new()?.block_on(serve(
                cast,
                (host, port).into(),
                cli.assets.canonicalize()?,
                root.canonicalize()?,
            ))?
        }
        Command::Snapshot {
            character,
            out,
            width,
            height,
            preset,
            zoom,
            pan_x,
            pan_y,
            max_error,
            params,
        } => {
            let a = select(&cast, character)?;
            let mut view = if let Some(name) = preset {
                View {
                    preset: Some(serde_json::from_value(name.into())?),
                    ..View::default()
                }
            } else {
                View::portrait()
            };
            if let Some(x) = zoom {
                view.zoom = x.clamp(0.2, 4.)
            }
            if let Some(x) = pan_x {
                view.pan_x = x.clamp(-2., 2.)
            }
            if let Some(x) = pan_y {
                view.pan_y = x.clamp(-2., 2.)
            }
            let mut values = DEFAULT;
            for param in params {
                let (name, val) = param.split_once('=').context("use name=value")?;
                let Some(i) = index(name) else {
                    bail!("unknown or read-only parameter {name}")
                };
                let x: f64 = val.parse()?;
                ensure!(x.is_finite(), "invalid {name}");
                values[i] = x.clamp(min(i), 1.);
            }
            let width = size(width);
            let height = height.map(size).unwrap_or_else(|| height_for(a, width));
            let settings = Settings {
                width,
                height,
                view,
                error: max_error.clamp(0., 4.),
                ..Settings::default()
            };
            let poses = if a.has_portrait_rig() {
                deform(a, &values)
            } else {
                deform_classic(a, &values)
            };
            let frame = render_animated(a, &values, &poses, &[], settings);
            save(&out, width, height, &frame)?;
        }
        Command::Bench {
            format,
            jpeg_quality,
            character,
            frames,
            width,
            height,
            preset,
            threads,
            fps,
            spin,
            no_simd,
            no_cull,
            max_error,
        } => {
            ensure!(
                frames > 0 && fps != Some(0),
                "frames and fps must be positive"
            );
            let a = select(&cast, character)?;
            let view = match preset {
                Some(name) => View {
                    preset: Some(serde_json::from_value(name.into())?),
                    ..View::default()
                },
                None => View::for_avatar(a),
            };
            println!("size threads error fps deformMs rasterMs encodeMs totalMs bytesPerFrame");
            let widths = width.map_or(vec![432, 648, 864, 1296], |w| vec![size(w)]);
            let counts = threads.map_or(vec![1, 2, 4, 8], |t| vec![t.clamp(1, 32)]);
            for width in widths {
                for &threads in &counts {
                    let settings = Settings {
                        width,
                        height: height.map_or_else(|| height_for(a, width), size),
                        threads,
                        simd: !no_simd,
                        cull: !no_cull,
                        error: max_error.clamp(0., 4.),
                        view,
                        ..Settings::default()
                    };
                    bench(a, settings, frames, fps, spin, format, jpeg_quality)?;
                }
            }
        }
    }
    Ok(())
}
