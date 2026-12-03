#![no_std]
const ID: &str = "com.torchcomics.ja.koma";
const NAME: &str = "トーチweb";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://to-ti.in";
const CLIENT: &str = "Koma-Source-torchcomics-ja/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str = "Haruko Michikusa finds a wry sort of humor in her experience of psychiatric hospitalization in Michikusa Nikki. LEED Publishing’s Torch also makes room for folklore and formal experimentation in Japanese serials and one-shots. Reading covers the episodes the editors have made public.";
const RATING: &str = "safe";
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
        koma_source_sdk::koma_source_exports!("torchcomics_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
