#![allow(rustdoc::bare_urls)]
#![doc = include_str!("../README.md")]
extern crate core;

use actix_web::{web, App, HttpServer};
use std::sync::Arc;
use rusqlite::Connection;
use tokio::sync::RwLock;
use tokio::time::{sleep, Duration};

mod api;
mod config;
mod database;
mod notifier;
mod output;
mod search;
mod squire;
mod swagger;
mod vpn;

use output::display;

/// Run startup validations and raise warnings if necessary.
///
/// # Arguments
///
/// * `config` - Reference to the `Config` object.
///
/// # Notes
///
/// - If qbit is running remotely; since rsync requires downloaded content to be accessible locally.
/// - If tor url has been set.
fn qbit_tor_startup_warnings(config: &config::env::Config) {
    if !config.qbit_url.contains("0.0.0.0")
        && !config.qbit_url.contains("localhost")
        && !config.qbit_url.contains("127.0.0.1")
        && !config.qbit_url.contains("qbittorrent")
    {
        // NOTE: Since QBitTorrentAPI does not have a built-in callback function,
        // the current process monitors ongoing downloads and then triggers rsync
        // This requires both QBitTorrent and RuTorrent to run on the same device
        warning!(
                "qbit_url appears to be a remote location. This will invalidate the rsync callback."
            );
    }
    if !config.tor_url.is_empty() {
        warning!("Using tor network at: '{}'\nRefer https://support.torproject.org/faq/staying-anonymous/", config.tor_url);
    }
}

/// Delete all sessions in the database.
///
/// # Arguments
///
/// * `db_conn` - Active SQLite database connection.
fn clear_all_sessions(db_conn: &Connection) {
    match database::db::clear_all_sessions(db_conn) {
        Ok(count) => log::info!("Cleared {} session(s) from session_manager", count),
        Err(rusqlite::Error::QueryReturnedNoRows) => {}
        Err(err) => log::error!("Failed to clear sessions: {:?}", err),
    }
}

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

    squire::misc::load_env_file(cli_args.env_file);
    let config = config::env::Config::new();
    output::logger::init_logger(&config, &metadata);
    let database = config.database.to_owned();

    if cli_args.read_db {
        let _ = database::squire::print_content(&database);
        return Ok(());
    }
    qbit_tor_startup_warnings(&config);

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

    let db_conn = database::db::open(&database);
    clear_all_sessions(&db_conn);
    let initial_pending = database::db::load_pending(&db_conn);
    log::info!(
        "Loaded {} pending entries from database",
        initial_pending.len()
    );
    let pending: config::settings::PendingMap = Arc::new(RwLock::new(initial_pending));

    let mut client = None;
    let max = 6;
    for idx in 1..max {
        match squire::qb::client(&config).await {
            Ok(c) => {
                client = Some(c);
                break;
            }
            Err(e) => {
                let sleeper = idx * 3;
                log::error!("Authentication attempt {}/{} failed: {:?}; retrying in {}s", idx, max - 1, e.body(), sleeper);
                sleep(Duration::from_secs(sleeper)).await;
            }
        }
    }
    let client = match client {
        Some(c) => c,
        None => {
            if logout_vpn {
                vpn::connect::logout().await;
            }
            error!("Failed to authenticate qBittorrent after 5 attempts")
        },
    };
    let db_conn_arc = Arc::new(std::sync::Mutex::new(db_conn));
    squire::background::spawn_worker(client, pending.clone(), config.clone(), db_conn_arc.clone());

    let host = config.host.clone();
    let port = config.port;
    let workers = config.workers;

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
            .app_data(web::Data::new(db_conn_arc.clone()))
            .app_data(web::Data::new(metadata.clone()))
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
            .route("/torrent", web::post().to(api::torrent::update))
            .route("/torrent", web::patch().to(api::torrent::pause))
            // VPN
            .route("/vpn", web::get().to(api::vpn::get))
            .route("/vpn", web::post().to(api::vpn::connect))
            .route("/vpn", web::delete().to(api::vpn::disconnect))
            .route("/vpn", web::patch().to(api::vpn::feature))
            // UI
            .route("/swagger", web::get().to(swagger::openapi::redirector))
            .route("/ui", web::get().to(swagger::openapi::redirector))
            .route("/authenticator", web::post().to(swagger::ui::authenticator))
            .route("/deauthenticate", web::post().to(swagger::ui::deauthenticate))
            .route("/", web::get().to(swagger::ui::index_page))
            .service(swagger::openapi::service())
    })
    .bind((host, port))?
    .workers(workers)
    .run()
    .await;
    clear_all_sessions(&Connection::open(database).expect("Failed to open database"));
    if logout_vpn {
        vpn::connect::logout().await;
    }
    resp
}
