#![no_std]
const ID: &str = "com.comicnettai.ja.koma";
const NAME: &str = "COMIC熱帯";
const LANG: &str = "ja";
const BASE: &str = "https://www.comicnettai.com";
const DESCRIPTION: &str = "Kobunsha’s COMIC Nettai publishes original manga such as そばギャルとおじさん and こいしとこさめの旅チャンネル. Read the publisher’s currently public episodes, including travel and everyday-life serials.";
const POPULAR_PAGED: bool = true;
const LATEST_PAGED: bool = false;
const LANG_BYTES: &[u8] = LANG.as_bytes();
const METADATA: &[u8] = include_bytes!("../metadata.json");
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: LANG,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: "safe",
};
macro_rules! exports {()=>{koma_source_sdk::koma_source_exports!(@common "comicnettai_ja");};}
include!("runtime.rs");
include!("protocol.rs");
