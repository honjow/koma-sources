// WordPress returns a specific HTTP 400 when paging past a full final batch.
// Preserve every other HTTP/transport error so a failed catalog is retryable.
use koma_source_sdk::{host, source_protocol};
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::{json, Value};

use super::{body_buf, http_out, port::Result};

#[derive(Deserialize)]
pub(crate) struct Rendered {
    pub(crate) rendered: alloc::string::String,
}

pub(crate) fn page_with_headers<T: DeserializeOwned>(
    url: &str,
    page: u32,
    headers: Value,
) -> Result<alloc::vec::Vec<T>> {
    if host::check_cancel() {
        return Err("cancelled");
    }
    let request = json!({
        "version":1, "method":"GET", "url":url, "headers":headers,
        "responseKind":"bodyText", "timeoutMs":15000
    });
    let request = serde_json::to_vec(&request).map_err(|_| "internal_error")?;
    let len = host::http_request(&request, http_out()).map_err(|_| "network_error")?;
    let response = &http_out()[..len];
    if page > 1
        && source_protocol::direct(response, b"status").ok().flatten() == Some(b"400")
        && source_protocol::direct(response, b"ok").ok().flatten() == Some(b"true")
        && source_protocol::text(response, b"bodyText", body_buf())
            .ok()
            .flatten()
            .and_then(|body| source_protocol::raw_string(body, b"code").ok().flatten())
            == Some(b"rest_post_invalid_page_number")
    {
        return Ok(alloc::vec::Vec::new());
    }
    let len = source_protocol::body(response, body_buf())?;
    serde_json::from_slice(&body_buf()[..len]).map_err(|_| "parse_error")
}

pub(crate) fn page<T: DeserializeOwned>(url: &str, page: u32) -> Result<alloc::vec::Vec<T>> {
    page_with_headers(url, page, json!({"Accept":"application/json"}))
}
