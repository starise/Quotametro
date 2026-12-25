use std::time::{Duration, Instant};

use reqwest::{
    blocking::{Client, RequestBuilder},
    header::HeaderMap,
    StatusCode,
};
use serde_json::Value;

#[derive(Debug)]
pub struct JsonResponse {
    pub status: StatusCode,
    pub body: Value,
}

pub enum HttpError {
    Transport { timed_out: bool },
    UnreadableBody(StatusCode),
}

pub fn client(timeout: Duration) -> reqwest::Result<Client> {
    Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(timeout)
        .user_agent(concat!("Quotametro/", env!("CARGO_PKG_VERSION")))
        .build()
}

pub fn bearer_get(client: &Client, url: &str, api_key: &str) -> RequestBuilder {
    client
        .get(url)
        .bearer_auth(api_key)
        .header("Accept", "application/json")
}

/// Sends the request and parses the body as JSON, or `Value::Null` when it is
/// not JSON. `label` is logged, so it must not contain secrets.
pub fn send(request: RequestBuilder, label: &str) -> Result<JsonResponse, HttpError> {
    send_with_headers(request, label, || {
        crate::app_warn!("http", "{label} request failed (transport)");
    })
    .map(|(response, _)| response)
}

/// [`send`] that also returns the response headers and lets the caller log a transport failure.
pub fn send_with_headers(
    request: RequestBuilder,
    label: &str,
    log_transport_failure: impl FnOnce(),
) -> Result<(JsonResponse, HeaderMap), HttpError> {
    let started = Instant::now();
    let response = request.send().map_err(|error| {
        log_transport_failure();
        HttpError::Transport {
            timed_out: error.is_timeout(),
        }
    })?;
    let status = response.status();
    crate::app_debug!(
        "http",
        "{label} HTTP {} ({}ms)",
        status.as_u16(),
        started.elapsed().as_millis()
    );
    let headers = response.headers().clone();
    let text = response
        .text()
        .map_err(|_| HttpError::UnreadableBody(status))?;
    let body = serde_json::from_str(&text).unwrap_or(Value::Null);
    Ok((JsonResponse { status, body }, headers))
}
