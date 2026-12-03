#![no_std]
const ID: &str = "com.strays.en.koma";
const NAME: &str = "Strays";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.straysonline.com";
const CLIENT: &str = "Koma-Source-strays-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_strays";
const DESCRIPTION: &str = "Meela, an orphan who can turn into a wolf, insists on tagging along with Feral, a mercenary who doesn’t speak and has little interest in company. Samantha Whitten and Stacey Pefferkorn draw their encounters with strange creatures and the past they uncover along the way. All three volumes and the epilogue are complete.";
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
macro_rules! exports {
    () => {
        koma_source_sdk::koma_source_exports!("strays_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
