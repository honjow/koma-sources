#![no_std]
const ID: &str = "com.badmachinery.en.koma";
const NAME: &str = "Bad Machinery";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://badmachinery.com";
const CLIENT: &str = "Koma-Source-badmachinery/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_badmachinery";
const DESCRIPTION: &str = "British cartoonist John Allison’s own site follows Lottie and friends in Solver, where strange mysteries mingle with quick British banter and small-town relationships.";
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
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "badmachinery_en");};}
include!("runtime.rs");
include!("protocol.rs");
