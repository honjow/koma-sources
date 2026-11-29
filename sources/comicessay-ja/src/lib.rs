#![no_std]
const ID: &str = "com.comicessay.ja.koma";
const NAME: &str = "コミックエッセイ劇場";
const LANG: &str = "ja";
const BASE: &str = "https://www.comic-essay.com";
const DESCRIPTION: &str = "KADOKAWA’s Comic Essay Gekijō publishes illustrated stories about everyday life, including かみさまキツネとサラリーマン4 and 父と暮らす 90歳の父と始めるふたり暮らし. Browse the publisher’s public manga serials by topic.";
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
