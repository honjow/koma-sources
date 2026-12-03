pub(crate) const DESCRIPTION: &str = TRANSLATIONS[2].1;
pub(crate) const METADATA: &[u8] = include_bytes!("../metadata.json");

const TRANSLATIONS: &[(&str, &str)] = &[
    ("zh-Hans", "狗狗小町和猫咪塔比、辛巴、梅洛时常抢了主角的戏。まめきちまめこ把自己和姐姐、家人及猫狗相处时的忙乱与笑料，画成一篇篇日记漫画。"),
    ("zh-Hant", "狗狗小町和貓咪塔比、辛巴、梅洛常常搶走主角的戲。まめきちまめこ把自己和姊姊、家人及貓狗相處時的手忙腳亂，畫成一篇篇有笑料的日記漫畫。"),
    ("en", "Komachi the dog and the cats Tabi, Simba and Melo often steal the scene. Mamekichi Mameko draws the small disasters and absurd moments of life with her sister, her family and her pets as diary comics."),
    ("ja", "犬のこまちと猫のタビ、シンバ、メロが、しばしば主役をさらう。まめきちまめこが、姉や家族、犬猫たちとの暮らしで起きる小さな騒動を日記漫画に描く。"),
    ("ko", "강아지 고마치와 고양이 타비, 심바, 메로가 걸핏하면 주인공 자리를 빼앗는다. 마메키치 마메코는 언니와 가족, 반려동물과 지내며 겪는 소동과 웃음을 일기 만화로 그린다."),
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
