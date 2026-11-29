#![no_std]
const ID: &str = "com.jumprookie.ja.koma";
const NAME: &str = "ジャンプルーキー！";
const LANG: &str = "ja";
const BASE: &str = "https://rookie.shonenjump.com";
const DESCRIPTION: &str = "Shueisha’s Jump Rookie! publishes creator-submitted manga such as 18歳の友人に追いつく話 and 縁起. Browse the public popularity showcase, new submissions and genre recommendations.";
const POPULAR_PAGED: bool = false;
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "jumprookie_ja");};}
include!("runtime.rs");
include!("protocol.rs");
