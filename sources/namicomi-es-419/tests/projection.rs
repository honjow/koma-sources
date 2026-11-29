extern crate alloc;
const LANG: &str = "es-419";
const BASE: &str = "https://namicomi.com";
#[path = "../src/projection.rs"]
mod projection;
use serde_json::{json, Value};
fn title() -> Value {
    json!({"id":"58YBrVrh","attributes":{"title":{"es-419":"La Élite de Soria"},"type":"comic","contentRating":"safe","publicationStatus":"ongoing"},"relationships":[]})
}
#[test]
fn absent_optional_metadata_keeps_the_title() {
    let mut v = title();
    for state in [Some(json!([])), Some(Value::Null), None] {
        match state {
            Some(rels) => v["relationships"] = rels,
            None => {
                v.as_object_mut().unwrap().remove("relationships");
            }
        }
        let m = projection::project(&v).unwrap();
        assert_eq!(m["cover"], json!({"kind":"none"}));
        assert_eq!(m["authors"], json!([]));
        assert_eq!(m["tags"], json!([]));
        assert_eq!(m["id"], "namicomi:es-419:58YBrVrh");
        assert_eq!(m["title"], "La Élite de Soria");
    }
    v["relationships"] = json!([
        {"type":"organization","attributes":{"name":null}},
        {"type":"tag","attributes":{}},
        {"type":"secondary_tag","attributes":{"name":null}}
    ]);
    let m = projection::project(&v).unwrap();
    assert_eq!(m["authors"], json!([]));
    assert_eq!(m["tags"], json!([]));
}
#[test]
fn empty_cover_names_are_not_parse_errors() {
    for attrs in [
        json!({}),
        json!({"fileName":null}),
        json!({"fileName":""}),
        json!({"fileName":"  "}),
    ] {
        let mut v = title();
        v["relationships"] = json!([{"type":"cover_art","attributes":attrs}]);
        assert_eq!(
            projection::project(&v).unwrap()["cover"],
            json!({"kind":"none"})
        );
    }
}
#[test]
fn locale_preference_uses_an_available_real_cover() {
    let mut v = title();
    v["relationships"] = json!([
      {"type":"cover_art","attributes":{"locale":"es-419","fileName":null}},
      {"type":"cover_art","attributes":{"locale":"en","fileName":"english"}},
      {"type":"cover_art","attributes":{"locale":"ja","fileName":"japanese"}}]);
    let m = projection::project(&v).unwrap();
    assert_eq!(
        m["cover"]["url"],
        "https://uploads.namicomi.com/covers/58YBrVrh/english.512.jpg"
    );
    v["relationships"][0]["attributes"]["fileName"] = json!("spanish");
    let m = projection::project(&v).unwrap();
    assert_eq!(
        m["cover"]["url"],
        "https://uploads.namicomi.com/covers/58YBrVrh/spanish.512.jpg"
    );
    assert_eq!(m["cover"]["headers"]["Referer"], "https://namicomi.com/");
}
#[test]
fn mandatory_identity_and_safe_boundary_are_not_relaxed() {
    let mut v = title();
    v["attributes"]["contentRating"] = json!("erotica");
    assert_eq!(projection::project(&v), Err("permission_denied"));
    v = title();
    v["attributes"]["type"] = json!("novel");
    assert_eq!(projection::project(&v), Err("permission_denied"));
    v = title();
    v["id"] = json!("bad/id");
    assert_eq!(projection::project(&v), Err("invalid_request"));
}

#[test]
fn a_missing_cover_does_not_discard_a_twenty_title_page() {
    let rows = (0..20).map(|i| {
        let mut v = title();
        v["id"] = json!(format!("Title{i:03}"));
        if i != 7 {
            v["relationships"] = json!([{"type":"cover_art","attributes":{"fileName":"cover","locale":"es-419"}}]);
        }
        v
    }).collect::<Vec<_>>();
    let items = rows
        .iter()
        .map(projection::project)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(items.len(), 20);
    assert_eq!(items[7]["cover"], json!({"kind":"none"}));
    assert_eq!(
        items.iter().filter(|m| m["cover"]["kind"] == "url").count(),
        19
    );
}
