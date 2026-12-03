#![no_std]
const ID: &str = "com.comicessay.ja.koma";
const NAME: &str = "コミックエッセイ劇場";
const LANG: &str = "ja";
const BASE: &str = "https://www.comic-essay.com";
const DESCRIPTION: &str = "Moving back in with a ninety-year-old father makes everyday meals and caregiving part of the story. Kadokawa’s comics draw on lived experience as well as fiction inspired by ordinary life.";
const POPULAR_PAGED: bool = true;
const LATEST_PAGED: bool = true;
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "comicessay_ja");};}
include!("runtime.rs");
include!("protocol.rs");
