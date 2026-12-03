pub(crate) const DESCRIPTION: &str = TRANSLATIONS[2].1;
pub(crate) const METADATA: &[u8] = include_bytes!("../metadata.json");

const TRANSLATIONS: &[(&str, &str)] = &[
    ("zh-Hans", "法国动画师 Marvin 创作的法语青春喜剧连载《Humor Me》，讲述打工照顾弟弟的高中生 Charlie 被名人 James 误认后发生的一系列日常误会与成长故事。"),
    ("zh-Hant", "法國動畫師 Marvin 創作的法語青春喜劇連載《Humor Me》，講述打工照顧弟弟的高中生 Charlie 被名人 James 誤認後發生的一系列日常誤會與成長故事。"),
    ("en", "French coming-of-age comedy webcomic Humor Me created by animator Marvin, following working high schooler Charlie caring for her younger brother Lucian after celebrity James mistakes her for someone else."),
    ("ja", "フランスのアニメーター、マーヴィンが手掛けるフランス語青春コメディ『Humor Me』。バイトで幼い弟を育てながら高校に通うチャーリーと、彼女を別人と勘違いした有名人ジェームズをめぐる日常と成長を描く。"),
    ("ko", "프랑스 애니메이터 마빈이 연재하는 프랑스어 청춘 코미디 웹코믹 《Humor Me》. 아르바이트로 동생을 돌보는 고등학생 찰리가 유명인 제임스에게 오해를 사면서 벌어지는 일상과 성장을 그린다."),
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
