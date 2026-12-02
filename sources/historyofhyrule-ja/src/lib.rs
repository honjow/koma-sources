#![no_std]
const ID: &str = "com.historyofhyrule.ja.koma";
const NAME: &str = "History of Hyrule (日本語)";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://historyofhyrule.com";
const CLIENT: &str = "Koma-Source-historyofhyrule-ja/0.1.0";
const DESCRIPTION: &str = "History of Hyrule is an archive maintained by Melora. Its Japanese manga collection includes collected volumes and short adaptations of The Legend of Zelda by Ran Maru and other artists.";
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
            "historyofhyrule_ja",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
