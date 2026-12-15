//! Each worker owns one instance. Host writes to reserve() and copies the output
//! before the next call. The host never supplies a pointer to Rust.
use anyhow::{Context, Result, ensure};
use jpeg_encoder::{ColorType, Encoder, SamplingFactor};
use shigusa_core::{
    avatar::{Avatar, load_bytes},
    deform::Pose,
    frame::{Format, HEADER, write_header},
    i420,
    session::Session,
};
use std::{cell::RefCell, collections::HashMap, str};

#[derive(Default)]
struct Engine {
    input: Vec<u8>,
    output: Vec<u8>,
    textures: HashMap<String, Vec<u8>>,
    cast: Vec<Avatar>,
    session: Option<Session>,
    poses: Vec<Pose>,
    rgba: Vec<u32>,
    frame_id: u64,
}

thread_local! { static ENGINE: RefCell<Engine> = RefCell::default(); }

#[unsafe(no_mangle)]
pub extern "C" fn reserve(len: usize) -> *mut u8 {
    ENGINE.with_borrow_mut(|e| {
        e.input.resize(len, 0);
        e.input.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn output() -> *const u8 {
    ENGINE.with_borrow(|e| e.output.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn output_len() -> usize {
    ENGINE.with_borrow(|e| e.output.len())
}

// Zero denotes an error with a UTF-8 diagnostic in output.
fn run(action: impl FnOnce(&mut Engine) -> Result<()>) -> u32 {
    ENGINE.with_borrow_mut(|e| match action(e) {
        Ok(()) => 1,
        Err(err) => {
            e.output = format!("{err:#}").into_bytes();
            0
        }
    })
}

fn named(input: &[u8]) -> Result<(&str, &[u8])> {
    let n = input
        .iter()
        .position(|&b| b == 0)
        .context("Missing asset name")?;
    Ok((str::from_utf8(&input[..n])?, &input[n + 1..]))
}

#[unsafe(no_mangle)]
pub extern "C" fn texture() -> u32 {
    run(|e| {
        let (name, png) = named(&e.input)?;
        e.textures.insert(name.to_owned(), png.to_vec());
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn avatar() -> u32 {
    run(|e| {
        let (id, manifest) = named(&e.input)?;
        let avatar = load_bytes(id, manifest, |name| {
            e.textures.get(name).cloned().context("Missing PNG")
        })?;
        e.textures.clear();
        e.cast.push(avatar);
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn start() -> u32 {
    run(|e| {
        let mut session = Session::new(e.cast.first().context("No avatars loaded")?);
        session.settings.simd = false;
        e.session = Some(session);
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn hello() -> u32 {
    run(|e| {
        let session = e.session.as_ref().context("Not started")?;
        e.output.clear();
        serde_json::to_writer(&mut e.output, &session.hello(&e.cast, 1))?;
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn control() -> u32 {
    run(|e| {
        let session = e.session.as_mut().context("Not started")?;
        let announce = session
            .apply(str::from_utf8(&e.input)?, &e.cast)
            .context("Invalid control")?;
        ensure!(
            !session.settings.simd && session.settings.threads == 1,
            "Invalid WASM settings"
        );
        e.output.clear();
        e.output.push(u8::from(announce));
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn step(dt: f64) -> u32 {
    run(|e| {
        let session = e.session.as_mut().context("Not started")?;
        e.poses = session.step(&e.cast, dt);
        let action = session.animator.walk.action();
        e.output.clear();
        e.output.extend_from_slice(action.as_bytes());
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn raster() -> u32 {
    run(|e| {
        let session = e.session.as_ref().context("Not started")?;
        e.rgba = session.render(&e.cast, &e.poses);
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn encode(timestamp_us: u64) -> u32 {
    run(|e| {
        let s = e.session.as_ref().context("Not started")?;
        let (w, h) = (s.settings.width, s.settings.height);
        e.output.clear();
        e.output.resize(HEADER, 0);
        match s.format {
            Format::I420 => {
                e.output.resize(HEADER + w * h * 3 / 2, 0);
                i420::convert_into(&e.rgba, w, h, &mut e.output[HEADER..]);
            }
            Format::Jpeg => {
                let mut encoder = Encoder::new(&mut e.output, s.jpeg_quality);
                encoder.set_sampling_factor(SamplingFactor::F_2_2);
                encoder.encode(
                    bytemuck::cast_slice(&e.rgba),
                    w as u16,
                    h as u16,
                    ColorType::Rgba,
                )?;
            }
        }
        e.frame_id += 1;
        write_header(&mut e.output, w, h, s.format, e.frame_id, timestamp_us);
        Ok(())
    })
}
