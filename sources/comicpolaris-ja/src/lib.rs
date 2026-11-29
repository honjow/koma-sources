#![no_std]
const ID: &str = "com.comicpolaris.ja.koma";
const NAME: &str = "COMICポラリス";
const LANG: &str = "ja";
const BASE: &str = "https://kirapo.jp";
const DESCRIPTION: &str = "Flex Comix’s COMIC Polaris publishes character-driven manga including 同居人はひざ、時々、頭のうえ。 and おじさんはカワイイものがお好き。. This edition covers the Polaris label on Kiraboshi Portal and its public episodes, excluding the portal’s other labels.";
const POPULAR_PAGED: bool = true;
const LATEST_PAGED: bool = false;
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "comicpolaris_ja");};}
include!("runtime.rs");
include!("protocol.rs");
