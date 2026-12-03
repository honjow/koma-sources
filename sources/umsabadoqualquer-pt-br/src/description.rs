pub(crate) const DESCRIPTION: &str = TRANSLATIONS[2].1;
pub(crate) const METADATA: &[u8] = include_bytes!("../metadata.json");

const TRANSLATIONS: &[(&str, &str)] = &[
    ("zh-Hans", "上帝刚开始创造世界，卡洛斯·鲁阿斯就让亚当、夏娃和达尔文轮番来添乱。创世笑话之外，他也画猫狗朝夕相处的趣事，以及《Mundo Avesso》中把日常常理翻个面的短篇。"),
    ("zh-Hant", "上帝才剛動手創造世界，卡洛斯・魯阿斯就讓亞當、夏娃和達爾文輪番來攪局。創世笑話之外，他也畫貓狗相處的趣事，以及《Mundo Avesso》裡把日常常理翻個面的短篇。"),
    ("en", "God has barely started creating the world before Adam, Eve and Darwin complicate things in Carlos Ruas’s strips. He also finds jokes in cats and dogs living together and turns everyday logic upside down in Mundo Avesso."),
    ("ja", "神が世界をつくり始めたそばから、アダムやイヴ、ダーウィンが話をややこしくする。カルロス・ルアスは天地創造を笑いに変え、犬と猫が一緒に暮らす面白さや、日常の常識をひっくり返す『Mundo Avesso』も描く。"),
    ("ko", "신이 막 세상을 창조하기 시작하자 아담과 하와, 다윈이 차례로 끼어들어 일을 복잡하게 만든다. 카를루스 후아스는 창조 이야기로 농담을 건네고, 개와 고양이가 함께 사는 일상과 상식을 뒤집는 《Mundo Avesso》도 그린다."),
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
