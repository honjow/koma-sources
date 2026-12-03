pub(crate) const DESCRIPTION: &str = TRANSLATIONS[2].1;
pub(crate) const METADATA: &[u8] = include_bytes!("../metadata.json");

const TRANSLATIONS: &[(&str, &str)] = &[
    ("zh-Hans", "巴西漫画家 Carlos Ruas 创作的葡萄牙语讽刺条漫网站，收录以宗教创世为题材的幽默短篇、猫狗日常系列，以及颠覆日常逻辑的《Mundo Avesso》等作品。"),
    ("zh-Hant", "巴西漫畫家 Carlos Ruas 創作的葡萄牙語諷刺條漫網站，收錄以宗教創世為題材的幽默短篇、貓狗日常系列，以及顛覆日常邏輯的《Mundo Avesso》等作品。"),
    ("en", "Brazilian Portuguese satirical webcomic by Carlos Ruas, collecting humorous strips about creation mythology with Adam, Eve, and Darwin, alongside pet comedy series and Mundo Avesso."),
    ("ja", "ブラジルの漫画家カルロス・ルアスによるポルトガル語風刺ウェブコミック。アダムやイブらが登場する創世記パロディをはじめ、犬猫の日常や逆転発想の短編『Mundo Avesso』などを収録。"),
    ("ko", "브라질 만화가 카를루스 후아스의 포르투갈어 풍자 웹코믹. 아담·이브·다윈이 등장하는 창세 패러디와 반려동물 일상, 상식을 뒤집는 단편 《Mundo Avesso》 등을 수록했다."),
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
