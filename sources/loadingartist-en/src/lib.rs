#![no_std]
const ID: &str = "com.loadingartist.en.koma";
const NAME: &str = "Loading Artist";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://loadingartist.com";
const CLIENT: &str = "Koma-Source-loadingartist-en/0.1.0";
const HAS_SETTINGS: bool = false;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_la";
const DESCRIPTION: &str = "Procrastination, awkward moments at work, and cats getting in the way are setups for Gregor Czaykowski’s colorful gag strips. The last panel often takes the joke somewhere unexpected, and each strip stands on its own.";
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
        koma_source_sdk::koma_source_exports!("loadingartist_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
