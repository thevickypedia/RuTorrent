use crate::qbit::paths::{KEYS_IN, Roots};
use url::form_urlencoded;

/// Result of rewriting a `torrents/add` request.
pub struct Added {
    pub body: Vec<u8>,
    pub content_type: String,
    /// qBittorrent-side wrapper directory: `<base>/<tag>`.
    pub save_path: String,
    /// Magnet/URL, or `uploaded:<file>` for a .torrent upload.
    pub source: String,
}

struct Part {
    headers: String,
    data: Vec<u8>,
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn text(data: &[u8]) -> String {
    String::from_utf8_lossy(data).into_owned()
}

/// Reads `; key="value"` from a part's headers (`; name=` never matches `; filename=`).
fn param<'a>(headers: &'a str, key: &str) -> Option<&'a str> {
    let pattern = format!("; {key}=\"");
    let start = headers.find(&pattern)? + pattern.len();
    headers[start..].split('"').next()
}

fn parse_multipart(body: &[u8], boundary: &str) -> Vec<Part> {
    let delim = format!("--{boundary}").into_bytes();
    let mut parts = Vec::new();
    let Some(first) = find(body, &delim) else { return parts };
    let mut rest = &body[first + delim.len()..];
    while !rest.starts_with(b"--") {
        let rest_part = rest.strip_prefix(b"\r\n").unwrap_or(rest);
        let Some(h_end) = find(rest_part, b"\r\n\r\n") else { break };
        let headers = text(&rest_part[..h_end]);
        let data_start = &rest_part[h_end + 4..];
        let Some(d_end) = find(data_start, &delim) else { break };
        let data = &data_start[..d_end];
        let data = data.strip_suffix(b"\r\n").unwrap_or(data);
        parts.push(Part { headers, data: data.to_vec() });
        rest = &data_start[d_end + delim.len()..];
    }
    parts
}

fn write_part(out: &mut Vec<u8>, boundary: &str, headers: &str, data: &[u8]) {
    out.extend_from_slice(format!("--{boundary}\r\n{headers}\r\n\r\n").as_bytes());
    out.extend_from_slice(data);
    out.extend_from_slice(b"\r\n");
}

fn merge_tags(existing: &str, tag: &str) -> String {
    if existing.trim().is_empty() {
        tag.to_string()
    } else {
        format!("{},{}", existing.trim(), tag)
    }
}

/// Client save path (mapped to Machine A) or the default, plus the per-torrent wrapper dir.
fn pick_save(client: Option<String>, default: &str, roots: &Roots, tag: &str) -> String {
    let base = client
        .map(|p| roots.to_qbit(p.trim()))
        .filter(|p| !p.is_empty() && roots.in_qbit(p))
        .unwrap_or_else(|| default.to_string());
    format!("{}/{}", base.trim_end_matches('/'), tag)
}

pub fn rewrite_add(
    body: &[u8],
    content_type: &str,
    default: &str,
    roots: &Roots,
    tag: &str,
) -> Result<Added, String> {
    if content_type.starts_with("multipart/form-data") {
        add_multipart(body, content_type, default, roots, tag)
    } else {
        add_urlencoded(body, default, roots, tag)
    }
}

fn add_urlencoded(body: &[u8], default: &str, roots: &Roots, tag: &str) -> Result<Added, String> {
    let mut pairs: Vec<(String, String)> = form_urlencoded::parse(body).into_owned().collect();
    let mut take = |key: &str| {
        pairs.iter().position(|(k, _)| k == key).map(|i| pairs.remove(i).1)
    };
    let save_path = pick_save(take("savepath"), default, roots, tag);
    let tags = merge_tags(&take("tags").unwrap_or_default(), tag);
    pairs.push(("savepath".into(), save_path.clone()));
    pairs.push(("tags".into(), tags));
    let source = pairs
        .iter()
        .find(|(k, _)| k == "urls")
        .and_then(|(_, v)| v.split_whitespace().next().map(str::to_string))
        .ok_or("Add request must contain urls or a .torrent file")?;
    let mut ser = form_urlencoded::Serializer::new(String::new());
    for (k, v) in &pairs {
        ser.append_pair(k, v);
    }
    Ok(Added {
        body: ser.finish().into_bytes(),
        content_type: "application/x-www-form-urlencoded".into(),
        save_path,
        source,
    })
}

fn add_multipart(
    body: &[u8],
    content_type: &str,
    default: &str,
    roots: &Roots,
    tag: &str,
) -> Result<Added, String> {
    let boundary = content_type
        .split(';')
        .find_map(|p| p.trim().strip_prefix("boundary="))
        .ok_or("multipart boundary missing")?
        .trim_matches('"')
        .to_string();
    let mut parts = parse_multipart(body, &boundary);

    let (mut client_save, mut old_tags) = (None, String::new());
    parts.retain(|p| match param(&p.headers, "name") {
        Some("savepath") => {
            client_save = Some(text(&p.data));
            false
        }
        Some("tags") => {
            old_tags = text(&p.data);
            false
        }
        _ => true,
    });

    let source = parts
        .iter()
        .find_map(|p| match param(&p.headers, "name") {
            Some("urls") => text(&p.data).split_whitespace().next().map(str::to_string),
            _ => param(&p.headers, "filename").map(|f| format!("uploaded:{f}")),
        })
        .ok_or("Add request must contain urls or a .torrent file")?;

    let save_path = pick_save(client_save, default, roots, tag);
    let mut out = Vec::with_capacity(body.len() + 512);
    for p in &parts {
        write_part(&mut out, &boundary, &p.headers, &p.data);
    }
    write_part(&mut out, &boundary, "Content-Disposition: form-data; name=\"savepath\"", save_path.as_bytes());
    write_part(&mut out, &boundary, "Content-Disposition: form-data; name=\"tags\"", merge_tags(&old_tags, tag).as_bytes());
    out.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    Ok(Added { body: out, content_type: content_type.to_string(), save_path, source })
}

/// Rewrites path-carrying fields in a urlencoded body (multipart is passed through untouched).
pub fn remap_form(body: &[u8], content_type: &str, roots: &Roots) -> Vec<u8> {
    if body.is_empty() || content_type.starts_with("multipart/") {
        return body.to_vec();
    }
    let mut ser = form_urlencoded::Serializer::new(String::new());
    for (k, v) in form_urlencoded::parse(body) {
        if KEYS_IN.contains(&&*k) {
            ser.append_pair(&k, &roots.to_qbit(&v));
        } else {
            ser.append_pair(&k, &v);
        }
    }
    ser.finish().into_bytes()
}

pub fn form_value(body: &[u8], key: &str) -> Option<String> {
    form_urlencoded::parse(body).find(|(k, _)| k == key).map(|(_, v)| v.into_owned())
}
