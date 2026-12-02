#![no_std]
const SOURCE_INFO:SourceInfo=SourceInfo{id:"com.comicskingdom.koma",name:"Comics Kingdom",language:"en",version:env!("CARGO_PKG_VERSION"),api_version:"0.2",author:"Koma source contributors",description:"King Features’ newspaper-comics archive spans nearly a century, from Blondie and Popeye to the daily strips and editorial cartoons still running today.",content_rating:"safe"};
const BASE: &str = "https://comicskingdom.com";
const LANG_BYTES: &[u8] = b"en";
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "comicskingdom");};}
include!("runtime.rs");
include!("protocol.rs");
