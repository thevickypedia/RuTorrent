use sha2::{Digest, Sha256, Sha512};
use crate::{config, database, squire};
use actix_web::{HttpRequest, HttpResponse, Responder, web};
use actix_web::cookie::{Cookie, time::OffsetDateTime};
use base64::{Engine as _, engine::general_purpose};
use serde_json::json;
use rand::Rng;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD};

/// API endpoint to render the UI.
///
/// # Arguments
///
/// * `config` - Reference to the `Config` object.
///
/// #### Status
/// * `200`: HTML content of the index page.
/// * `501`: Username or password not set on server side.
///
/// # Returns
///
/// Returns the HTTPResponse with `Content-Type` header set to `text/html` and `body` as content of the HTML file.
pub async fn index_page(config: web::Data<config::env::Config>) -> impl Responder {
    if config.username.is_empty() || config.password.is_empty() {
        log::warn!("Username and password are required to access the UI");
        return HttpResponse::NotImplemented().finish();
    }
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(include_str!("../templates/index.html"))
}

/// Helper function to base64 decode the header string.
///
/// # Arguments
///
/// * `value` - Base64 encoded string to decode.
///
/// # Returns
///
/// Returns the decoded string if successful, otherwise an error.
fn base64_decode(value: &str) -> Result<String, Box<dyn std::error::Error>> {
    let decoded = general_purpose::STANDARD.decode(value)?;
    let result = String::from_utf8(decoded)?;
    Ok(result)
}

/// Validate the `Bearer` token.
///
/// # Arguments
///
/// * `token` - Incoming token to validate.
/// * `config` - Reference to the `Config` object.
///
/// # Returns
///
/// Returns a boolean flag to indicate validity.
pub fn validate_bearer_token(token: &str, config: &config::env::Config) -> bool {
    let decoded = match base64_decode(token) {
        Ok(decoded_) => decoded_,
        Err(err) => {
            log::warn!("{}", err);
            return false
        }
    };
    let auth_parts = decoded.splitn(3, ',').collect::<Vec<&str>>();
    if auth_parts.len() != 3 {
        log::warn!(
            "Expected three Authorization header values, received {:?}",
            auth_parts
        );
        return false
    }
    let username = auth_parts[0].to_string();
    let signature = auth_parts[1].to_string();
    let timestamp = auth_parts[2].to_string();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    match timestamp.parse::<i64>() {
        Ok(ts) if (now - ts).abs() <= 60 => {}
        _ => {
            log::warn!("Bearer token timestamp outside the allowed window");
            return false;
        }
    }
    if squire::misc::constant_time_eq(&username, &config.username) {
        let message = format!("{}{}{}", config.username, config.password, timestamp);
        let hash = Sha512::digest(message.as_bytes());
        let expected_signature: String = hash
            .iter()
            .map(|byte| format!("{:02x}", byte))
            .collect();
        if squire::misc::constant_time_eq(&expected_signature, &signature) {
            return true
        }
    }
    false
}

/// Generates a cryptographically random session token.
///
/// # Arguments
///
/// * `nbytes` - Number of random bytes to provide entropy.
///
/// # Returns
///
/// Returns the session token as a string.
fn token_urlsafe(nbytes: usize) -> String {
    let mut bytes = vec![0u8; nbytes];
    rand::rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

/// API endpoint to authenticate the UI.
///
/// # Arguments
///
/// * `request` - Reference to the `HttpRequest` object.
/// * `config` - Reference to the `Config` object.
///
/// #### Status
/// * `200`: Successfully authenticated with JSON object as `{"apikey": "ApiKeyValue"}`
/// * `401`: Invalid credentials or missing authorization header.
/// * `501`: Username or password not set on server side.
///
/// # Returns
///
/// Returns an `HttpResponse` object with the apikey if successful.
pub async fn authenticator(
    request: HttpRequest,
    db_connection: web::Data<config::settings::DBConnection>,
    config: web::Data<config::env::Config>,
) -> impl Responder {
    if config.username.is_empty() || config.password.is_empty() {
        log::warn!("Username and password are required to authenticate the UI");
        return HttpResponse::NotImplemented().finish();
    }
    let auth_header = match request.headers().get("Authorization") {
        Some(head) => head,
        None => {
            log::warn!("No Authorization Header received");
            return HttpResponse::Unauthorized().finish();
        }
    };
    let auth_header = match auth_header.to_str() {
        Ok(header) => header,
        Err(err) => {
            log::warn!("{}", err);
            return HttpResponse::Unauthorized().finish();
        }
    };
    let encoded = match auth_header.strip_prefix("Bearer ") {
        Some(value) => value,
        None => {
            log::warn!("Authorization header missing Bearer prefix");
            return HttpResponse::Unauthorized().finish();
        }
    };
    if validate_bearer_token(encoded, &config) {
        let session_token = token_urlsafe(32);
        let Ok(conn) = db_connection.lock() else {
            log::error!("Failed to lock database connection");
            return HttpResponse::InternalServerError().finish()
        };
        let session_hash = Sha256::digest(session_token.as_bytes());
        return match database::db::insert_session(&conn, &session_hash, config.session_timeout as i64) {
            Ok(_) => {
                let secure = request.connection_info().scheme() == "https";
                let duration = actix_web::cookie::time::Duration::seconds(config.session_timeout as i64);
                let expires_at = OffsetDateTime::now_utc() + duration;
                let cookie = Cookie::build("session_token", session_token.clone())
                    .http_only(true)
                    .secure(secure)
                    .expires(expires_at)
                    .max_age(duration)
                    .same_site(actix_web::cookie::SameSite::Strict)
                    .path("/")
                    .finish();
                HttpResponse::Ok().cookie(cookie).json(json!({ "expires_at": expires_at.unix_timestamp() }))
            }
            Err(err) => {
                log::error!("Database error: {}", err);
                HttpResponse::InternalServerError().finish()
            }
        }
    }
    log::warn!("Username and password do not match");
    HttpResponse::Unauthorized().finish()
}

/// API endpoint to deauthenticate the UI.
///
/// # Arguments
///
/// * `request` - Reference to the `HttpRequest` object.
/// * `db_connection` - Database connection used to persist status transitions.
///
/// #### Status
/// * `200`: Successfully deauthenticated.
/// * `401`: Invalid credentials or missing authorization header.
/// * `500`: Server failed look up the database.
///
/// # Returns
///
/// Returns an `HttpResponse` object.
pub async fn deauthenticate(
    request: HttpRequest,
    db_connection: web::Data<config::settings::DBConnection>,
) -> impl Responder {
    let Some(cookie) = request.cookie("session_token") else {
        return HttpResponse::Unauthorized().finish();
    };
    let token_hash = Sha256::digest(cookie.value().as_bytes());
    let Ok(conn) = db_connection.lock() else {
        log::error!("Failed to lock database connection");
        return HttpResponse::InternalServerError().finish();
    };
    match database::db::delete_session(&conn, &token_hash) {
        Ok(_) => {
            log::info!("Session cleared");
            let mut removal = Cookie::build("session_token", "")
                .path("/")
                .http_only(true)
                .same_site(actix_web::cookie::SameSite::Strict)
                .finish();
            removal.make_removal();
            HttpResponse::Ok().cookie(removal).finish()
        }
        Err(err) => {
            log::error!("Database error: {}", err);
            HttpResponse::InternalServerError().finish()
        }
    }
}
