#![no_std]
const ID: &str = "com.howtobeawerewolf.en.koma";
const NAME: &str = "How to Be a Werewolf";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.howtobeawerewolf.com";
const CLIENT: &str = "Koma-Source-howtobeawerewolf-en/0.1.0";
const HAS_SETTINGS: bool = true;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_howtobeawerewolf";
const DESCRIPTION: &str = "Bitten as a child, Malaya keeps her werewolf side hidden until she meets another werewolf in her family’s coffee shop. Shawn Lenore’s small-town fantasy follows her as she gradually learns to trust others.";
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
        koma_source_sdk::koma_source_exports!(
            "howtobeawerewolf_en",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
