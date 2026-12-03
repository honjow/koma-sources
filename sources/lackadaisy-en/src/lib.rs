#![no_std]
const ID: &str = "com.lackadaisy.en.koma";
const NAME: &str = "Lackadaisy";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://lackadaisy.com";
const CLIENT: &str = "Koma-Source-lackadaisy-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_ld";
const DESCRIPTION: &str = "In Prohibition-era St. Louis, Rocky and his fellow cats run liquor for a speakeasy. Tracy J. Butler’s main story pairs meticulously drawn Jazz Age settings with gang rivalries and dry humor. The author rates it roughly PG-13.";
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
        koma_source_sdk::koma_source_exports!("lackadaisy_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
