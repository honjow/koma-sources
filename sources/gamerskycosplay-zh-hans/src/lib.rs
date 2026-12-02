#![no_std]
const ID: &str = "com.gamerskycosplay.zh-hans.koma";
const NAME: &str = "游民星空 Cosplay";
const LANG: &str = "zh-Hans";
const LANG_BYTES: &[u8] = b"zh-Hans";
const BASE: &str = "https://www.gamersky.com";
const CLIENT: &str = concat!(
    "Koma-Source-gamerskycosplay-zh-hans/",
    env!("CARGO_PKG_VERSION")
);
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "中国游戏媒体游民星空的角色扮演栏目，刊载游戏与动漫造型的棚拍及漫展现场照片。";
const RATING: &str = "suggestive";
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
            "gamerskycosplay_zh_hans",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
