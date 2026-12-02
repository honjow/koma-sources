#![no_std]
const SOURCE_INFO:SourceInfo=SourceInfo{id:"com.novelcool.koma",name:"NovelCool",language:"en",version:env!("CARGO_PKG_VERSION"),api_version:"0.2",author:"Koma source contributors",description: "An English-language comics collection grown out of a light-novel site, spanning long webtoons adapted from Asian web fiction and fan strips inspired by game worlds.",content_rating:"safe"};
const BASE: &str = "https://www.novelcool.com";
const LANG_BYTES: &[u8] = b"en";
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "novelcool");};}
include!("runtime.rs");
include!("protocol.rs");
