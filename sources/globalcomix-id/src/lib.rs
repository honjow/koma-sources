#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.globalcomix.id.koma", name: "GlobalComix", version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2", language: "id", author: "Koma source contributors",
    description: "Original comics by Indonesian creators appear alongside Indonesian editions of work from abroad. Publishers and indie creators release digital comics on GlobalComix in both page and vertical formats. Reading here covers public chapters and previews. The platform sets access to paid releases.", content_rating: "nsfw",
};
const METADATA: &[u8] = include_bytes!("../metadata.json");
const LANG: &[u8] = b"id";
const LANG_JSON: &[u8] = br#""id""#;
const WORK_PREFIX: &[u8] = b"gc:id:";
const CHAPTER_PREFIX: &[u8] = b"gcch:id:";
const PAGE_PREFIX: &[u8] = b"gcp:id:";
const DATA_SAVER_KEY: &[u8] = b"dataSaver_id";
const SHOW_LOCKED_KEY: &[u8] = b"showLockedChapters_id";
#[path = "../../globalcomix-ar/src/catalogue_exports.rs"]
mod koma_source_sdk;
include!("../../globalcomix_common.rs");
