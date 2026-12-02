#![no_std]
const SOURCE_INFO:SourceInfo=SourceInfo{id:"com.olympusscanlation.koma",name:"Olympus Scanlation",language:"es",version:env!("CARGO_PKG_VERSION"),api_version:"0.2",author:"Koma source contributors",description:"A Spanish-language scanlation group with regular updates of magic-academy, fantasy reincarnation, and action webtoons. Follow the characters as they grow stronger with each new challenge.",content_rating:"safe"};
const BASE: &str = "https://olympusxyz.com";
const LANG_BYTES: &[u8] = b"es";
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "olympusscanlation");};}
include!("runtime.rs");
include!("protocol.rs");
