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
const ID: &str = "com.mangabox.ja.koma";
const NAME: &str = "MangaBox";
const LANG: &str = "ja";
const DESCRIPTION: &str = "Originally launched by DeNA as a weekly manga magazine for phones, MangaBox was home to Love and Lies and publishes web-novel adaptations such as My Death Flags Show No Sign of Ending. You can read the chapters open to guests.";
const BASE: &str = "https://www.mangabox.me";
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "mangabox_ja");};}
include!("runtime.rs");
include!("protocol.rs");
