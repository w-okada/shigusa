//! Non-destructive trials. Only a validated, explicitly saved copy enters the cast.
use super::{
    Error, Studio, authorize, authorize_access, job_path, progress, quality, transfer, worker,
};
use crate::avatar::load;
use anyhow::{Context, Result, ensure};
use axum::{
    Json, Router,
    extract::{ConnectInfo, Path as UrlPath, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs,
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::Arc,
};

const MISSING: Error = (
    StatusCode::NOT_FOUND,
    "キャラクターまたは修復案が見つかりません。",
);
const INVALID: Error = (
    StatusCode::BAD_REQUEST,
    "修復方法と保存済み素材を確認してください。",
);
const BUSY: Error = (
    StatusCode::CONFLICT,
    "別の処理が進行中です。完了後にもう一度お試しください。",
);
const FAILED: Error = (
    StatusCode::INTERNAL_SERVER_ERROR,
    "品質確認用データを処理できませんでした。",
);
pub(super) fn routes() -> Router<Arc<Studio>> {
    Router::new()
        .route("/api/quality/:id", get(review).post(start).delete(discard))
        .route("/api/quality/:id/save", post(save))
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Trial {
    operation: String,
    part: String,
    neck: i8,
    blink: i8,
    mouth: i8,
    brows: i8,
    left: i8,
    right: i8,
    height: i8,
}

fn published(app: &Studio, id: &str) -> bool {
    app.cast.read().unwrap().iter().any(|a| a.id == id)
}

fn draft(app: &Studio, id: &str) -> Result<PathBuf, Error> {
    if !id
        .strip_prefix("generated-")
        .is_some_and(|s| s.len() == 32 && s.bytes().all(|c| c.is_ascii_hexdigit()))
    {
        return Err(MISSING);
    }
    let dir = app.jobs.join(id);
    if !dir.join("repair.json").is_file() || app.assets.join(id).exists() {
        return Err(MISSING);
    }
    Ok(dir)
}

fn read_json(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

// Only original extraction jobs have the full-canvas inputs required by
// the generator. Never silently replace a manually fitted rig on conversion.
fn options(app: &Studio, id: &str, manifest: &Value) -> Value {
    let rig = manifest["portraitRig"].as_str();
    let layers = matches!(rig, Some("keyed-v1" | "layers-v1"));
    let tool = app.generation_enabled
        && app
            .root
            .join("tools/shigusa-gen/shigusa_gen/repair.py")
            .is_file();
    let mut targets = Vec::new();
    let mut refit = false;
    if tool
        && let Ok(dir) = job_path(app, id)
        && dir.join("master.png").is_file()
        && let Ok(request) = read_json(&dir.join("request.json"))
    {
        let raw = dir.join("parts");
        let torso = ["left", "right"]
            .iter()
            .all(|side| raw.join(format!("turn_torso_{side}.png")).is_file());
        refit = rig.is_none()
            || (rig == Some("keyed-v1") && torso && raw.join("turn_head.png").is_file());
        if refit {
            let prompts: Value = serde_json::from_str(include_str!(
                "../../../tools/shigusa-gen/shigusa_gen/prompts.json"
            ))
            .unwrap();
            if let Some(parts) =
                prompts["layers"][request["preset"].as_str().unwrap_or("")].as_object()
            {
                for (key, item) in parts {
                    let source = item["source"].as_str().unwrap_or("");
                    if source == "master" || dir.join(format!("variants/{source}.png")).is_file() {
                        targets.push(key.clone());
                    }
                }
            }
            if layers {
                targets.extend(["turn_torso_left".into(), "turn_torso_right".into()]);
            }
        }
        if layers && torso && (refit || rig == Some("layers-v1")) {
            targets.insert(0, "turn_head".into());
        }
    }
    json!({"align":rig==Some("keyed-v1"),"garment":tool && layers,"refit":refit,"targets":targets,
        "adjust":manifest["parts"].as_array().into_iter().flatten().filter_map(|p|p["role"].as_str()).filter(|r|matches!(*r,"neck"|"mouth_open"|"eye_closed"|"brow")).collect::<Vec<_>>()})
}

async fn review(
    State(app): State<Arc<Studio>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    UrlPath(id): UrlPath<String>,
) -> Result<Json<Value>, Error> {
    authorize_access(&app, peer, &headers)?;
    if !published(&app, &id) {
        let dir = draft(&app, &id)?;
        let source = read_json(&dir.join("repair.json")).map_err(|_| FAILED)?["source"].clone();
        if app.active.lock().unwrap().as_ref() == Some(&id) {
            return Ok(Json(
                json!({"state":"running","stage":progress(&dir)["stage"],"source":source}),
            ));
        }
        if !dir.join("inspection.json").is_file() {
            return Ok(Json(
                json!({"state":"failed","stage":progress(&dir)["stage"],"source":source}),
            ));
        }
        let mut report = read_json(&dir.join("inspection.json")).map_err(|_| FAILED)?;
        report["source"] = source;
        return Ok(Json(quality::response(
            report,
            fs::read(dir.join("inspection.jpg")).map_err(|_| FAILED)?,
        )));
    }
    let permit = app
        .inspecting
        .clone()
        .acquire_owned()
        .await
        .map_err(|_| FAILED)?;
    let studio = app.clone();
    let output = tokio::task::spawn_blocking(move || -> Result<_> {
        let _permit = permit;
        let dir = studio.assets.join(&id);
        let avatar = crate::avatar::load_for_viewer(&dir)?;
        let (mut report, sheet) = quality::inspect(&avatar)?;
        report["options"] = options(&studio, &id, &read_json(&dir.join("avatar.json"))?);
        Ok(Json(quality::response(report, sheet)))
    })
    .await
    .map_err(|_| FAILED)?;
    output.map_err(|e| {
        eprintln!("inspection: {e:#}");
        FAILED
    })
}

fn adjust(manifest: &mut Value, trial: &Trial) -> Result<()> {
    if trial.operation == "align" {
        let head = &mut manifest["headTurn"];
        // Translation is measured in 768 × 920 portrait pixels. The
        // horizontal pivot lives in source sheet units on each side.
        let scale = head["scale"].as_f64().context("head scale")?;
        for (side, delta) in [trial.left, trial.right].into_iter().enumerate() {
            let center = &mut head["centers"][side];
            *center = json!(center.as_f64().context("head center")? - f64::from(delta) / scale);
        }
        head["top"] = json!(head["top"].as_f64().context("head top")? + f64::from(trial.height));
        return Ok(());
    }
    let step = manifest["landmarks"]["faceWidth"]
        .as_f64()
        .context("faceWidth")?
        / 100.;
    for part in manifest["parts"].as_array_mut().context("parts")? {
        let delta = match part["role"].as_str() {
            Some("neck") => trial.neck,
            Some("eye_closed") => trial.blink,
            Some("mouth_open") => trial.mouth,
            Some("brow") => trial.brows,
            _ => continue,
        } as f64
            * step;
        if delta == 0. {
            continue;
        }
        let y = part["rect"]["y"].as_f64().context("rect.y")?;
        part["rect"]["y"] = json!(y + delta);
        if let Some(anchor) = part["anchor"][1].as_f64() {
            part["anchor"][1] = json!(anchor + delta);
        }
        if let Some(seam) = part["seamY"].as_f64() {
            part["seamY"] = json!(seam + delta);
        }
    }
    Ok(())
}

fn copy_history(app: &Studio, source: &str, dir: &Path) -> Result<()> {
    let Ok(input) = job_path(app, source) else {
        return Ok(());
    };
    for name in ["request.json", "master.png"] {
        if input.join(name).is_file() {
            fs::copy(input.join(name), dir.join(name))?;
        }
    }
    for name in ["parts", "variants"] {
        fs::create_dir(dir.join(name))?;
        if !input.join(name).is_dir() {
            continue;
        }
        for file in fs::read_dir(input.join(name))? {
            let entry = file?;
            if entry.file_type()?.is_file() && entry.path().extension().is_some_and(|e| e == "png")
            {
                fs::copy(entry.path(), dir.join(name).join(entry.file_name()))?;
            }
        }
    }
    Ok(())
}

fn prepare(app: &Studio, id: &str, source: &str, trial: Trial, mut manifest: Value) -> Result<()> {
    let dir = app.jobs.join(id);
    let stage = app.assets.join(".building").join(id);
    fs::create_dir_all(stage.join("parts"))?;
    copy_history(app, source, &dir)?;
    let manual = matches!(trial.operation.as_str(), "adjust" | "align");
    if manual || trial.operation == "garment" {
        let root = app.assets.join(source).canonicalize()?;
        let mut files = transfer::images(&manifest)?;
        if root.join("preview.png").is_file() {
            files.insert("preview.png");
        }
        for file in files {
            let path = root.join(file).canonicalize()?;
            ensure!(path.starts_with(&root), "invalid asset path");
            fs::copy(path, stage.join(file))?;
        }
        if manual {
            adjust(&mut manifest, &trial)?;
        }
        fs::write(
            stage.join("avatar.json"),
            serde_json::to_vec_pretty(&manifest)?,
        )?;
    }
    if !manual {
        worker(app, &dir, &stage, "shigusa_gen.repair")?;
    }
    fs::write(dir.join("progress.json"), r#"{"stage":"inspect"}"#)?;
    let mut manifest = read_json(&stage.join("avatar.json"))?;
    let name = manifest["name"]
        .as_str()
        .context("name")?
        .chars()
        .take(50)
        .collect::<String>();
    manifest["name"] = json!(format!("{name}（修復）"));
    fs::write(
        stage.join("avatar.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    let a = load(&stage)?;
    quality::record(&a, &dir)
}

async fn start(
    State(app): State<Arc<Studio>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    UrlPath(source): UrlPath<String>,
    Json(trial): Json<Trial>,
) -> Result<(StatusCode, Json<Value>), Error> {
    if trial.operation == "regenerate" {
        authorize(&app, peer, &headers)?;
    } else {
        authorize_access(&app, peer, &headers)?;
    }
    if !published(&app, &source) {
        return Err(MISSING);
    }
    let manifest = read_json(&app.assets.join(&source).join("avatar.json")).map_err(|_| FAILED)?;
    let opts = options(&app, &source, &manifest);
    let valid = match trial.operation.as_str() {
        "align" => {
            let delta = [trial.left, trial.right, trial.height];
            opts["align"] == true && delta != [0; 3] && delta.iter().all(|n| (-30..=30).contains(n))
        }
        "adjust" => {
            [
                ("neck", trial.neck),
                ("eye_closed", trial.blink),
                ("mouth_open", trial.mouth),
                ("brow", trial.brows),
            ]
            .iter()
            .all(|(role, n)| {
                *n == 0
                    || ((-12..=12).contains(n)
                        && opts["adjust"].as_array().unwrap().iter().any(|r| r == role))
            }) && [trial.neck, trial.blink, trial.mouth, trial.brows]
                .iter()
                .any(|n| *n != 0)
        }
        "regenerate" => opts["targets"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t == &trial.part),
        "garment" | "refit" => opts[&trial.operation] == true,
        _ => false,
    };
    if !valid {
        return Err(INVALID);
    }
    let mut active = app.active.lock().unwrap();
    if active.is_some() {
        return Err(BUSY);
    }
    let id = format!("generated-{:032x}", rand::random::<u128>());
    let dir = app.jobs.join(&id);
    fs::create_dir(&dir).map_err(|_| FAILED)?;
    fs::write(
        dir.join("repair.json"),
        json!({"source":source,"trial":trial,"painted":manifest["portraitRig"].is_string()})
            .to_string(),
    )
    .map_err(|_| FAILED)?;
    *active = Some(id.clone());
    drop(active);
    let response = Json(json!({"id":id}));
    tokio::task::spawn_blocking(move || {
        if let Err(e) = prepare(&app, &id, &source, trial, manifest) {
            eprintln!("trial {id}: {e:#}");
        }
        *app.active.lock().unwrap() = None;
    });
    Ok((StatusCode::ACCEPTED, response))
}

async fn save(
    State(app): State<Arc<Studio>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    UrlPath(id): UrlPath<String>,
) -> Result<Json<Value>, Error> {
    authorize_access(&app, peer, &headers)?;
    tokio::task::spawn_blocking(move || {
        let _lock = app.active.lock().unwrap();
        if _lock.is_some() {
            return Err(BUSY);
        }
        let dir = draft(&app, &id)?;
        if !dir.join("inspection.json").is_file() {
            return Err(INVALID);
        }
        let stage = app.assets.join(".building").join(&id);
        let mut a = load(&stage).map_err(|_| FAILED)?;
        let mut cast = app.cast.write().unwrap();
        let base = a.name.clone();
        for n in 2.. {
            if !cast.iter().any(|other| other.name == a.name) {
                break;
            }
            a.name = format!("{base} ({n})");
        }
        let mut manifest = read_json(&stage.join("avatar.json")).map_err(|_| FAILED)?;
        manifest["name"] = json!(a.name);
        fs::write(
            stage.join("avatar.json"),
            serde_json::to_vec_pretty(&manifest).map_err(|_| FAILED)?,
        )
        .map_err(|_| FAILED)?;
        fs::rename(stage, app.assets.join(&id)).map_err(|_| FAILED)?;
        let response = json!({"id":id,"name":a.name});
        cast.push(a);
        Ok(Json(response))
    })
    .await
    .map_err(|_| FAILED)?
}

async fn discard(
    State(app): State<Arc<Studio>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    UrlPath(id): UrlPath<String>,
) -> Result<StatusCode, Error> {
    authorize_access(&app, peer, &headers)?;
    let active = app.active.lock().unwrap();
    if active.as_ref() == Some(&id) {
        return Err(BUSY);
    }
    let dir = draft(&app, &id)?;
    let stage = app.assets.join(".building").join(id);
    if stage.exists() {
        fs::remove_dir_all(stage).map_err(|_| FAILED)?;
    }
    // Keep the usage record of a paid attempt even when the user rejects it.
    if dir.join("usage.json").is_file() {
        let ledger = app.jobs.join("repair-usage");
        fs::create_dir_all(&ledger).map_err(|_| FAILED)?;
        let name = dir.file_name().unwrap().to_string_lossy();
        fs::rename(dir.join("usage.json"), ledger.join(format!("{name}.json")))
            .map_err(|_| FAILED)?;
    }
    fs::remove_dir_all(dir).map_err(|_| FAILED)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generation::tests::studio;

    #[tokio::test]
    async fn trials_require_access_and_a_separate_paid_confirmation() {
        let app = Arc::new(studio());
        let remote = ConnectInfo("192.168.1.1:8000".parse().unwrap());
        let mut headers = HeaderMap::new();
        assert_eq!(
            review(
                State(app.clone()),
                remote,
                headers.clone(),
                UrlPath("unknown".into())
            )
            .await
            .unwrap_err()
            .0,
            StatusCode::FORBIDDEN
        );
        headers.insert("x-avatar-code", "test-code".parse().unwrap());
        let paid = Trial {
            operation: "regenerate".into(),
            part: "turn_head".into(),
            ..Trial::default()
        };
        assert_eq!(
            start(
                State(app.clone()),
                remote,
                headers.clone(),
                UrlPath("unknown".into()),
                Json(paid)
            )
            .await
            .unwrap_err()
            .0,
            StatusCode::BAD_REQUEST
        );
        for id in [
            "../other",
            "generated-../../x",
            "generated-00000000000000000000000000000000",
        ] {
            assert_eq!(
                discard(
                    State(app.clone()),
                    remote,
                    headers.clone(),
                    UrlPath(id.into())
                )
                .await
                .unwrap_err()
                .0,
                StatusCode::NOT_FOUND
            );
        }
    }

    #[tokio::test]
    async fn review_does_not_publish_until_save_and_keeps_source_intact() {
        let root = std::env::temp_dir().join(format!("trial-{:032x}", rand::random::<u128>()));
        let mut app = studio();
        app.assets = root.join("assets");
        app.jobs = root.join("jobs");
        app.generation_enabled = false;
        fs::create_dir_all(&app.jobs).unwrap();
        let name = "generated-6d36be2adea96a535540fdea0addd696";
        let input = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(name);
        let source = app.assets.join(name);
        fs::create_dir_all(source.join("parts")).unwrap();
        fs::copy(input.join("avatar.json"), source.join("avatar.json")).unwrap();
        let original = read_json(&source.join("avatar.json")).unwrap();
        for path in transfer::images(&original).unwrap() {
            fs::copy(input.join(path), source.join(path)).unwrap();
        }
        app.cast.write().unwrap().push(load(&source).unwrap());
        let app = Arc::new(app);
        let peer = ConnectInfo("127.0.0.1:3000".parse().unwrap());
        let mut headers = HeaderMap::new();
        headers.insert("host", "localhost:8090".parse().unwrap());
        let trial = Trial {
            operation: "adjust".into(),
            blink: 2,
            ..Trial::default()
        };
        let (_, Json(reply)) = start(
            State(app.clone()),
            peer,
            headers.clone(),
            UrlPath(name.into()),
            Json(trial),
        )
        .await
        .unwrap();
        let id = reply["id"].as_str().unwrap().to_owned();
        while app.active.lock().unwrap().is_some() {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        let Json(report) = review(
            State(app.clone()),
            peer,
            headers.clone(),
            UrlPath(id.clone()),
        )
        .await
        .unwrap();
        assert_eq!(report["state"], "ready");
        assert_eq!(report["source"], name);
        assert_eq!(report["columns"], 13);
        assert!(report["image"].as_str().unwrap().starts_with("/9j/"));
        assert!(!app.assets.join(&id).exists());
        assert_eq!(app.cast.read().unwrap().len(), 1);
        let Json(saved) = save(
            State(app.clone()),
            peer,
            headers.clone(),
            UrlPath(id.clone()),
        )
        .await
        .unwrap();
        assert_eq!(saved["id"], id);
        assert!(load(&app.assets.join(&id)).is_ok());
        assert_eq!(app.cast.read().unwrap().len(), 2);
        assert!(
            discard(State(app.clone()), peer, headers, UrlPath(id))
                .await
                .is_err()
        );
        assert_eq!(read_json(&source.join("avatar.json")).unwrap(), original);
        fs::remove_dir_all(root).unwrap();
    }
}
