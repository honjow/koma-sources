#![no_std]
const SOURCE_INFO:SourceInfo=SourceInfo {
 id:"com.globalcomix.it.koma",name:"GlobalComix",version:env!("CARGO_PKG_VERSION"),api_version:"0.2",
 language:"it",author:"Koma source contributors",description:"GlobalComix in Italian features indie stories about a silent prince in a world of voice magic and superpowers on the streets of Milan, alongside Italian editions of comics from abroad.",content_rating:"nsfw",
};
const METADATA: &[u8] = include_bytes!("../metadata.json");
const LANG: &[u8] = b"it";
const LANG_JSON: &[u8] = br#""it""#;
const WORK_PREFIX: &[u8] = b"gc:it:";
const CHAPTER_PREFIX: &[u8] = b"gcch:it:";
const PAGE_PREFIX: &[u8] = b"gcp:it:";
const DATA_SAVER_KEY: &[u8] = b"dataSaver_it";
const SHOW_LOCKED_KEY: &[u8] = b"showLockedChapters_it";
#[path = "../../globalcomix-ar/src/catalogue_exports.rs"]
mod koma_source_sdk;
include!("../../globalcomix_common.rs");
