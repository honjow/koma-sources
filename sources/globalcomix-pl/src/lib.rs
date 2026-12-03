#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
 id:"com.globalcomix.pl.koma",name:"GlobalComix",version:env!("CARGO_PKG_VERSION"),api_version:"0.2",
 language:"pl",author:"Koma source contributors",description:"Polish-language indie comics range from short works to serials. GlobalComix also carries publisher releases, with both page-based and vertical comics on the platform. Only publicly released content and previews are readable here. Paid chapters follow GlobalComix’s access terms.",content_rating:"nsfw",
};
const METADATA: &[u8] = include_bytes!("../metadata.json");
const LANG: &[u8] = b"pl";
const LANG_JSON: &[u8] = br#""pl""#;
const WORK_PREFIX: &[u8] = b"gc:pl:";
const CHAPTER_PREFIX: &[u8] = b"gcch:pl:";
const PAGE_PREFIX: &[u8] = b"gcp:pl:";
const DATA_SAVER_KEY: &[u8] = b"dataSaver_pl";
const SHOW_LOCKED_KEY: &[u8] = b"showLockedChapters_pl";
#[path = "../../globalcomix-ar/src/catalogue_exports.rs"]
mod koma_source_sdk;
include!("../../globalcomix_common.rs");
