#![no_std]
const ID: &str = "com.4gamerscosplay.zh-hant.koma";
const NAME: &str = "4Gamers Cosplay";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://www.4gamers.com.tw";
const CLIENT: &str = "Koma-Source-4gamerscosplay-zh-hant/0.1.1";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str =
    "臺灣遊戲媒體4Gamers的角色扮演專欄，刊載WirForce賽事、展會及扮裝者見面會的攝影報導。部分內容面向成人。";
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
