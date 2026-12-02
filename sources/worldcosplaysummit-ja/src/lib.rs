#![no_std]
const ID: &str = "com.worldcosplaysummit.ja.koma";
const NAME: &str = "世界コスプレサミット公式アーカイブ";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://archive.worldcosplaysummit.jp";
const CLIENT: &str = "Koma-Source-worldcosplaysummit-ja/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "名古屋で開催された世界コスプレサミットの公式写真アーカイブ。2016年から2018年までの各国・地域代表チームの写真を収録する。";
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
        koma_source_sdk::koma_source_exports!(
            "worldcosplaysummit_ja",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
