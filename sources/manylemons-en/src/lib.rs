#![no_std]
const ID: &str = "com.manylemons.en.koma";
const NAME: &str = "ManyLemons Cosplay Gallery";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.manylemons.co.uk";
const CLIENT: &str = "Koma-Source-manylemons-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "From London conventions to costume balls, ManyLemons has photographed UK cosplay since 2002. The event albums preserve years of stage appearances and offstage group shots.";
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
        koma_source_sdk::koma_source_exports!("manylemons_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
