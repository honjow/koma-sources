pub(crate) const DESCRIPTION: &str = TRANSLATIONS[2].1;
pub(crate) const METADATA: &[u8] = include_bytes!("../metadata.json");

const TRANSLATIONS: &[(&str, &str)] = &[
    ("zh-Hans", "日本漫画家まめきちまめこ连载的日语绘日记随笔漫画，记录作者与姐姐、家人及宠物狗小町、猫塔比等共同生活的日常趣事。"),
    ("zh-Hant", "日本漫畫家まめきちまめこ連載的日語繪日記隨筆漫畫，記錄作者與姊姊、家人及寵物狗小町、貓塔比等共同生活的日常趣事。"),
    ("en", "Japanese autobiographical diary webcomic by Mamekichi Mameko chronicling daily life with her sister, family, her dog Komachi, and cats Tabi, Simba, and Melo."),
    ("ja", "漫画家まめきちまめこによる日本語の絵日記エッセイ漫画。作者自身と姉・家族、飼い犬のこまちや飼い猫のタビたちとの賑やかな日々の出来事を綴る。"),
    ("ko", "일본 만화가 마메키치 마메코의 일상 그림일기 웹코믹. 작가와 언니·가족, 반려견 코마치와 고양이 타비·심바·멜로의 소소한 일상을 담았다."),
];

#[cfg(test)]
#[test]
fn description_matches_package_catalog() {
    let metadata: serde_json::Value = serde_json::from_slice(METADATA).unwrap();
    assert_eq!(metadata["description"], DESCRIPTION);
    let localized = &metadata["localization"]["messages"]["source.description"];
    for &(locale, text) in TRANSLATIONS {
        assert_eq!(localized[locale], text);
    }
}
