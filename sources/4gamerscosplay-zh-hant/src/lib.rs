#![no_std]
const ID: &str = "com.4gamerscosplay.zh-hant.koma";
const NAME: &str = "4Gamers Cosplay";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://www.4gamers.com.tw";
const CLIENT: &str = "Koma-Source-4gamerscosplay-zh-hant/0.1.1";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str =
    "從 WirForce Cosplay 大賽決賽走秀到 Coser 見面會，跟著台灣 4Gamers 的現場照看選手用道具還原角色。部分內容限成人。";
const RATING: &str = "explicit";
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
            "4gamerscosplay_zh_hant",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
