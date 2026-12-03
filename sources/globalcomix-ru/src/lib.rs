#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.globalcomix.ru.koma", name: "GlobalComix", version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2", language: "ru", author: "Koma source contributors",
    description: "The Russian catalogue includes self-published science fiction and other indie comics alongside Russian editions of works from other languages. GlobalComix carries releases from publishers and indie creators in page and vertical formats. Only public chapters and previews are readable here. Paid chapters follow the platform’s access terms.", content_rating: "nsfw",
};
const METADATA: &[u8] = include_bytes!("../metadata.json");
const LANG: &[u8] = b"ru";
const LANG_JSON: &[u8] = br#""ru""#;
const WORK_PREFIX: &[u8] = b"gc:ru:";
const CHAPTER_PREFIX: &[u8] = b"gcch:ru:";
const PAGE_PREFIX: &[u8] = b"gcp:ru:";
const DATA_SAVER_KEY: &[u8] = b"dataSaver_ru";
const SHOW_LOCKED_KEY: &[u8] = b"showLockedChapters_ru";
#[path = "../../globalcomix-ar/src/catalogue_exports.rs"]
mod koma_source_sdk;
include!("../../globalcomix_common.rs");
