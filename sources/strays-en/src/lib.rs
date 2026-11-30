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
const DESCRIPTION: &str = "A young wolf-shifter named Meela and a taciturn mercenary named Feral uncover their pasts in the world of Meoley. The creators’ site has all three volumes and the epilogue.";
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
