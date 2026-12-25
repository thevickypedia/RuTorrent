use crate::database::db;
use rusqlite::Result;

use tabled::{Table, Tabled};

#[derive(Tabled)]
struct StateRow {
    hash: String,
    name: String,
    status: String,
    progress: String,
    in_qbit: String,
    files_deleted: String,
}

#[derive(Tabled)]
struct PendingRow {
    tag: String,
    url: String,
    remote_host: String,
    remote_path: String,
}

/// Custom script to read the database on demand.
///
/// # Example
///
/// ```shell
/// ./rutorrent --read_db
/// ```
///
/// # Sample output
///
/// ```text
/// === STATE ===
/// +----------+-------------------+-------------+----------+---------+---------------+
/// | hash     | name              | status      | progress | in_qbit | files_deleted |
/// +----------+-------------------+-------------+----------+---------+---------------+
/// | 08ada5a7 | Sintel            | Downloading | 3%       | ✓       | ✗             |
/// +----------+-------------------+-------------+----------+-------------------------+
/// | dd8255ec | Big Buck Bunny    | Downloading | 49%      | ✓       | ✗             |
/// +----------+-------------------+-------------+----------+-------------------------+
/// | 08ada5a7 | Ubuntu 22.04 LTS  | Downloading | 100%     | ✗       | ✓             |
/// +----------+-------------------+-------------+----------+-------------------------+
///
/// === PENDING ===
///   (empty)
/// ```
pub fn print_content(database: &str) -> Result<()> {
    // Goes through `database::open()` (rather than opening the file directly)
    // so schema creation always runs first, even when `--read_db` is invoked
    // before the app has ever started normally.
    let conn = db::open(database);

    println!("\n=== STATE ===");
    let mut stmt = conn.prepare(
        "SELECT hash, name, status, progress, in_qbit, files_deleted FROM state"
    )?;
    let mut rows = stmt.query([])?;
    let mut state = Vec::new();
    while let Some(row) = rows.next()? {
        let hash: String = row.get(0)?;
        let name: String = row.get(1)?;
        let status: String = row.get(2)?;
        let progress: f64 = row.get(3)?;
        let in_qbit: i32 = row.get(4)?;
        let files_deleted: i32 = row.get(5)?;
        state.push(StateRow {
            hash: hash.get(..8).unwrap_or(&hash).to_string(),
            name,
            status,
            progress: format!("{:.0}%", progress * 100.0),
            in_qbit: if in_qbit != 0 { "✓" } else { "✗" }.to_string(),
            files_deleted: if files_deleted != 0 { "✓" } else { "✗" }.to_string(),
        });
    }
    if state.is_empty() {
        println!("  (empty)");
    } else {
        println!("{}", Table::new(state));
    }

    println!("\n=== PENDING ===");
    let mut stmt = conn.prepare(
        "SELECT tag, url, remote_host, remote_path FROM pending"
    )?;
    let mut rows = stmt.query([])?;
    let mut pending = Vec::new();
    while let Some(row) = rows.next()? {
        pending.push(PendingRow {
            tag: row.get::<_, String>(0)?
                .get(..8)
                .unwrap_or(&row.get::<_, String>(0)?)
                .to_string(),
            url: row.get(1)?,
            remote_host: row.get(2)?,
            remote_path: row.get(3)?,
        });
    }
    if pending.is_empty() {
        println!("  (empty)");
    } else {
        println!("{}", Table::new(pending));
    }

    println!();
    Ok(())
}
