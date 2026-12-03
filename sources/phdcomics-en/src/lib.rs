#![no_std]
const ID: &str = "com.phdcomics.en.koma";
const NAME: &str = "PHD Comics";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://phdcomics.com";
const CLIENT: &str = "Koma-Source-phdcomics-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_phd";
const DESCRIPTION: &str = "An unnamed grad student lives on revisions and coffee, while veteran Mike Slackenerny has mastered the art of looking busy. Jorge Cham takes aim at adviser meetings, lab politics, and degrees that never seem to end. The public English archive runs through 2018.";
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
        koma_source_sdk::koma_source_exports!("phdcomics_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
