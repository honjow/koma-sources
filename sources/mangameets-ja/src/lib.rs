#![no_std]
const ID: &str = "com.mangameets.ja.koma";
const NAME: &str = "マンガMeets";
const LANG: &str = "ja";
const BASE: &str = "https://manga-meets.jp";
const DESCRIPTION: &str = "Shueisha’s submission platform for shōjo and josei manga creators, featuring works such as 恋の1コマ (恋コマ) and discovery by views or editor interest. This edition reads public manga and excludes the Sexy category and restricted content.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "mangameets_ja");};}
include!("runtime.rs");
include!("protocol.rs");
