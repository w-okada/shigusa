//! Portable, single-character ZIPs. Only the manifest and its artwork travel.
use super::{Error, Studio, authorize_access};
use crate::avatar::{Avatar, load_bytes};
use anyhow::{Context, Result, ensure};
use axum::{
    Json, Router,
    body::to_bytes,
    extract::{ConnectInfo, Path as UrlPath, Request, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    io::{Cursor, Read},
    net::SocketAddr,
    path::Path,
    sync::Arc,
};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

const MAX_ZIP: usize = 64 * 1024 * 1024;
const MAX_MANIFEST: usize = 512 * 1024;
const MAX_PARTS: usize = 128;

pub(super) fn routes() -> Router<Arc<Studio>> {
    Router::new()
        .route("/api/characters/:id", get(download))
        .route("/api/characters", post(upload))
}

pub(super) fn images(manifest: &Value) -> Result<BTreeSet<&str>> {
    let parts = manifest["parts"].as_array().context("parts")?;
    ensure!((1..=MAX_PARTS).contains(&parts.len()), "part count");
    let mut names = BTreeSet::new();
    for part in parts {
        let path = part["image"].as_str().context("part image")?;
        let stem = path
            .strip_prefix("parts/")
            .and_then(|s| s.strip_suffix(".png"))
            .context("PNG path")?;
        ensure!(
            !stem.is_empty()
                && stem
                    .chars()
                    .all(|c| c.is_alphanumeric() || c == '_' || c == '-'),
            "part filename"
        );
        names.insert(path);
    }
    names.extend(crate::avatar::turn_files(manifest["portraitRig"].as_str()));
    Ok(names)
}

fn archive(dir: &Path) -> Result<Vec<u8>> {
    let manifest: Value = serde_json::from_slice(&fs::read(dir.join("avatar.json"))?)?;
    let mut files = images(&manifest)?;
    files.insert("avatar.json");
    if dir.join("preview.png").is_file() {
        files.insert("preview.png");
    }
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    // PNGs are already compressed.
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for name in files {
        let path = dir.join(name);
        ensure!(
            path.canonicalize()?.starts_with(dir) && path.is_file(),
            "missing image"
        );
        zip.start_file(name, options)?;
        std::io::copy(&mut fs::File::open(path)?, &mut zip)?;
    }
    let data = zip.finish()?.into_inner();
    ensure!(data.len() <= MAX_ZIP, "character exceeds ZIP size limit");
    Ok(data)
}

async fn download(
    State(app): State<Arc<Studio>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    UrlPath(id): UrlPath<String>,
    headers: HeaderMap,
) -> Result<Response, Error> {
    authorize_access(&app, peer, &headers)?;
    if !app.cast.read().unwrap().iter().any(|a| a.id == id) {
        return Err((StatusCode::NOT_FOUND, "キャラクターが見つかりません。"));
    }
    let dir = app.assets.join(id);
    let data = tokio::task::spawn_blocking(move || archive(&dir))
        .await
        .map_err(|_| INTERNAL)?
        .map_err(|e| {
            eprintln!("character export failed: {e:#}");
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                "素材を確認してください。ZIPの上限は64 MBです。",
            )
        })?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/zip"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=character.zip",
            ),
            (header::CACHE_CONTROL, "no-store"),
        ],
        data,
    )
        .into_response())
}

struct Import {
    avatar: Avatar,
    manifest: Value,
    files: Vec<(String, Vec<u8>)>,
}

fn unpack(data: &[u8], id: &str) -> Result<Import> {
    let mut zip = ZipArchive::new(Cursor::new(data))?;
    ensure!(zip.len() <= MAX_PARTS + 6, "file count");
    let has_preview = zip.index_for_name("preview.png").is_some();
    let mut remaining = MAX_ZIP;
    let mut read = |name: &str, limit: usize| -> Result<Vec<u8>> {
        let mut file = zip.by_name(name)?;
        let max = limit.min(remaining);
        ensure!(
            file.size() <= max as u64 && file.is_file(),
            "entry size or type"
        );
        let mut bytes = Vec::new();
        (&mut file).take(max as u64 + 1).read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() <= max && bytes.len() as u64 == file.size(),
            "entry size"
        );
        remaining -= bytes.len();
        Ok(bytes)
    };
    let raw = read("avatar.json", MAX_MANIFEST)?;
    let manifest: Value = serde_json::from_slice(&raw)?;
    let mut names = images(&manifest)?;
    let mut pixels = 0u64;
    let mut files = Vec::new();
    // Charge each texture reference before the renderer allocates its mipmaps.
    let avatar = load_bytes(id, &raw, |name| {
        let image = read(name, MAX_ZIP)?;
        let decoder = png::Decoder::new(image.as_slice()).read_info()?;
        let (w, h) = decoder.info().size();
        ensure!(w <= 8192 && h <= 8192, "texture dimensions");
        pixels += u64::from(w) * u64::from(h);
        ensure!(pixels <= 32_000_000, "texture budget");
        if names.remove(name) {
            files.push((name.to_owned(), image.clone()));
        }
        Ok(image)
    })?;
    ensure!(names.is_empty(), "missing images");
    ensure!(
        !avatar.name.trim().is_empty()
            && !avatar.name.chars().any(char::is_control)
            && avatar.name.chars().count() <= 64,
        "character name"
    );
    if has_preview && !files.iter().any(|(path, _)| path == "preview.png") {
        let bytes = read("preview.png", MAX_ZIP)?;
        let mut reader = png::Decoder::new(bytes.as_slice()).read_info()?;
        ensure!(reader.output_buffer_size() <= MAX_ZIP, "preview size");
        reader.next_frame(&mut vec![0; reader.output_buffer_size()])?;
        files.push(("preview.png".into(), bytes));
    }
    // Never extract arbitrary ZIP paths, even for non-rendered entries.
    ensure!(
        zip.file_names().all(|n| n == "avatar.json"
            || n == "parts/"
            || files.iter().any(|(path, _)| path == n)),
        "unexpected ZIP entry"
    );
    Ok(Import {
        avatar,
        manifest,
        files,
    })
}

fn publish(app: &Studio, mut imported: Import) -> Result<Value> {
    let a = &mut imported.avatar;
    let name = a.name.trim().to_owned();
    let cast = app.cast.read().unwrap();
    a.name = name.clone();
    for n in 2.. {
        if !cast.iter().any(|other| other.name == a.name) {
            break;
        }
        a.name = format!("{} ({n})", name.chars().take(54).collect::<String>());
    }
    drop(cast);
    imported.manifest["name"] = json!(a.name);
    let stage = app.assets.join(".building").join(&a.id);
    let target = app.assets.join(&a.id);
    ensure!(!target.exists(), "character already exists");
    fs::create_dir_all(stage.parent().unwrap())?;
    fs::create_dir(&stage)?;
    let result = (|| -> Result<()> {
        fs::create_dir(stage.join("parts"))?;
        for (name, bytes) in imported.files {
            fs::write(stage.join(name), bytes)?;
        }
        fs::write(
            stage.join("avatar.json"),
            serde_json::to_vec_pretty(&imported.manifest)?,
        )?;
        fs::rename(&stage, &target)?;
        Ok(())
    })();
    if let Err(e) = result {
        let _ = fs::remove_dir_all(&stage);
        return Err(e);
    }
    let response = json!({"id":a.id,"name":a.name});
    app.cast.write().unwrap().push(imported.avatar);
    Ok(response)
}

const INTERNAL: Error = (
    StatusCode::INTERNAL_SERVER_ERROR,
    "キャラクターを保存できませんでした。",
);

async fn upload(
    State(app): State<Arc<Studio>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
) -> Result<(StatusCode, Json<Value>), Error> {
    authorize_access(&app, peer, request.headers())?;
    if request
        .headers()
        .get(header::CONTENT_TYPE)
        .is_none_or(|h| h != "application/zip")
    {
        return Err((
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "ZIPファイルを指定してください。",
        ));
    }
    let _permit = app
        .importing
        .try_acquire()
        .map_err(|_| (StatusCode::CONFLICT, "別のアップロードが進行中です。"))?;
    let data = to_bytes(request.into_body(), MAX_ZIP).await.map_err(|_| {
        (
            StatusCode::PAYLOAD_TOO_LARGE,
            "ZIPは64 MB以内にしてください。",
        )
    })?;
    let studio = app.clone();
    let info = tokio::task::spawn_blocking(move || {
        let id = format!("imported-{:032x}", rand::random::<u128>());
        let imported = unpack(&data, &id).map_err(|e| {
            eprintln!("character import failed: {e:#}");
            (
                StatusCode::BAD_REQUEST,
                "キャラクターのZIPを読み込めません。avatar.json とパーツ画像を確認してください。",
            )
        })?;
        publish(&studio, imported).map_err(|e| {
            eprintln!("character publish failed: {e:#}");
            INTERNAL
        })
    })
    .await
    .map_err(|_| INTERNAL)??;
    Ok((StatusCode::CREATED, Json(info)))
}

#[cfg(test)]
mod tests {
    use super::super::tests::studio;
    use super::*;
    use crate::avatar::load;
    use axum::body::Body;

    #[tokio::test]
    async fn transfers_work_without_generation_and_preserve_existing_characters() {
        // Match main's canonical asset root, including Windows verbatim paths
        // and the symlinked temporary directory on macOS.
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .canonicalize()
            .unwrap()
            .join("assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5");
        let mut app = studio();
        app.generation_enabled = false;
        app.assets = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("shigusa-{:032x}", rand::random::<u128>()));
        app.cast.write().unwrap().push(load(&source).unwrap());
        let app = Arc::new(app);
        let peer = ConnectInfo("192.168.1.2:8000".parse().unwrap());
        let mut req = Request::new(Body::from(archive(&source).unwrap()));
        req.headers_mut()
            .insert(header::CONTENT_TYPE, "application/zip".parse().unwrap());
        req.headers_mut()
            .insert("x-avatar-code", "test-code".parse().unwrap());
        let (status, Json(result)) = upload(State(app.clone()), peer, req).await.unwrap();
        assert_eq!(status, StatusCode::CREATED);
        let id = result["id"].as_str().unwrap();
        assert!(id.starts_with("imported-"));
        let saved = load(&app.assets.join(id)).unwrap();
        assert!(saved.has_portrait_rig());
        assert_eq!(saved.name, "いと (2)");
        assert_eq!(app.cast.read().unwrap()[0].name, "いと");
        assert_eq!(app.cast.read().unwrap().len(), 2);
        let mut headers = HeaderMap::new();
        let get = |h| download(State(app.clone()), peer, UrlPath(id.into()), h);
        assert_eq!(
            get(headers.clone()).await.unwrap_err().0,
            StatusCode::FORBIDDEN
        );
        headers.insert("x-avatar-code", "test-code".parse().unwrap());
        let response = get(headers).await.unwrap();
        assert_eq!(response.headers()[header::CONTENT_TYPE], "application/zip");
        let bytes = to_bytes(response.into_body(), MAX_ZIP).await.unwrap();
        let copy = unpack(&bytes, "copy").unwrap();
        assert_eq!(copy.avatar.name, saved.name);
        assert_eq!(copy.avatar.parts.len(), saved.parts.len());
        assert!(copy.avatar.has_portrait_rig());
        for name in [
            "preview.png",
            "parts/turn_full_left.png",
            "parts/turn_full_right.png",
        ] {
            assert!(copy.files.iter().any(|(path, _)| path == name));
        }
        fs::remove_dir_all(&app.assets).unwrap();
    }

    #[tokio::test]
    async fn rejected_uploads_do_not_publish_anything() {
        let mut app = studio();
        app.assets = std::env::temp_dir().join(format!("shigusa-{:032x}", rand::random::<u128>()));
        let app = Arc::new(app);
        let peer = ConnectInfo("192.168.1.2:8000".parse().unwrap());
        for (code, mime, expected) in [
            ("", "application/zip", StatusCode::FORBIDDEN),
            ("test-code", "image/png", StatusCode::UNSUPPORTED_MEDIA_TYPE),
            ("test-code", "application/zip", StatusCode::BAD_REQUEST),
        ] {
            let req = Request::builder()
                .header("x-avatar-code", code)
                .header(header::CONTENT_TYPE, mime)
                .body(Body::from("invalid"))
                .unwrap();
            assert_eq!(
                upload(State(app.clone()), peer, req).await.unwrap_err().0,
                expected
            );
        }
        assert!(!app.assets.exists());
        assert!(app.cast.read().unwrap().is_empty());
        assert!(images(&json!({"parts":[{"image":"parts/../other.png"}]})).is_err());
    }
}
