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
const DESCRIPTION: &str = "MangaBox is a Japanese publisher platform featuring original serials such as 俺の死亡フラグが留まるところを知らない. This edition reads publicly available comic episodes and excludes rentals, purchases and explicitly adult titles.";
const BASE: &str = "https://www.mangabox.me";
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "mangabox_ja");};}
include!("runtime.rs");
include!("protocol.rs");
