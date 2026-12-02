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
const DESCRIPTION: &str = "Yawaraka Spirits is a Japanese online manga magazine in Shogakukan's Big Comic Spirits line, publishing original serials and one-shots.";
const BASE: &str = "https://yawaspi.com";
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "yawaspi_ja");};}
include!("runtime.rs");
include!("protocol.rs");
