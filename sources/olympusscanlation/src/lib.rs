#![no_std]
const SOURCE_INFO:SourceInfo=SourceInfo{id:"com.olympusscanlation.koma",name:"Olympus Scanlation",language:"es",version:env!("CARGO_PKG_VERSION"),api_version:"0.2",author:"Koma source contributors",description:"Magic academies, second chances at life, and battles against ever tougher foes fill Olympus Scanlation’s Spanish-language webtoons. The fan group puts out chapters as each translation progresses.",content_rating:"safe"};
const BASE: &str = "https://olympusxyz.com";
const LANG_BYTES: &[u8] = b"es";
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "olympusscanlation");};}
include!("runtime.rs");
include!("protocol.rs");
