#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: LANG,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: "safe",
};
const ID: &str = "com.ganma.ja.koma";
const NAME: &str = "GANMA!";
const LANG: &str = "ja";
const DESCRIPTION: &str = "GANMA!’s Japanese originals range from the online-gaming rom-com My Love Story with Yamada-kun at Lv999 to the survival thriller Tasuketsu. Follow the weekly schedule or pick something from the completed-series shelf.";
const BASE: &str = "https://ganma.jp";
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "ganma_ja");};}
include!("runtime.rs");
include!("protocol.rs");
