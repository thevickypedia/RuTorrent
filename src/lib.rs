#![allow(rustdoc::bare_urls)]
#![doc = include_str!("../README.md")]
extern crate core;

use actix_web::{App, HttpServer, web};
use std::sync::Arc;
use tokio::sync::RwLock;

mod api;
mod config;
mod database;
mod notifier;
mod output;
mod search;
mod squire;
mod swagger;
mod vpn;
mod qbit;

use output::display;

/// Contains entrypoint and initializer settings to trigger the asynchronous `HTTPServer`
///
/// # Examples
///
/// ```no_run
/// #[actix_rt::main]
/// async fn main() -> std::io::Result<()> {
///    rutorrent::start().await
/// }
/// ```
pub async fn start() -> std::io::Result<()> {
    let metadata = config::constant::build_info();
    let cli_args = squire::parser::arguments(&metadata);
    if cli_args.read_db {
        let _ = database::squire::print_content();
        return Ok(());
    }

    squire::misc::load_env_file(cli_args.env_file);
    let config = config::env::Config::new();
    output::logger::init_logger(&config, &metadata);

    // logout_vpn flag will only be set when the initialization was done by RuTorrent
    let mut logout_vpn = false;
    if !config.mullvad_account_number.is_empty() {
        match vpn::connect::login(&config.mullvad_account_number).await {
            Ok(response) => {
                log::info!("{}", response);
                if config.mullvad_auto_logout {
                    logout_vpn = true;
                    warning!("Mullvad auto logout is set to true. This feature will disable VPN and revoke the device upon termination.")
                }
            },
            Err(e) => {
                log::error!("{}", e);
            }
        }
    }

    let db_conn = database::db::open();
    let initial_pending = database::db::load_pending(&db_conn);
    log::info!(
        "Loaded {} pending entries from database",
        initial_pending.len()
    );
    let pending: config::settings::PendingMap = Arc::new(RwLock::new(initial_pending));

    let client = match squire::qb::client(&config).await {
        Ok(client) => client,
        Err(_) => {
            if logout_vpn {
                vpn::connect::logout().await;
            }
            error!("Failed to authenticate qBittorrent");
        }
    };
    let db_conn = Arc::new(std::sync::Mutex::new(db_conn));
    squire::background::spawn_worker(client, pending.clone(), config.clone(), db_conn.clone());

    let host = config.host.clone();
    let port = config.port;
    let workers = config.workers;
    let qbit_sessions = qbit::auth::Sessions::default();

    log::info!(
        "Starting server on: http://{}:{} with {} workers",
        host,
        port,
        workers
    );

    let resp = HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pending.clone()))
            .app_data(web::Data::new(config.clone()))
            .app_data(web::Data::new(db_conn.clone()))
            .app_data(web::Data::new(metadata.clone()))
            .app_data(web::Data::new(qbit_sessions.clone()))
            .app_data(web::PayloadConfig::new(32 * 1024 * 1024))
            // API
            .route("/status", web::get().to(api::base::status))
            .route("/health", web::get().to(api::base::status))
            .route("/version", web::get().to(api::base::version))
            // Hints
            .route("/hints", web::get().to(api::hints::get))
            .route("/hints", web::patch().to(api::hints::patch))
            .route("/hints", web::put().to(api::hints::put))
            .route("/hints", web::delete().to(api::hints::delete))
            // Search
            .route("/search", web::get().to(api::search::torrents))
            .route("/categories", web::get().to(api::search::category))
            // Torrent
            .route("/torrent", web::get().to(api::torrent::get))
            .route("/torrent", web::put().to(api::torrent::put))
            .route("/torrent", web::delete().to(api::torrent::delete))
            .route("/torrent", web::post().to(api::torrent::retry))
            .route("/torrent", web::patch().to(api::torrent::pause))
            // qBittorrent v2 API compatibility (Sonarr/Radarr)
            .route("/api/v2/auth/login", web::post().to(qbit::auth::login))
            .route("/api/v2/auth/logout", web::post().to(qbit::auth::logout))
            .route("/api/v2/torrents/add", web::post().to(qbit::handlers::add))
            .route("/api/v2/torrents/info", web::get().to(qbit::handlers::info))
            .route("/api/v2/torrents/delete", web::post().to(qbit::handlers::delete))
            .route("/api/v2/{tail:.*}", web::route().to(qbit::handlers::proxy))
            // VPN
            .route("/vpn", web::get().to(api::vpn::get))
            .route("/vpn", web::post().to(api::vpn::connect))
            .route("/vpn", web::delete().to(api::vpn::disconnect))
            .route("/vpn", web::patch().to(api::vpn::feature))
            // UI
            .route("/swagger", web::get().to(swagger::openapi::redirector))
            .route("/ui", web::get().to(swagger::openapi::redirector))
            .route("/authenticator", web::post().to(swagger::ui::authenticator))
            .route("/", web::get().to(swagger::ui::index_page))
            .service(swagger::openapi::service())
    })
    .bind((host, port))?
    .workers(workers)
    .run()
    .await;
    if logout_vpn {
        vpn::connect::logout().await;
    }
    resp
}
