#![no_std]
const ID: &str = "com.17173cosplay.zh-hans.koma";
const NAME: &str = "17173 Cosplay";
const LANG: &str = "zh-Hans";
const LANG_BYTES: &[u8] = b"zh-Hans";
const BASE: &str = "https://news.17173.com";
const CLIENT: &str = concat!(
    "Koma-Source-17173cosplay-zh-hans/",
    env!("CARGO_PKG_VERSION")
);
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "老牌游戏门户 17173 的 COS 专栏常把角色名和出镜者一起放在标题里。从国产网游到动画，喜欢的角色有了真人演绎，也能顺着名字发现更多同好作品。";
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
            "17173cosplay_zh_hans",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
