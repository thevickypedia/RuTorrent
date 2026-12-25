use crate::config;
use actix_web::HttpResponse;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use serde_json::Value;

/// Sends a GET request to the qBittorrent API and parses the JSON response.
///
/// # Arguments
///
/// * `client` - The HTTP client used to perform the request
/// * `url` - The full API endpoint URL
///
/// # Returns
///
/// * `Some(Value)` - Parsed JSON response if the request succeeds
/// * `None` - If the request fails or the response cannot be parsed
pub async fn qb_get(client: &Client, url: String) -> Option<Value> {
    match client.get(&url).send().await {
        Ok(r) => r.json().await.ok(),
        Err(e) => {
            log::warn!("qB GET error: {}", e);
            None
        }
    }
}

/// Creates an authenticated HTTP client for interacting with the qBittorrent Web API.
///
/// # Arguments
///
/// * `config` - Reference to the `Config` object.
///
/// # Returns
///
/// * `Ok(Client)` - A configured and authenticated [`Client`] ready
///   for subsequent API requests.
/// * `Err(HttpResponse)` - Returned if the authentication request fails or
///   the server responds with an error.
///
/// # Notes
///
/// - Cookies are persisted in the client to maintain the authenticated session.
/// - The function assumes the qBittorrent Web API is reachable at the given `qbit_url`.
pub async fn client(config: &config::env::Config) -> Result<Client, HttpResponse> {
    let client = Client::builder()
        .cookie_store(true)
        .timeout(Duration::from_secs(config.qbit_timeout))
        .build()
        .unwrap();

    let request = client.post(format!("{}/api/v2/auth/login", config.qbit_url));

    let request = if config.qbit_username.is_empty() || config.qbit_password.is_empty() {
        request
    } else {
        request.form(&[
            ("username", config.qbit_username.as_str()),
            ("password", config.qbit_password.as_str()),
        ])
    };

    let resp = request.send().await;
    handle_response(resp, ResponseContext::Login).await?;

    Ok(client)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseContext {
    Login,
    AddTorrent,
    DeleteTorrent,
    PauseResumeTorrent,
}

impl ResponseContext {
    pub fn as_str(&self) -> &'static str {
        match self {
            ResponseContext::Login => "LOGIN",
            ResponseContext::AddTorrent => "ADD Torrent",
            ResponseContext::DeleteTorrent => "DELETE Torrent",
            ResponseContext::PauseResumeTorrent => "PAUSE/RESUME Torrent",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
pub struct Tracker {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub hash: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub progress: f64,
    #[serde(default)]
    pub magnet_uri: String,
    #[serde(default)]
    pub save_path: String,
    #[serde(default)]
    pub tags: String,
}

pub fn parse_tracker(value: &serde_json::Value) -> Tracker {
    let get = |field: &str| value.get(field);
    Tracker {
        name: get("name")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default(),
        hash: get("hash")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default(),
        state: get("state")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default(),
        progress: get("progress")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default(),
        magnet_uri: get("magnet_uri")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default(),
        save_path: get("save_path")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default(),
        tags: get("tags")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default(),
    }
}

/// Handles and validates an HTTP response from the qBittorrent Web API.
///
/// # Arguments
///
/// * `resp` - The result of an HTTP request, containing either a [`reqwest::Response`]
///   or a [`reqwest::Error`]
/// * `context` - A string describing the request context (used for logging)
///
/// # Returns
///
/// * `Ok(())` - If the response indicates success according to HTTP status
///   and qBittorrent's response contract
/// * `Err(HttpResponse)` - Returned if the request fails, the HTTP status is not successful,
///   or the response body does not match the expected success format
///
/// # Notes
///
/// - Treats any non-success HTTP status as an internal server error.
/// - qBittorrent considers a request successful if the body is empty or equals `"Ok."`.
pub async fn handle_response(
    resp: Result<reqwest::Response, reqwest::Error>,
    context: ResponseContext,
) -> Result<(), HttpResponse> {
    match resp {
        Ok(r) => {
            let status = r.status();
            let body = r.text().await.unwrap_or_default();

            if context == ResponseContext::Login && body.trim() == "Fails." {
                log::error!("qBit authentication failed: {}", body);
                return Err(HttpResponse::ServiceUnavailable()
                    .body("qBittorrent rejected the login; check qbit_username/qbit_password"));
            } else if context == ResponseContext::Login {
                log::debug!("{} -> HTTP {} body: {:?}", context.as_str(), status, body);
            } else {
                log::info!("{} -> HTTP {} body: {:?}", context.as_str(), status, body);
            }

            if !status.is_success() {
                return Err(HttpResponse::ServiceUnavailable().body(body));
            }

            // qBittorrent success contract
            if !body.trim().is_empty() && body.to_uppercase().contains("OK") {
                return Err(HttpResponse::BadRequest().body(body));
            }

            Ok(())
        }
        Err(e) => {
            log::error!("{} request failed: {}", context.as_str(), e);
            Err(HttpResponse::ServiceUnavailable().body(format!(
                "{} request failed: {}",
                context.as_str(),
                e
            )))
        }
    }
}

/// Converts `HttpResponse` object into a `String` object.
pub async fn error_text(resp: HttpResponse) -> String {
    let status = resp.status();
    let body = actix_web::body::to_bytes(resp.into_body())
        .await
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    if body.is_empty() {
        status.to_string()
    } else {
        format!("{status} - {body}")
    }
}
