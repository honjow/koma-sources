#![no_std]
const ID: &str = "com.chinacos.ja.koma";
const NAME: &str = "中華コスプレ大会";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://china-cos.net";
const CLIENT: &str = concat!("Koma-Source-chinacos-ja/", env!("CARGO_PKG_VERSION"));
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "鳥取の中国庭園「燕趙園」を舞台にした中華系コスプレ大会の公式写真集。園内の楼閣を背景にした一枚から、歴代のコンテストのステージまで楽しめます。";
const RATING: &str = "safe";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: LANG,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: RATING,
};
macro_rules! exports {
    () => {
        koma_source_sdk::koma_source_exports!("chinacos_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
