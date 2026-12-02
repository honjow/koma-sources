#![no_std]
const ID: &str = "com.starimpact.en.koma";
const NAME: &str = "Star Impact";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.starimpactcomic.com";
const CLIENT: &str = "Koma-Source-starimpact-en/0.1.0";
const DESCRIPTION: &str = "Star Impact is an English-language boxing webcomic by Jack McGee. Aster competes with her missing idol’s gloves, in a serial whose chapters are interspersed with guest comics.";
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
        koma_source_sdk::koma_source_exports!("starimpact_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
