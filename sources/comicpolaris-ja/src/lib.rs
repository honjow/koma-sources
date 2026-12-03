#![no_std]
const ID: &str = "com.comicpolaris.ja.koma";
const NAME: &str = "COMICポラリス";
const LANG: &str = "ja";
const BASE: &str = "https://kirapo.jp";
const DESCRIPTION: &str = "A middle-aged man secretly loves cute things, and a cartoonist treats her cat as a partner in everyday life. Relationships and the small moments of sharing a home are recurring themes in Flex Comix’s manga for women.";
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
