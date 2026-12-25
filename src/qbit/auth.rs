use crate::{config, squire};
use actix_web::{HttpRequest, HttpResponse, web};
use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
};
use utoipa::ToSchema;
use uuid::Uuid;

/// Active `SID` cookies issued by the wrapper's login endpoint.
#[derive(Clone, Default)]
pub struct Sessions(Arc<Mutex<HashSet<String>>>);

#[derive(ToSchema, Clone, serde::Serialize, serde::Deserialize)]
pub struct LoginForm {
    #[serde(default)]
    username: String,
    #[serde(default)]
    password: String,
}

/// Auth is enforced only when qBittorrent credentials are configured.
fn enabled(config: &config::env::Config) -> bool {
    !config.qbit_username.is_empty() && !config.qbit_password.is_empty()
}

/// qBittorrent answers unauthenticated calls with 403, which makes *arr log in again.
#[allow(clippy::result_large_err)]
pub fn guard(
    req: &HttpRequest,
    config: &config::env::Config,
    sessions: &Sessions,
) -> Result<(), HttpResponse> {
    if !enabled(config) {
        return Ok(());
    }
    let valid = req
        .cookie("SID")
        .is_some_and(|c| sessions.0.lock().is_ok_and(|s| s.contains(c.value())));
    if valid {
        Ok(())
    } else {
        Err(HttpResponse::Forbidden().body("Forbidden"))
    }
}

pub async fn login(
    form: web::Form<LoginForm>,
    config: web::Data<config::env::Config>,
    sessions: web::Data<Sessions>,
) -> HttpResponse {
    if enabled(&config)
        && !(squire::misc::constant_time_eq(&form.username, &config.qbit_username)
        && squire::misc::constant_time_eq(&form.password, &config.qbit_password))
    {
        return HttpResponse::Ok().body("Fails.");
    }
    let sid = Uuid::new_v4().to_string();
    if let Ok(mut set) = sessions.0.lock() {
        if set.len() >= 256 {
            set.clear(); // crude cap so sessions can't grow unbounded
        }
        set.insert(sid.clone());
    }
    HttpResponse::Ok()
        .insert_header(("Set-Cookie", format!("SID={sid}; Path=/; HttpOnly; SameSite=Lax")))
        .body("Ok.")
}

pub async fn logout(req: HttpRequest, sessions: web::Data<Sessions>) -> HttpResponse {
    if let (Some(c), Ok(mut set)) = (req.cookie("SID"), sessions.0.lock()) {
        set.remove(c.value());
    }
    HttpResponse::Ok().body("Ok.")
}
