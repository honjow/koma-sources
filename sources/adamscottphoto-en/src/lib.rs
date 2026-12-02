#![no_std]
const ID: &str = "com.adamscottphoto.en.koma";
const NAME: &str = "Adam Scott Photography";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://justadamscott.me";
const CLIENT: &str = "Koma-Source-adamscottphoto-en/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Adam Scott shoots DragonCon on 35mm film. His galleries span several conventions, preserving the costumes and expressions of cosplayers in grain-rich portraits.";
const RATING: &str = "suggestive";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: LANG,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: RATING,
};
macro_rules! exports {
    () => {
        koma_source_sdk::koma_source_exports!("adamscottphoto_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
