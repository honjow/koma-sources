#![no_std]
const ID: &str = "com.monkeyuser.en.koma";
const NAME: &str = "MonkeyUser";
const LANG: &str = "en";
const LANG_BYTES: &[u8] = b"en";
const BASE: &str = "https://www.monkeyuser.com";
const CLIENT: &str = "Koma-Source-monkeyuser-en/0.1.0";
const HAS_SETTINGS: bool = false;
const HAS_FILTERS: bool = true;
const ORDER_KEY: &str = "chapterOrder_mu";
const DESCRIPTION: &str = "MonkeyUser turns software development into colourful short comics, from Null Pointer to 10x. Its monkeys and development teams find humour in debugging, backups, product requirements and changing tools; this edition preserves the public archive and original captions dating back to 2016.";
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
        koma_source_sdk::koma_source_exports!("monkeyuser_en", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
