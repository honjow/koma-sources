// Optional presentation metadata must not make an otherwise valid title/page fail.
// Source identity, content rating/type and chapter authorization remain mandatory.
use super::{BASE, LANG};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use serde_json::{json, Value};
use url::Url;
type Result<T> = core::result::Result<T, &'static str>;

pub(super) fn valid(s: &str) -> Result<&str> {
    if s.len() == 8 && s.bytes().all(|c| c.is_ascii_alphanumeric()) {
        Ok(s)
    } else {
        Err("invalid_request")
    }
}
pub(super) fn localized(v: &Value) -> String {
    v.get(LANG)
        .and_then(Value::as_str)
        .or_else(|| v["en"].as_str())
        .or_else(|| {
            v.as_object()
                .and_then(|m| m.values().find_map(Value::as_str))
        })
        .unwrap_or("")
        .to_string()
}
pub(super) fn safe_comic(a: &Value) -> bool {
    a["contentRating"].as_str() == Some("safe")
        && matches!(
            a["type"].as_str(),
            Some("manga" | "comic" | "manhua" | "manwha")
        )
}
fn relationships(v: &Value) -> Result<&[Value]> {
    match v.get("relationships") {
        None | Some(Value::Null) => Ok(&[]),
        Some(Value::Array(rows)) => Ok(rows),
        _ => Err("parse_error"),
    }
}
pub(super) fn project(v: &Value) -> Result<Value> {
    let a = &v["attributes"];
    if !safe_comic(a) {
        return Err("permission_denied");
    }
    let id = valid(v["id"].as_str().ok_or("parse_error")?)?;
    let rels = relationships(v)?;
    // A cover is optional (e.g. live title 58YBrVrh). Ignore unavailable file
    // names before locale preference, allowing another real cover to be used.
    let file = rels
        .iter()
        .filter(|x| x["type"] == "cover_art")
        .filter_map(|x| {
            x["attributes"]["fileName"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .map(|file| (x, file))
        })
        .min_by_key(|(x, _)| {
            if x["attributes"]["locale"] == LANG {
                0
            } else if x["attributes"]["locale"] == "en" {
                1
            } else {
                2
            }
        })
        .map(|(_, file)| file);
    let cover = match file {
        None => json!({"kind":"none"}),
        Some(file) => {
            let url = Url::parse(&format!(
                "https://uploads.namicomi.com/covers/{id}/{file}.512.jpg"
            ))
            .map_err(|_| "invalid_request")?;
            json!({"kind":"url","url":url.as_str(),"headers":{"Referer":format!("{BASE}/"),"Accept":"image/jpeg,image/png,image/webp"}})
        }
    };
    let authors = rels
        .iter()
        .find(|x| x["type"] == "organization")
        .and_then(|x| x["attributes"]["name"].as_str())
        .filter(|s| !s.trim().is_empty())
        .map_or(json!([]), |s| json!([s]));
    let tags = rels
        .iter()
        .filter(|x| {
            matches!(
                x["type"].as_str(),
                Some("tag" | "primary_tag" | "secondary_tag")
            )
        })
        .map(|x| localized(&x["attributes"]["name"]))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    Ok(json!({
        "id":format!("namicomi:es-419:{id}"),"title":localized(&a["title"]),"cover":cover,
        "description":localized(&a["description"]),"url":format!("{BASE}/es-419/title/{id}"),
        "status":a["publicationStatus"].as_str().unwrap_or("unknown"),"authors":authors,"tags":tags,
        "language":LANG,"contentRating":"safe"
    }))
}
