use crate::{
    api, config, database, squire,
    qbit::{
        auth::{Sessions, guard},
        form,
        paths::Roots,
        upstream::{self, content_type, send},
    },
};
use actix_web::{HttpRequest, HttpResponse, http::Method, web};
use reqwest::Client;
use serde_json::{Value, json};
use std::path::Path;
use uuid::Uuid;

/// Endpoints Sonarr/Radarr use. Anything else is not exposed.
const ALLOWED: &[&str] = &[
    "app/webapiVersion", "app/version", "app/preferences",
    "torrents/files", "torrents/properties", "torrents/categories",
    "torrents/createCategory", "torrents/editCategory", "torrents/setCategory",
    "torrents/setShareLimits", "torrents/topPrio", "torrents/addTags",
    "torrents/pause", "torrents/resume", "torrents/stop", "torrents/start",
];

/// qBittorrent's default save path, constrained to the translated root.
async fn default_save(client: &Client, config: &config::env::Config, roots: &Roots) -> String {
    let saved = match client.get(upstream::url(config, "app/preferences", "")).send().await {
        Ok(r) => r.json::<Value>().await.ok().and_then(|v| v["save_path"].as_str().map(String::from)),
        Err(_) => None,
    };
    saved
        .map(|p| p.trim_end_matches('/').to_string())
        .filter(|p| roots.in_qbit(p))
        .unwrap_or_else(|| roots.qbit.clone())
}

/// Generic proxy for the allowlisted endpoints (paths rewritten both ways).
pub async fn proxy(
    req: HttpRequest,
    body: web::Bytes,
    tail: web::Path<String>,
    config: web::Data<config::env::Config>,
    sessions: web::Data<Sessions>,
) -> HttpResponse {
    if let Err(e) = guard(&req, &config, &sessions) {
        return e;
    }
    let tail = tail.into_inner();
    if !ALLOWED.contains(&tail.as_str()) {
        return HttpResponse::NotFound().body("Endpoint not supported");
    }
    let client = match squire::qb::client(&config).await {
        Ok(c) => c,
        Err(e) => return e,
    };
    let roots = Roots::new();
    let request = if req.method() == Method::GET {
        client.get(upstream::url(&config, &tail, req.query_string()))
    } else {
        let ct = content_type(&req);
        let payload = form::remap_form(&body, &ct, &roots);
        client
            .post(upstream::url(&config, &tail, req.query_string()))
            .header(reqwest::header::CONTENT_TYPE, ct)
            .body(payload)
    };
    match send(request).await {
        Ok(mut up) => {
            if let Some(mut v) = up.json() {
                roots.rewrite(&mut v);
                up.set_json(&v);
            }
            up.into_response()
        }
        Err(e) => e,
    }
}

/// Holds back completion until RuTorrent has rsynced the files to Machine B.
fn gate(item: &mut Value, entry: Option<&config::settings::RsyncTrack>) {
    use config::settings::Status::*;
    let Some(obj) = item.as_object_mut() else { return };
    let complete = obj.get("progress").and_then(Value::as_f64).unwrap_or(0.0) >= 1.0;
    let state = match entry.map(|e| &e.status) {
        Some(Transferred | DownloadComplete) => return,
        Some(CopyError | Failed) => "error",
        Some(Copying | Completed) => "downloading",
        // qBit finished but the worker hasn't started rsync yet (or hasn't seen it).
        Some(Downloading(_)) | None if complete => "downloading",
        _ => return,
    };
    let left = obj.get("amount_left").and_then(Value::as_i64).unwrap_or(0).max(1);
    obj.insert("state".into(), json!(state));
    obj.insert("progress".into(), json!(0.999_999));
    obj.insert("amount_left".into(), json!(left));
}

pub async fn info(
    req: HttpRequest,
    config: web::Data<config::env::Config>,
    db: web::Data<config::settings::DBConnection>,
    sessions: web::Data<Sessions>,
) -> HttpResponse {
    if let Err(e) = guard(&req, &config, &sessions) {
        return e;
    }
    let client = match squire::qb::client(&config).await {
        Ok(c) => c,
        Err(e) => return e,
    };
    let roots = Roots::new();
    let mut up = match send(client.get(upstream::url(&config, "torrents/info", req.query_string()))).await {
        Ok(u) => u,
        Err(e) => return e,
    };
    if let Some(mut value) = up.json() {
        let tracked = db.lock().map(|conn| database::db::load_all(&conn)).unwrap_or_default();
        if let Some(items) = value.as_array_mut() {
            for item in items {
                let hash = item["hash"].as_str().unwrap_or("").to_string();
                gate(item, tracked.get(&hash));
            }
        }
        roots.rewrite(&mut value);
        up.set_json(&value);
    }
    up.into_response()
}

pub async fn add(
    req: HttpRequest,
    body: web::Bytes,
    pending: web::Data<config::settings::PendingMap>,
    config: web::Data<config::env::Config>,
    db: web::Data<config::settings::DBConnection>,
    sessions: web::Data<Sessions>,
) -> HttpResponse {
    if let Err(e) = guard(&req, &config, &sessions) {
        return e;
    }
    let (host, user, remote_root) = (
        config::defaults::default_host(),
        config::defaults::default_username(),
        config::defaults::default_path(),
    );
    if host.is_empty() || user.is_empty() || remote_root.is_empty() {
        return HttpResponse::ServiceUnavailable()
            .body("remote_host, remote_user and remote_path must be configured on RuTorrent");
    }
    let client = match squire::qb::client(&config).await {
        Ok(c) => c,
        Err(e) => return e,
    };
    let roots = Roots::new();
    let tag = Uuid::new_v4().to_string();
    let default = default_save(&client, &config, &roots).await;
    let added = match form::rewrite_add(&body, &content_type(&req), &default, &roots, &tag) {
        Ok(a) => a,
        Err(e) => return HttpResponse::BadRequest().body(e),
    };

    // rsync appends basename(save_path) to remote_path, so remote_path is the mapped parent.
    let remote_path = Path::new(&added.save_path)
        .parent()
        .and_then(|p| p.to_str())
        .map(|p| roots.to_arr(p))
        .unwrap_or(remote_root);
    let item = api::schema::PutTorrentRequest {
        url: added.source,
        name: None,
        hash: None,
        trackers: None,
        save_path: added.save_path,
        remote_host: host,
        remote_username: user,
        remote_path,
        rsync_timeout: config::defaults::default_timeout(),
        // *arr must still see the torrent (and its files) after the copy; it deletes after import.
        delete_after_copy: false,
    };

    // Register BEFORE adding so the worker can never auto-track it as download-only.
    pending.write().await.insert(tag.clone(), item.clone());
    if let Ok(conn) = db.lock() {
        database::db::upsert_pending(&conn, &tag, &item);
    }

    let request = client
        .post(upstream::url(&config, "torrents/add", ""))
        .header(reqwest::header::CONTENT_TYPE, added.content_type)
        .body(added.body);
    match send(request).await {
        Ok(up) if up.is_ok() => HttpResponse::Ok().body("Ok."),
        outcome => {
            pending.write().await.remove(&tag);
            if let Ok(conn) = db.lock() {
                database::db::remove_pending(&conn, &tag);
            }
            outcome.map(|u| u.into_response()).unwrap_or_else(|e| e)
        }
    }
}

pub async fn delete(
    req: HttpRequest,
    body: web::Bytes,
    config: web::Data<config::env::Config>,
    db: web::Data<config::settings::DBConnection>,
    sessions: web::Data<Sessions>,
) -> HttpResponse {
    if let Err(e) = guard(&req, &config, &sessions) {
        return e;
    }
    let client = match squire::qb::client(&config).await {
        Ok(c) => c,
        Err(e) => return e,
    };
    let roots = Roots::new();
    let hashes: Vec<String> = form::form_value(&body, "hashes")
        .unwrap_or_default()
        .split('|')
        .map(|h| h.trim().to_lowercase())
        .filter(|h| !h.is_empty() && h != "all")
        .collect();
    let dirs: Vec<String> = db
        .lock()
        .map(|conn| {
            hashes
                .iter()
                .filter_map(|h| database::db::load_one(&conn, h))
                .map(|e| e.put_item.save_path)
                .collect()
        })
        .unwrap_or_default();

    let request = client
        .post(upstream::url(&config, "torrents/delete", ""))
        .header(reqwest::header::CONTENT_TYPE, content_type(&req))
        .body(body);
    let up = match send(request).await {
        Ok(u) => u,
        Err(e) => return e,
    };
    if up.is_ok() {
        // Drop state so a re-grab of the same hash is tracked (and rsynced) afresh.
        if let Ok(conn) = db.lock() {
            hashes.iter().for_each(|h| database::db::remove(&conn, h));
        }
        // Remove the now-empty per-torrent wrapper dir (remove_dir fails if non-empty).
        for dir in dirs.iter().filter(|d| roots.in_qbit(d) && d.trim_end_matches('/') != roots.qbit) {
            let _ = std::fs::remove_dir(dir);
        }
    }
    up.into_response()
}
