#![no_std]
const ID: &str = "com.diggercomic.en.koma";
const NAME: &str = "Digger";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://diggercomic.com";
const CLIENT: &str = "Koma-Source-diggercomic-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = false;
const ORDER_KEY: &str = "chapterOrder_dg";
const DESCRIPTION: &str = "A practical wombat digs into an unfamiliar temple and gets tangled up with gods and shadows. Ursula Vernon tells the finished story in black and white with a dry wit. It won the Hugo Award for Best Graphic Story.";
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
macro_rules! exports {
    () => {
        koma_source_sdk::koma_source_exports!("diggercomic_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
