#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
 id:"com.globalcomix.ar.koma",name:"GlobalComix",version:env!("CARGO_PKG_VERSION"),api_version:"0.2",
 language:"ar",author:"Koma source contributors",description:"Independent originals and Arabic translations of comics from abroad share the Arabic catalogue. Publishers and indie creators release traditional page comics and vertical webcomics on GlobalComix. Only public pages and previews are readable here. Paid chapters follow the platform’s access rules.",content_rating:"nsfw",
};
const METADATA: &[u8] = include_bytes!("../metadata.json");
const LANG: &[u8] = b"ar";
const LANG_JSON: &[u8] = br#""ar""#;
const WORK_PREFIX: &[u8] = b"gc:ar:";
const CHAPTER_PREFIX: &[u8] = b"gcch:ar:";
const PAGE_PREFIX: &[u8] = b"gcp:ar:";
const DATA_SAVER_KEY: &[u8] = b"dataSaver_ar";
const SHOW_LOCKED_KEY: &[u8] = b"showLockedChapters_ar";
#[path = "catalogue_exports.rs"]
mod koma_source_sdk;
include!("../../globalcomix_common.rs");
