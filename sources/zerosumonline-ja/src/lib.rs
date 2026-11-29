#![no_std]
const ID: &str = "com.zerosumonline.ja.koma";
const NAME: &str = "ゼロサムオンライン";
const LANG: &str = "ja";
const BASE: &str = "https://zerosumonline.com";
const DESCRIPTION: &str = "Ichijinsha’s Zero-Sum Online features fantasy and romance manga such as 馬鹿な女は愛せない、と離縁されましたので……！ and 悪役のご令息のどうにかしたい日常. This source reads the serial episodes currently offered free on the official site.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "zerosumonline_ja");};}
include!("runtime.rs");
include!("protocol.rs");
