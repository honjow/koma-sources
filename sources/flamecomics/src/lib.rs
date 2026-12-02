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
const ID: &str = "com.flamecomics.koma";
const NAME: &str = "Flame Comics";
const LANG: &str = "en";
const DESCRIPTION: &str = "Keep up with frequent English updates of popular Korean webcomics. Long series about surviving the apocalypse, clearing tower-defense stages, or going back in time to turn the tables are the main draw.";
const BASE: &str = "https://flamecomics.xyz";
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "flamecomics");};}
include!("runtime.rs");
include!("protocol.rs");
