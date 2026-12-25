use crate::{config, squire};
use serde_json::Value;

/// Request form fields that carry a path *arr -> qBittorrent.
pub const KEYS_IN: &[&str] = &["savepath", "savePath", "location", "downloadPath"];
/// JSON keys that carry a path qBittorrent -> *arr.
pub const KEYS_OUT: &[&str] = &["save_path", "content_path", "savePath", "download_path", "temp_path"];

/// The two roots that are translated between machines.
pub struct Roots {
    /// Machine B (where *arr runs). Derived from the `remote_path` env var.
    pub arr: String,
    /// Machine A (where qBittorrent runs). From the optional `qbit_root` env var.
    pub qbit: String,
}

fn remap(path: &str, from: &str, to: &str) -> String {
    if from.is_empty() {
        return path.to_string();
    }
    match path.strip_prefix(from) {
        Some("") => to.to_string(),
        Some(rest) if rest.starts_with('/') => format!("{to}{rest}"),
        _ => path.to_string(),
    }
}

impl Roots {
    pub fn new() -> Self {
        Self {
            arr: config::defaults::default_path().trim_end_matches('/').to_string(),
            qbit: squire::misc::get_env_var("qbit_root", Some("/downloads"))
                .trim_end_matches('/')
                .to_string(),
        }
    }

    pub fn to_qbit(&self, path: &str) -> String {
        remap(path, &self.arr, &self.qbit)
    }

    pub fn to_arr(&self, path: &str) -> String {
        remap(path, &self.qbit, &self.arr)
    }

    pub fn in_qbit(&self, path: &str) -> bool {
        path == self.qbit || path.starts_with(&format!("{}/", self.qbit))
    }

    /// Recursively rewrites every known path key in a JSON payload.
    pub fn rewrite(&self, value: &mut Value) {
        match value {
            Value::Object(map) => {
                for (key, val) in map.iter_mut() {
                    match val {
                        Value::String(s) if KEYS_OUT.contains(&key.as_str()) => *s = self.to_arr(s),
                        other => self.rewrite(other),
                    }
                }
            }
            Value::Array(items) => items.iter_mut().for_each(|v| self.rewrite(v)),
            _ => {}
        }
    }
}
