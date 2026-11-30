#![no_std]
const ID: &str = "com.daughterofthelilies.en.koma";
const NAME: &str = "Daughter of the Lilies";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.daughterofthelilies.com";
const CLIENT: &str = "Koma-Source-daughterofthelilies-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_daughterofthelilies";
const DESCRIPTION: &str = "A masked mage named Thistle finds her place among a band of monster hunters. Read the two books of Meg Syverud and Jessica Weaver’s fantasy comic as published on the creators’ site.";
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
        koma_source_sdk::koma_source_exports!(
            "daughterofthelilies_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
