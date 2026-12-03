#![no_std]
const SOURCE_INFO:SourceInfo=SourceInfo {
 id:"com.globalcomix.it.koma",name:"GlobalComix",version:env!("CARGO_PKG_VERSION"),api_version:"0.2",
 language:"it",author:"Koma source contributors",description:"Italian-language serials share a catalogue with Italian translations of comics from abroad. Publishers and independent creators release digital comics on GlobalComix in traditional page and vertical formats. Public chapters and previews are readable here. Paid chapters follow GlobalComix’s access terms.",content_rating:"nsfw",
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
