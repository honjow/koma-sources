// Display metadata is optional; stable title identity is not. Keep incomplete
// titles in the catalogue instead of propagating one missing cover to a page.
use alloc::{format, string::ToString};
use serde_json::{json, Value};
use url::Url;
pub(super) fn valid_tag(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 160
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}
pub(super) fn project(v: &Value) -> Option<Value> {
    let tag = v["tag"].as_str().filter(|s| valid_tag(s))?;
    let image = v["imgUrl"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .and_then(|s| Url::parse(s).ok())
        .filter(|u| {
            u.scheme() == "https"
                && u.host_str() == Some("contents.zerosumonline.com")
                && u.username().is_empty()
                && u.password().is_none()
        });
    let cover=image.map_or(json!({"kind":"none"}),|u|json!({"kind":"url","url":u.as_str(),"headers":{"Referer":"https://zerosumonline.com/","Accept":"image/jpeg,image/png,image/webp"}}));
    let authors = v["author"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .map_or(json!([]), |s| json!([s.trim()]));
    Some(
        json!({"id":format!("zerosum:{tag}"),"title":v["name"].as_str().filter(|s|!s.trim().is_empty()).unwrap_or(tag),"cover":cover,"authors":authors,"description":v["description"].as_str().unwrap_or(""),"tags":[],"status":"unknown","language":"ja","contentRating":"safe","url":format!("https://zerosumonline.com/detail/{tag}")}),
    )
}
pub(super) fn normalized(s: &str) -> alloc::string::String {
    s.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<alloc::string::String>()
        .to_lowercase()
        .to_string()
}
