//! Only serve the worker's small, accepted layer previews. A LAN browser can
//! reload a job without saving its paid generation code or putting it in URLs.
use super::{Error, Studio, authorize_access, job_path};
use axum::{
    extract::{ConnectInfo, Path as UrlPath, State},
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
};
use std::{fs, net::SocketAddr, path::Path, sync::Arc};

const NOT_FOUND: Error = (StatusCode::NOT_FOUND, "パーツが見つかりません。");

pub(super) fn grant(dir: &Path, id: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    let secret = format!("{:032x}", rand::random::<u128>());
    if fs::write(dir.join("preview-token"), &secret).is_ok() {
        let cookie = format!(
            "shigusa_preview={secret}; Path=/api/generation/{id}; HttpOnly; SameSite=Strict"
        );
        headers.insert(header::SET_COOKIE, cookie.parse().unwrap());
    }
    headers
}

pub(super) fn allowed(app: &Studio, dir: &Path, peer: SocketAddr, headers: &HeaderMap) -> bool {
    if authorize_access(app, peer, headers).is_ok() {
        return true;
    }
    let Some(token) = headers
        .get(header::COOKIE)
        .and_then(|h| h.to_str().ok())
        .and_then(|s| {
            s.split(';')
                .find_map(|v| v.trim().strip_prefix("shigusa_preview="))
        })
        .filter(|s| s.len() == 32)
    else {
        return false;
    };
    fs::read_to_string(dir.join("preview-token")).is_ok_and(|secret| secret == token)
}

fn valid(key: &str) -> bool {
    !key.is_empty() && key.len() <= 48 && key.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
}

pub(super) fn list(dir: &Path) -> Vec<String> {
    let Ok(files) = fs::read_dir(dir.join("thumbnails")) else {
        return Vec::new();
    };
    let mut parts: Vec<_> = files
        .flatten()
        .filter_map(|file| {
            let name = file.file_name().into_string().ok()?;
            let key = name.strip_suffix(".png")?;
            if !valid(key) || !file.file_type().ok()?.is_file() {
                return None;
            }
            Some((file.metadata().ok()?.modified().ok()?, key.to_owned()))
        })
        .collect();
    parts.sort_unstable_by(|a, b| b.cmp(a));
    parts.into_iter().map(|(_, name)| name).collect()
}

pub(super) async fn inspection(
    State(app): State<Arc<Studio>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    UrlPath(id): UrlPath<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, Error> {
    let dir = job_path(&app, &id)?;
    if !allowed(&app, &dir, peer, &headers) || !app.assets.join(id).is_dir() {
        return Err(NOT_FOUND);
    }
    let bytes = fs::read(dir.join("inspection.jpg")).map_err(|_| NOT_FOUND)?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/jpeg"),
            (header::CACHE_CONTROL, "private, no-store"),
        ],
        bytes,
    ))
}

pub(super) async fn image(
    State(app): State<Arc<Studio>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    UrlPath((id, key)): UrlPath<(String, String)>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, Error> {
    let dir = job_path(&app, &id)?;
    if !valid(&key) || !allowed(&app, &dir, peer, &headers) {
        return Err(NOT_FOUND);
    }
    let path = dir.join("thumbnails").join(format!("{key}.png"));
    if !fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
        return Err(NOT_FOUND);
    }
    let bytes = fs::read(path).map_err(|_| NOT_FOUND)?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "private, no-store"),
        ],
        bytes,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generation::tests::studio;
    use axum::body::to_bytes;

    #[tokio::test]
    async fn serves_only_finished_thumbnails_to_the_authorized_browser() {
        let mut app = studio();
        app.jobs = std::env::temp_dir().join(format!("shigusa-{:032x}", rand::random::<u128>()));
        let id = format!("generated-{:032x}", 7);
        let dir = app.jobs.join(&id);
        fs::create_dir_all(dir.join("thumbnails")).unwrap();
        fs::write(dir.join("request.json"), "{}").unwrap();
        fs::write(dir.join("input.png"), "original").unwrap();
        fs::write(dir.join("thumbnails/eye_line.tmp"), "partial").unwrap();
        fs::write(dir.join("thumbnails/hair_front.png"), "thumbnail").unwrap();
        assert_eq!(list(&dir), ["hair_front"]);

        let app = Arc::new(app);
        let peer = ConnectInfo("192.168.1.2:8000".parse().unwrap());
        let fetch = |headers, key: &str| {
            image(
                State(app.clone()),
                peer,
                UrlPath((id.clone(), key.to_owned())),
                headers,
            )
        };
        let mut headers = HeaderMap::new();
        assert!(fetch(headers.clone(), "hair_front").await.is_err());
        let grant = grant(&dir, &id);
        let cookie = grant[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap();
        headers.insert(header::COOKIE, cookie.parse().unwrap());
        assert!(fetch(headers.clone(), "../input").await.is_err());
        assert!(fetch(headers.clone(), "eye_line").await.is_err());
        assert!(!allowed(&app, &app.jobs, peer.0, &headers));
        assert!(authorize_access(&app, peer.0, &headers).is_err());
        let res = fetch(headers, "hair_front").await.unwrap().into_response();
        assert_eq!(res.headers()[header::CONTENT_TYPE], "image/png");
        assert_eq!(
            &to_bytes(res.into_body(), 128).await.unwrap()[..],
            b"thumbnail"
        );
        fs::remove_dir_all(&app.jobs).unwrap();
    }
}
