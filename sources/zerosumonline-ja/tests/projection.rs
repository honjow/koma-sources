extern crate alloc;
#[path = "../src/model.rs"]
mod model;
use serde_json::{json, Value};
#[test]
fn optional_metadata_does_not_discard_titles() {
    for value in [Value::Null, json!(""), json!("  ")] {
        let title = json!({"tag":"rien","name":"馬鹿な女は愛せない、と離縁されましたので……！","imgUrl":value,"author":null});
        let x = model::project(&title).unwrap();
        assert_eq!(x["cover"], json!({"kind":"none"}));
        assert_eq!(x["authors"], json!([]));
        assert_eq!(x["id"], "zerosum:rien");
    }
    assert!(model::project(&json!({"tag":"bad/path"})).is_none());
}
#[test]
fn normal_and_missing_covers_coexist_on_a_full_page() {
    let xs=(0..20).map(|i|model::project(&json!({"tag":format!("title{i}"),"imgUrl":if i==7{Value::Null}else{json!("https://contents.zerosumonline.com/title_thumbnail/224.webp")}})).unwrap()).collect::<Vec<_>>();
    assert_eq!(xs.len(), 20);
    assert_eq!(
        xs.iter().filter(|x| x["cover"]["kind"] == "none").count(),
        1
    );
    assert_eq!(xs[0]["cover"]["kind"], "url");
}
#[test]
fn keyword_normalizes_japanese_spacing_without_changing_identity() {
    assert_eq!(model::normalized(" 馬鹿　な女 "), "馬鹿な女");
    assert_eq!(model::normalized("ABC"), "abc");
    assert!(model::valid_tag("akuyakunogoreisoku"));
}
