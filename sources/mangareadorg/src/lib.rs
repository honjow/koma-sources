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
const ID: &str = "com.mangareadorg.koma";
const NAME: &str = "MangaRead.org";
const LANG: &str = "en";
const DESCRIPTION: &str = "MangaRead.org puts Japanese series you can binge alongside ongoing martial-arts, cultivation and otherworldly management stories in an English library spanning manga, manhwa and manhua.";
const BASE: &str = "https://www.mangaread.org";
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "mangareadorg");};}
include!("runtime.rs");
include!("protocol.rs");
