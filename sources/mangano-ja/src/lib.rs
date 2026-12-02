#![no_std]
const ID: &str = "com.mangano.ja.koma";
const NAME: &str = "マンガノ";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://manga-no.com";
const CLIENT: &str = "Koma-Source-mangano-ja/0.1.1";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Built by Hatena and Shueisha, Manga-no is a Japanese site where creators publish their own comics. Take your time browsing personal essays, indie fantasy and manga contest entries, then see what else your favorite artists are creating.";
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
        koma_source_sdk::koma_source_exports!("mangano_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
