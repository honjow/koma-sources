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
const ID: &str = "com.yawaspi.ja.koma";
const NAME: &str = "やわらかスピリッツ";
const LANG: &str = "ja";
const DESCRIPTION: &str = "Shogakukan’s Japanese web manga magazine Yawaraka Spirits includes 異世界失格 (No Longer Allowed in Another World). Only publicly linked chapters are offered; explicitly adult-labelled cards are excluded.";
const BASE: &str = "https://yawaspi.com";
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "yawaspi_ja");};}
include!("runtime.rs");
include!("protocol.rs");
