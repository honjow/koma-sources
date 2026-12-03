#![no_std]
const ID: &str = "com.journeyupstream.en.koma";
const NAME: &str = "Journey Upstream";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.journeyupstreamcomic.com";
const CLIENT: &str = "Koma-Source-journeyupstream-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_ju";
const DESCRIPTION: &str = "A mismatched band of animals sets out together in Minna Sundberg’s full-color adventure. Their encounters and choices give the comic an episodic way to explore Christian faith. The author recommends it for teens and older readers.";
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
            "journeyupstream_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
