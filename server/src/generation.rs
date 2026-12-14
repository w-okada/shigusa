//! Long-running, paid generation runs outside the renderer. Only validated
//! avatars are published, and existing cast indices stay stable for viewers.
mod transfer;

use crate::{avatar::load, server::Cast};
use anyhow::{Context, Result, ensure};
use axum::{
    Json, Router,
    body::Bytes,
    extract::{ConnectInfo, DefaultBodyLimit, Path as UrlPath, Query, State},
    http::{HeaderMap, StatusCode},
    routing::get,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    net::SocketAddr,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Mutex},
};

const MAX_IMAGE: usize = 10 * 1024 * 1024;
type Error = (StatusCode, &'static str);

struct Studio {
    cast: Cast,
    assets: PathBuf,
    root: PathBuf,
    jobs: PathBuf,
    code: String,
    generation_enabled: bool,
    importing: tokio::sync::Semaphore,
    active: Mutex<Option<String>>,
}

fn access_code(dir: &Path) -> Result<String> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(dir)?;
    let path = dir.join("access-code.txt");
    if !path.exists() {
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        writeln!(options.open(&path)?, "{:032x}", rand::random::<u128>())?;
    }
    let code = fs::read_to_string(path)?.trim().to_owned();
    ensure!(code.len() >= 16, "invalid generation access code");
    Ok(code)
}

pub(crate) fn routes(cast: Cast, assets: PathBuf, root: PathBuf) -> Router {
    let jobs = root.join("work/generation");
    // Character transfers work in standalone builds without the Python worker.
    let code = access_code(&jobs).unwrap_or_else(|e| {
        eprintln!("remote character management disabled: {e}");
        String::new()
    });
    let generation_enabled = !code.is_empty()
        && root
            .join("tools/shigusa-gen/shigusa_gen/worker.py")
            .is_file();
    Router::new()
        .route("/api/generation", get(config).post(start))
        .route("/api/generation/:id", get(status).post(resume))
        .layer(DefaultBodyLimit::max(MAX_IMAGE))
        .merge(transfer::routes())
        .with_state(Arc::new(Studio {
            cast,
            assets,
            root,
            jobs,
            code,
            generation_enabled,
            importing: tokio::sync::Semaphore::new(1),
            active: Mutex::new(None),
        }))
}

// Only direct loopback access via a loopback hostname is local. LAN clients
// need the separate generation code, never the service provider's API key.
fn local(peer: SocketAddr, headers: &HeaderMap) -> bool {
    let host = headers
        .get("host")
        .and_then(|s| s.to_str().ok())
        .unwrap_or("");
    let host = host.parse::<axum::http::uri::Authority>().ok();
    peer.ip().is_loopback()
        && host.is_some_and(|h| matches!(h.host(), "localhost" | "127.0.0.1" | "[::1]"))
}

async fn config(
    State(app): State<Arc<Studio>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Json<Value> {
    Json(json!({
        "enabled": app.generation_enabled,
        "needCode": !local(peer, &headers),
        "busy": app.active.lock().unwrap().is_some()
    }))
}

fn authorize(app: &Studio, peer: SocketAddr, headers: &HeaderMap) -> Result<(), Error> {
    if !app.generation_enabled {
        return Err((
            StatusCode::SERVICE_UNAVAILABLE,
            "生成ツールの設定を確認してください。",
        ));
    }
    if headers
        .get("x-avatar-generation")
        .is_none_or(|v| v != "confirm")
    {
        return Err((
            StatusCode::BAD_REQUEST,
            "生成費用と外部送信を確認してください。",
        ));
    }
    authorize_access(app, peer, headers)
}

fn authorize_access(app: &Studio, peer: SocketAddr, headers: &HeaderMap) -> Result<(), Error> {
    if !local(peer, headers)
        && (app.code.is_empty()
            || headers
                .get("x-avatar-code")
                .is_none_or(|v| v != app.code.as_str()))
    {
        return Err((StatusCode::FORBIDDEN, "生成用コードを確認してください。"));
    }
    Ok(())
}

#[derive(Deserialize)]
struct Options {
    name: String,
    mode: String,
    preset: String,
}

fn job_path(app: &Studio, id: &str) -> Result<PathBuf, Error> {
    if id
        .strip_prefix("generated-")
        .is_some_and(|s| s.len() == 32 && s.bytes().all(|c| c.is_ascii_hexdigit()))
    {
        let dir = app.jobs.join(id);
        if dir.join("request.json").is_file() {
            return Ok(dir);
        }
    }
    Err((StatusCode::NOT_FOUND, "生成履歴が見つかりません。"))
}

async fn start(
    State(app): State<Arc<Studio>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(options): Query<Options>,
    body: Bytes,
) -> Result<(StatusCode, Json<Value>), Error> {
    authorize(&app, peer, &headers)?;
    let name = options.name.trim();
    if name.is_empty()
        || name.chars().count() > 48
        || name.chars().any(char::is_control)
        || !matches!(options.preset.as_str(), "human" | "creature")
    {
        return Err((StatusCode::BAD_REQUEST, "名前と種類を確認してください。"));
    }
    let mut request = json!({"name":name, "mode":options.mode, "preset":options.preset});
    match options.mode.as_str() {
        "prompt" => {
            let prompt = std::str::from_utf8(&body).unwrap_or("").trim();
            if prompt.is_empty() || prompt.chars().count() > 2000 {
                return Err((
                    StatusCode::BAD_REQUEST,
                    "プロンプトは1〜2000文字で入力してください。",
                ));
            }
            request["prompt"] = json!(prompt);
        }
        "upload" if !body.is_empty() => {}
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                "画像またはプロンプトを指定してください。",
            ));
        }
    }
    let id = format!("generated-{:032x}", rand::random::<u128>());
    launch(app, id, Some((request, body)))
}

async fn resume(
    State(app): State<Arc<Studio>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    UrlPath(id): UrlPath<String>,
) -> Result<(StatusCode, Json<Value>), Error> {
    authorize(&app, peer, &headers)?;
    job_path(&app, &id)?;
    launch(app, id, None)
}

fn launch(
    app: Arc<Studio>,
    id: String,
    input: Option<(Value, Bytes)>,
) -> Result<(StatusCode, Json<Value>), Error> {
    let mut active = app.active.lock().unwrap();
    if active.is_some() {
        return Err((
            StatusCode::CONFLICT,
            "別の生成が進行中です。完了後にもう一度お試しください。",
        ));
    }
    let dir = app.jobs.join(&id);
    if app.assets.join(&id).exists() || (input.is_none() && progress(&dir)["stage"] == "invalid") {
        return Err((StatusCode::CONFLICT, "この生成は再開できません。"));
    }
    if input.is_some() {
        fs::create_dir(&dir).map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "作業フォルダを作成できません。",
            )
        })?;
    }
    *active = Some(id.clone());
    drop(active);
    let response = json!({"id":id});
    tokio::task::spawn_blocking(move || {
        if let Err(e) = run(&app, &id, &dir, input) {
            eprintln!("generation {id}: {e:#}");
        }
        *app.active.lock().unwrap() = None;
    });
    Ok((StatusCode::ACCEPTED, Json(response)))
}

fn run(app: &Studio, id: &str, dir: &Path, input: Option<(Value, Bytes)>) -> Result<()> {
    if let Some((request, body)) = input {
        fs::write(dir.join("request.json"), request.to_string())?;
        if request["mode"] == "upload" {
            fs::write(dir.join("upload"), body)?;
        }
    }
    fs::write(dir.join("progress.json"), r#"{"stage":"starting"}"#)?;
    // A nested directory keeps incomplete output out of startup discovery.
    let staging = app.assets.join(".building").join(id);
    fs::create_dir_all(&staging)?;
    let log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("worker.log"))?;
    let uv = env::var_os("HOME")
        .map(PathBuf::from)
        .map(|p| p.join(".local/bin/uv"))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| "uv".into());
    let mut cmd = Command::new(uv);
    cmd.args(["run", "--locked", "--project"])
        .arg(app.root.join("tools/shigusa-gen"));
    let dotenv = app.root.join(".env");
    if dotenv.is_file() {
        cmd.arg("--env-file").arg(dotenv);
    }
    let exit = cmd
        .args(["python", "-m", "shigusa_gen.worker"])
        .arg(dir)
        .arg(&staging)
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log)
        .status()
        .context("start uv")?;
    ensure!(exit.success(), "worker failed ({exit}), see worker.log");
    let avatar = load(&staging)?;
    let count = avatar.parts.len();
    fs::rename(&staging, app.assets.join(id))?;
    app.cast.write().unwrap().push(avatar);
    eprintln!("published {id} ({count} parts)");
    Ok(())
}

fn progress(dir: &Path) -> Value {
    fs::read(dir.join("progress.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_else(|| json!({"stage":"starting"}))
}

async fn status(
    State(app): State<Arc<Studio>>,
    UrlPath(id): UrlPath<String>,
) -> Result<Json<Value>, Error> {
    let running = app.active.lock().unwrap().as_ref() == Some(&id);
    if running && !app.jobs.join(&id).join("request.json").exists() {
        return Ok(Json(json!({"state":"running","stage":"starting"})));
    }
    let dir = job_path(&app, &id)?;
    if let Some(a) = app.cast.read().unwrap().iter().find(|a| a.id == id) {
        return Ok(Json(
            json!({"state":"ready","name":a.name,"parts":a.parts.len()}),
        ));
    }
    let mut data = progress(&dir);
    data["state"] = json!(if running { "running" } else { "failed" });
    Ok(Json(data))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::RwLock;

    pub(super) fn studio() -> Studio {
        Studio {
            cast: Arc::new(RwLock::new(Vec::new())),
            assets: PathBuf::new(),
            root: PathBuf::new(),
            jobs: PathBuf::new(),
            code: "test-code".into(),
            generation_enabled: true,
            importing: tokio::sync::Semaphore::new(1),
            active: Mutex::new(None),
        }
    }

    #[test]
    fn paid_requests_require_confirmation_and_remote_code() {
        let app = studio();
        let local = "127.0.0.1:8000".parse().unwrap();
        let remote = "192.168.1.2:8000".parse().unwrap();
        let mut h = HeaderMap::new();
        h.insert("host", "localhost:8091".parse().unwrap());
        assert_eq!(
            authorize(&app, local, &h).unwrap_err().0,
            StatusCode::BAD_REQUEST
        );
        h.insert("x-avatar-generation", "confirm".parse().unwrap());
        authorize(&app, local, &h).unwrap();
        assert_eq!(
            authorize(&app, remote, &h).unwrap_err().0,
            StatusCode::FORBIDDEN
        );
        h.insert("host", "example.com".parse().unwrap());
        assert_eq!(
            authorize(&app, local, &h).unwrap_err().0,
            StatusCode::FORBIDDEN
        );
        h.insert("x-avatar-code", "test-code".parse().unwrap());
        authorize(&app, remote, &h).unwrap();
    }

    #[test]
    fn one_job_at_a_time_and_no_arbitrary_paths() {
        let app = Arc::new(studio());
        for id in ["..", "../../akari", "akari", "generated-../akari"] {
            assert!(job_path(&app, id).is_err());
        }
        *app.active.lock().unwrap() = Some("first".into());
        assert_eq!(
            launch(app, "second".into(), None).unwrap_err().0,
            StatusCode::CONFLICT
        );
    }
}
