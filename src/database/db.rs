use crate::{api, config, squire};
use rusqlite::{Connection, params};
use std::collections::HashMap;

/// Opens (or creates) the SQLite database and ensures the required schema exists.
///
/// # Returns
///
/// Returns an open `Connection` to the `rutorrent.db` SQLite database.
pub fn open(database: &str) -> Connection {
    let conn = Connection::open(database).expect("Failed to open database");
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS state (
            hash        TEXT PRIMARY KEY,
            name        TEXT NOT NULL,
            status      TEXT NOT NULL,
            progress    REAL NOT NULL DEFAULT 0.0,
            url         TEXT NOT NULL,
            save_path   TEXT NOT NULL,
            remote_host TEXT NOT NULL,
            remote_user TEXT NOT NULL,
            remote_path TEXT NOT NULL,
            rsync_timeout INTEGER NOT NULL DEFAULT 3,
            delete_after_copy INTEGER NOT NULL DEFAULT 0,
            in_qbit     INTEGER NOT NULL DEFAULT 1,
            files_deleted INTEGER NOT NULL DEFAULT 0,
            added_at    REAL NOT NULL
        );
        CREATE TABLE IF NOT EXISTS pending (
            tag         TEXT PRIMARY KEY,
            url         TEXT NOT NULL,
            save_path   TEXT NOT NULL,
            remote_host TEXT NOT NULL,
            remote_user TEXT NOT NULL,
            remote_path TEXT NOT NULL,
            rsync_timeout INTEGER NOT NULL DEFAULT 3,
            delete_after_copy INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS session_manager (
            token_hash   BLOB PRIMARY KEY,
            created_at   INTEGER NOT NULL,
            expires_at   INTEGER NOT NULL,
            last_used_at INTEGER
        );",
    )
    .expect("Failed to create schema");

    conn
}

/// Inserts or replaces a tracked torrent entry in the `state` table.
///
/// # Arguments
///
/// * `conn` - Active SQLite database connection.
/// * `hash` - Unique torrent hash identifier.
/// * `entry` - The `RsyncTrack` data to persist.
pub fn upsert(conn: &Connection, hash: &str, entry: &config::settings::RsyncTrack) {
    let (status, progress) = encode_status(&entry.status);
    let existing_added_at: Option<f64> = conn
        .query_row(
            "SELECT added_at FROM state WHERE hash = ?1",
            params![hash],
            |r| r.get(0),
        )
        .ok()
        .filter(|s: &f64| !s.is_nan());
    let added_at = existing_added_at.unwrap_or_else(squire::misc::timestamp);
    match conn.execute(
        "INSERT OR REPLACE INTO state
            (hash, name, status, progress, url, save_path, remote_host, remote_user, remote_path, rsync_timeout, delete_after_copy, in_qbit, files_deleted, added_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            hash,
            entry.name,
            status,
            progress,
            entry.put_item.url,
            entry.put_item.save_path,
            entry.put_item.remote_host,
            entry.put_item.remote_username,
            entry.put_item.remote_path,
            entry.put_item.rsync_timeout,
            entry.put_item.delete_after_copy as i32,
            entry.in_qbit as i32,
            entry.files_deleted as i32,
            added_at,
        ],
    ) {
        Ok(_) => (),
        Err(e) => {
            log::error!("Failed to upsert state for {}: {}", hash, e);
        }
    }
}

/// Update an in-progress torrent entry in the `state` table.
///
/// # Arguments
///
/// * `conn` - Active SQLite database connection.
/// * `item` - The `UpdateTorrentRequest` data to update.
///
/// # Returns
///
/// Returns a `rusqlite::Result<()>` object.
pub fn update_in_progress(
    conn: &Connection,
    item: &api::schema::UpdateTorrentRequest,
) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE state SET remote_host = ?1, remote_user = ?2, remote_path = ?3,
         rsync_timeout = ?4, delete_after_copy = ?5 WHERE hash = ?6",
        params![
            item.remote_host,
            item.remote_username,
            item.remote_path,
            item.rsync_timeout,
            item.delete_after_copy as i32,
            item.hash,
        ],
    )?;
    Ok(())
}

/// Inserts or replaces a pending transfer entry in the `pending` table.
///
/// # Arguments
///
/// * `conn` - Active SQLite database connection.
/// * `tag` - Unique identifier for the pending item.
/// * `item` - The `PutTorrentRequest` data to store as pending.
pub fn upsert_pending(conn: &Connection, tag: &str, item: &api::schema::PutTorrentRequest) {
    match conn.execute(
        "INSERT OR REPLACE INTO pending
            (tag, url, save_path, remote_host, remote_user, remote_path, rsync_timeout, delete_after_copy)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            tag,
            item.url,
            item.save_path,
            item.remote_host,
            item.remote_username,
            item.remote_path,
            item.rsync_timeout,
            item.delete_after_copy as i32,
        ],
    ) {
        Ok(_) => (),
        Err(e) => {
            log::error!("Failed to upsert pending for {:?}: {}", item.hash, e);
        }
    }
}

/// Removes a pending transfer entry by its tag.
///
/// # Arguments
///
/// * `conn` - Active SQLite database connection.
/// * `tag` - Identifier of the pending entry to remove.
pub fn remove_pending(conn: &Connection, tag: &str) {
    match conn.execute("DELETE FROM pending WHERE tag = ?1", params![tag]) {
        Ok(_) => (),
        Err(e) => {
            log::error!("Failed to remove pending for {}: {}", tag, e);
        }
    }
}

/// Loads all pending transfer entries from the database into memory.
///
/// # Arguments
///
/// * `conn` - Active SQLite database connection.
///
/// # Returns
///
/// Returns a `HashMap<String, PutTorrentRequest>` mapping each pending tag to its associated `PutTorrentRequest`.
pub fn load_pending(conn: &Connection) -> HashMap<String, api::schema::PutTorrentRequest> {
    let mut stmt = conn
        .prepare("SELECT tag, url, save_path, remote_host, remote_user, remote_path, rsync_timeout, delete_after_copy FROM pending")
        .expect("Failed to prepare load_pending query");

    stmt.query_map([], |row| {
        let tag: String = row.get(0)?;
        let item = api::schema::PutTorrentRequest {
            url: row.get(1)?,
            name: None,
            hash: None,
            trackers: None,
            save_path: row.get(2)?,
            remote_host: row.get(3)?,
            remote_username: row.get(4)?,
            remote_path: row.get(5)?,
            rsync_timeout: row.get(6)?,
            delete_after_copy: row.get::<_, i32>(7)? != 0,
        };
        Ok((tag, item))
    })
    .expect("Failed to query pending")
    .filter_map(|r| r.ok())
    .collect()
}

/// Removes a torrent entry from the `state` table by hash.
///
/// # Arguments
///
/// * `conn` - Active SQLite database connection.
/// * `hash` - Unique torrent hash identifier.
pub fn remove(conn: &Connection, hash: &str) {
    match conn.execute("DELETE FROM state WHERE hash = ?1", params![hash]) {
        Ok(_) => (),
        Err(e) => {
            log::error!("Failed to remove for {}: {}", hash, e);
        }
    }
}

/// Maps a single row from the `state` table into `(hash, RsyncTrack)`.
/// Shared by `load_all` and `load_one` so the column
/// layout only needs to be kept in sync with the schema in one place.
///
/// # Arguments
///
/// * `row` - Individual `rusqlite::Row` object.
///
/// # Returns
///
/// Returns a `rusqlite::Result<(String, config::settings::RsyncTrack)>` object that is a mapping of each tracked hash to its associated `RsyncTrack`.
fn row_to_entry(row: &rusqlite::Row) -> rusqlite::Result<(String, config::settings::RsyncTrack)> {
    let hash: String = row.get(0)?;
    let name: String = row.get(1)?;
    let status_str: String = row.get(2)?;
    let progress: f64 = row.get(3)?;
    let url: String = row.get(4)?;
    let save_path: String = row.get(5)?;
    let remote_host: String = row.get(6)?;
    let remote_username: String = row.get(7)?;
    let remote_path: String = row.get(8)?;
    let rsync_timeout: u8 = row.get(9)?;
    let delete_after_copy: i32 = row.get(10)?;
    let in_qbit: i32 = row.get(11)?;
    let files_deleted: i32 = row.get(12)?;
    let added_at: f64 = row.get(13)?;

    let status = decode_status(&status_str, progress);
    let put_item = api::schema::PutTorrentRequest {
        url,
        name: None,
        hash: None,
        trackers: None,
        save_path,
        remote_host,
        remote_username,
        remote_path,
        rsync_timeout,
        delete_after_copy: delete_after_copy != 0,
    };

    Ok((
        hash,
        config::settings::RsyncTrack {
            name,
            status,
            put_item,
            in_qbit: in_qbit != 0,
            files_deleted: files_deleted != 0,
            added_at,
        },
    ))
}

const STATE_COLUMNS: &str = "hash, name, status, progress, url, save_path, remote_host, remote_user, remote_path, rsync_timeout, delete_after_copy, in_qbit, files_deleted, added_at";
/// Loads all tracked torrent entries from the database into memory.
///
/// # Arguments
///
/// * `conn` - Active SQLite database connection.
///
/// # Returns
///
/// Returns a `HashMap<String, RsyncTrack>` mapping each tracked hash to its associated `RsyncTrack`.
pub fn load_all(conn: &Connection) -> HashMap<String, config::settings::RsyncTrack> {
    let mut stmt = conn
        .prepare(&format!("SELECT {STATE_COLUMNS} FROM state"))
        .expect("Failed to prepare load query");

    stmt.query_map([], row_to_entry)
        .expect("Failed to query state")
        .filter_map(|r| r.ok())
        .collect()
}

/// Loads a single tracked torrent entry from the database by hash.
///
/// # Arguments
///
/// * `conn` - Active SQLite database connection.
/// * `hash` - Hash for the required record.
///
/// # Returns
///
/// Returns the `RsyncTrack` object.
pub fn load_one(conn: &Connection, hash: &str) -> Option<config::settings::RsyncTrack> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {STATE_COLUMNS} FROM state WHERE hash = ?1"
        ))
        .ok()?;
    stmt.query_row(params![hash], row_to_entry)
        .ok()
        .map(|(_, entry)| entry)
}

/// Encodes an internal `Status` enum into a database-friendly representation.
///
/// # Arguments
///
/// * `status` - The status to encode.
///
/// # Returns
///
/// Returns a tuple containing the status string and its associated progress value.
fn encode_status(status: &config::settings::Status) -> (&'static str, f64) {
    match status {
        config::settings::Status::Downloading(p) => ("Downloading", *p),
        config::settings::Status::DownloadComplete => ("DownloadComplete", 1.0),
        config::settings::Status::Copying => ("Copying", 0.0),
        config::settings::Status::Transferred => ("Transferred", 1.0),
        config::settings::Status::Completed => ("Completed", 1.0),
        config::settings::Status::Failed => ("Failed", 0.0),
        config::settings::Status::CopyError => ("CopyError", 0.0),
    }
}

/// Decodes a stored status string and progress value back into a `Status` enum.
///
/// # Arguments
///
/// * `status` - The stored status string.
/// * `progress` - The stored progress value.
///
/// # Returns
///
/// Returns the reconstructed `Status` enum.
fn decode_status(status: &str, progress: f64) -> config::settings::Status {
    match status {
        "DownloadComplete" => config::settings::Status::DownloadComplete,
        "Copying" => config::settings::Status::Copying,
        "Transferred" => config::settings::Status::Transferred,
        "Completed" => config::settings::Status::Completed,
        "Failed" => config::settings::Status::Failed,
        "CopyError" => config::settings::Status::CopyError,
        _ => config::settings::Status::Downloading(progress),
    }
}

/// Check if a session exists in the database.
///
/// # Arguments
///
/// * `conn` - Active SQLite database connection.
/// * `session_hash` - Hash for the required record.
///
/// # Result
///
/// Returns the `rusqlite::Result<()>` object.
pub fn get_session(conn: &Connection, session_hash: &[u8]) -> rusqlite::Result<()> {
    conn.query_row(
        "SELECT created_at, expires_at
         FROM session_manager
         WHERE token_hash = ?1
           AND expires_at > unixepoch()",
        params![session_hash],
        |_row| {
            Ok(())
        },
    )
}

/// Add a new session to the database.
///
/// # Arguments
///
/// * `conn` - Active SQLite database connection.
/// * `session_hash` - Hash for the required record.
/// * `lifetime_seconds` - Number of seconds for expiration.
///
/// # Result
///
/// Returns the `rusqlite::Result<()>` object.
pub fn insert_session(conn: &Connection, session_hash: &[u8], lifetime_seconds: i64) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO session_manager (
            token_hash,
            created_at,
            expires_at
        )
        VALUES (?1, unixepoch(), unixepoch() + ?2)",
        params![session_hash, lifetime_seconds],
    )?;
    Ok(())
}

/// Deletes a stored session in the database.
///
/// # Arguments
///
/// * `conn` - Active SQLite database connection.
/// * `session_hash` - Hash for the required record.
///
/// # Result
///
/// Returns the `rusqlite::Result<()>` object.
pub fn delete_session(conn: &Connection, session_hash: &[u8]) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM session_manager
        WHERE token_hash = ?1",
        params![session_hash],
    )?;
    Ok(())
}

/// Delete expired sessions in the database.
///
/// # Arguments
///
/// * `conn` - Active SQLite database connection.
///
/// # Result
///
/// Returns the `rusqlite::Result<(usize)>` object.
pub fn delete_expired_sessions(conn: &Connection) -> rusqlite::Result<usize> {
    conn.execute(
        "DELETE FROM session_manager
         WHERE expires_at <= unixepoch()",
        [],
    )
}

/// Delete all sessions in the database.
///
/// # Arguments
///
/// * `conn` - Active SQLite database connection.
///
/// # Result
///
/// Returns the `rusqlite::Result<(usize)>` object.
pub fn clear_all_sessions(conn: &Connection) -> rusqlite::Result<usize> {
    conn.execute(
        "DELETE FROM session_manager", []
    )
}
