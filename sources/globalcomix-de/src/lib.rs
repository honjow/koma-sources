#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.globalcomix.de.koma", name: "GlobalComix", version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2", language: "de", author: "Koma source contributors",
    description: "GlobalComix’s German catalogue includes independent comics such as science fiction and German translations of work from abroad. The platform carries page-format and vertical comics from publishers and independent creators. Public chapters and previews are readable here. Paid releases must be unlocked on the platform.", content_rating: "nsfw",
};
const METADATA: &[u8] = include_bytes!("../metadata.json");
const LANG: &[u8] = b"de";
const LANG_JSON: &[u8] = br#""de""#;
const WORK_PREFIX: &[u8] = b"gc:de:";
const CHAPTER_PREFIX: &[u8] = b"gcch:de:";
const PAGE_PREFIX: &[u8] = b"gcp:de:";
const DATA_SAVER_KEY: &[u8] = b"dataSaver_de";
const SHOW_LOCKED_KEY: &[u8] = b"showLockedChapters_de";
#[path = "../../globalcomix-ar/src/catalogue_exports.rs"]
mod koma_source_sdk;
include!("../../globalcomix_common.rs");
