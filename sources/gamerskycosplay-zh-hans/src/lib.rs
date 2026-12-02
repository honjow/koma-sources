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
const DESCRIPTION: &str = "游民星空娱乐版追踪各地 Cosplayer 发布的新图，把游戏角色的还原、反串和风格改编放在一起看。每组照片还常带着原作者和造型来历。";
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
