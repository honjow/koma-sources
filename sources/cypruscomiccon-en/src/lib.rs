#![no_std]
const ID: &str = "com.cypruscomiccon.en.koma";
const NAME: &str = "Cyprus Comic Con Photos";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://new.cypruscomiccon.org";
const CLIENT: &str = "Koma-Source-cypruscomiccon-en/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str = "Cyprus Comic Con’s photo archive spans years of conventions, from the Mediterranean Cosplay Championship stage to photobooth portraits and community gatherings.";
const RATING: &str = "suggestive";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: LANG,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: RATING,
};
macro_rules! exports {
    () => {
        koma_source_sdk::koma_source_exports!("cypruscomiccon_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
