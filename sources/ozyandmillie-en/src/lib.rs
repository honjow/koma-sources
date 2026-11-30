#![no_std]
const ID: &str = "com.ozyandmillie.en.koma";
const NAME: &str = "Ozy and Millie";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://ozyandmillie.org";
const CLIENT: &str = "Koma-Source-ozyandmillie-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_om";
const DESCRIPTION: &str = "Dana Simpson’s strip follows two young foxes, mischievous Millie and thoughtful Ozy, through school, friendship and the occasional dragon. Read the 1998–2008 author archive.";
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
        koma_source_sdk::koma_source_exports!("ozyandmillie_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
