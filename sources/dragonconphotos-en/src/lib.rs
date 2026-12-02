#![no_std]
const ID: &str = "com.dragonconphotos.en.koma";
const NAME: &str = "Dragon Con Photos · Adventures in Atlanta";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://adventuresinatlanta.com";
const CLIENT: &str = "Koma-Source-dragonconphotos-en/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str = "Atlanta’s local events publication follows Dragon Con with its camera, from the big downtown cosplay parade to the bustle of fans meeting inside the convention.";
const RATING: &str = "safe";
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
        koma_source_sdk::koma_source_exports!(
            "dragonconphotos_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
