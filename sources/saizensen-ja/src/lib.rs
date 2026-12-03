#![no_std]
const ID: &str = "com.saizensen.ja.koma";
const NAME: &str = "最前線コミックス";
const LANG: &str = "ja";
const BASE: &str = "https://sai-zen-sen.jp";
const DESCRIPTION: &str = "The manga section of Seikaisha’s Japanese publishing site Sai-Zen-Sen runs original serials and adaptations such as The Garden of Sinners and Tsuki no Sango.";
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "saizensen_ja");};}
include!("runtime.rs");
include!("protocol.rs");
