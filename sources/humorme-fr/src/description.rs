pub(crate) const DESCRIPTION: &str = TRANSLATIONS[2].1;
pub(crate) const METADATA: &[u8] = include_bytes!("../metadata.json");

const TRANSLATIONS: &[(&str, &str)] = &[
    ("zh-Hans", "高中生 Charlie 一边打工一边独自照顾弟弟 Lucian，却被明星 James 错当成跟踪他的男孩。动画师 Marvin 把这场误会画成一部带着喜剧节奏的青春连载。"),
    ("zh-Hant", "高中生 Charlie 一邊打工一邊獨自照顧弟弟 Lucian，卻被明星 James 誤以為是跟蹤他的男孩。動畫師 Marvin 把這場誤會畫成一部節奏明快的青春喜劇。"),
    ("en", "High-schooler Charlie juggles school, a job and raising her little brother Lucian, until celebrity James mistakes her for a boy who’s been stalking him. Animator Marvin turns the mix-up into a coming-of-age comedy."),
    ("ja", "高校生のチャーリーはアルバイトをしながら幼い弟ルシアンを一人で育てている。そんな彼女を有名人のジェームズが自分につきまとう少年と勘違いする。アニメーターのマーヴィンが描く、すれ違いから始まる青春コメディ。"),
    ("ko", "고등학생 찰리는 아르바이트를 하며 어린 동생 루시안을 홀로 돌본다. 유명인 제임스가 그런 찰리를 자신을 따라다니는 남자애로 오해하면서, 애니메이터 마빈의 청춘 코미디가 시작된다."),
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
