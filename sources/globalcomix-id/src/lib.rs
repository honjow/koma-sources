#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.globalcomix.id.koma", name: "GlobalComix", version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2", language: "id", author: "Koma source contributors",
    description: "GlobalComix in Indonesian features local creators’ comics about the Mataram Sultanate and museum adventures in Semarang, alongside Indonesian editions of indie cyberpunk stories from abroad.", content_rating: "nsfw",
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
