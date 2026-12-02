#![no_std]
const SOURCE_INFO:SourceInfo=SourceInfo{id:"com.comicskingdom.koma",name:"Comics Kingdom",language:"en",version:env!("CARGO_PKG_VERSION"),api_version:"0.2",author:"Koma source contributors",description:"Comics Kingdom is an English-language site operated by the American syndicate King Features. Its catalog includes newspaper comic strips, editorial cartoons and historical archives.",content_rating:"safe"};
const BASE: &str = "https://comicskingdom.com";
const LANG_BYTES: &[u8] = b"en";
const METADATA: &[u8] = include_bytes!("../metadata.json");
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "comicskingdom");};}
include!("runtime.rs");
include!("protocol.rs");
