#![no_std]
const ID: &str = "com.gnncosplay.zh.hant.koma";
const NAME: &str = "巴哈姆特 GNN Cosplay 圖集";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://gnn.gamer.com.tw";
const CLIENT: &str = "Koma-Source-gnncosplay-zh-hant/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "巴哈姆特記者走進開拓動漫祭和亞洲動漫創作展，拍下臺灣角色扮演者的服裝細節、道具與合影，留下展場裡的人情味。";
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
            "gnncosplay_zh_hant",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
