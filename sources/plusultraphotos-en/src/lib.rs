#![no_std]
const ID: &str = "com.plusultraphotos.en.koma";
const NAME: &str = "Plus Ultra Event Photos";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://plusultraentertainment.com";
const CLIENT: &str = "Koma-Source-plusultraphotos-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "From AnimeNYC after-parties and Awesome Con catwalks to convention photo booths, different photographers give costumes and stage moments their own look.";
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
        koma_source_sdk::koma_source_exports!(
            "plusultraphotos_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
