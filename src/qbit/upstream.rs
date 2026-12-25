use crate::config;
use actix_web::{HttpRequest, HttpResponse, http::StatusCode, web::Bytes};
use serde_json::Value;

/// A fully buffered qBittorrent response.
pub struct Upstream {
    pub status: u16,
    pub content_type: String,
    pub body: Bytes,
}

pub fn url(config: &config::env::Config, tail: &str, query: &str) -> String {
    if query.is_empty() {
        format!("{}/api/v2/{tail}", config.qbit_url)
    } else {
        format!("{}/api/v2/{tail}?{query}", config.qbit_url)
    }
}

pub fn content_type(req: &HttpRequest) -> String {
    req.headers()
        .get(actix_web::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/x-www-form-urlencoded")
        .to_string()
}

pub async fn send(request: reqwest::RequestBuilder) -> Result<Upstream, HttpResponse> {
    let bad_gateway = |e: reqwest::Error| {
        HttpResponse::BadGateway().body(format!("qBittorrent request failed: {e}"))
    };
    let resp = request.send().await.map_err(bad_gateway)?;
    let status = resp.status().as_u16();
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("text/plain")
        .to_string();
    let body = resp.bytes().await.map_err(bad_gateway)?;
    Ok(Upstream { status, content_type, body })
}

impl Upstream {
    /// Success per qBittorrent's contract: 2xx with an empty body or `Ok.`.
    pub fn is_ok(&self) -> bool {
        let body = String::from_utf8_lossy(&self.body);
        (200..300).contains(&self.status) && matches!(body.trim(), "" | "Ok.")
    }

    pub fn json(&self) -> Option<Value> {
        if self.content_type.contains("json") {
            serde_json::from_slice(&self.body).ok()
        } else {
            None
        }
    }

    pub fn set_json(&mut self, value: &Value) {
        self.body = Bytes::from(serde_json::to_vec(value).unwrap_or_default());
    }

    pub fn into_response(self) -> HttpResponse {
        HttpResponse::build(StatusCode::from_u16(self.status).unwrap_or(StatusCode::BAD_GATEWAY))
            .content_type(self.content_type)
            .body(self.body)
    }
}
