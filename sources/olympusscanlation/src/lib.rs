#![no_std]
const SOURCE_INFO:SourceInfo=SourceInfo{id:"com.olympusscanlation.koma",name:"Olympus Scanlation",language:"es",version:env!("CARGO_PKG_VERSION"),api_version:"0.2",author:"Koma source contributors",description:"Spanish fan-translation group site primarily publishing Spanish translations of fantasy, reincarnation, magic academy, and action webtoons.",content_rating:"safe"};
const BASE: &str = "https://olympusxyz.com";
const LANG_BYTES: &[u8] = b"es";
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "olympusscanlation");};}
include!("runtime.rs");
include!("protocol.rs");
