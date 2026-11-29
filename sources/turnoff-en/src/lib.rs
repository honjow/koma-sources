#![no_std]
const ID: &str = "com.turnoff.en.koma";
const NAME: &str = "turnoff.us";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://turnoff.us";
const CLIENT: &str = "Koma-Source-turnoff-en/0.1.0";
const HAS_SETTINGS: bool = false;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_to";
const DESCRIPTION: &str = "Daniel Stori draws short comics about Linux commands, operating systems and enterprise software development. Shell pipes, Git submodules and the Blue Screen of Death get their turn as the punchline.";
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
        koma_source_sdk::koma_source_exports!("turnoff_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
