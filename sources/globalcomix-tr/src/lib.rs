#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
 id:"com.globalcomix.tr.koma",name:"GlobalComix",version:env!("CARGO_PKG_VERSION"),api_version:"0.2",
 language:"tr",author:"Koma source contributors",description:"Turkish-language indie creators on GlobalComix bring superpowers into work and family life, give a teenager powers in his sleep and send pirates into a struggle over magic and gunpowder.",content_rating:"nsfw",
};
const METADATA: &[u8] = include_bytes!("../metadata.json");
const LANG: &[u8] = b"tr";
const LANG_JSON: &[u8] = br#""tr""#;
const WORK_PREFIX: &[u8] = b"gc:tr:";
const CHAPTER_PREFIX: &[u8] = b"gcch:tr:";
const PAGE_PREFIX: &[u8] = b"gcp:tr:";
const DATA_SAVER_KEY: &[u8] = b"dataSaver_tr";
const SHOW_LOCKED_KEY: &[u8] = b"showLockedChapters_tr";
#[path = "../../globalcomix-ar/src/catalogue_exports.rs"]
mod koma_source_sdk;
include!("../../globalcomix_common.rs");
