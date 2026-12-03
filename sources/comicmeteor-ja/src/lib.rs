#![no_std]
const ID: &str = "com.comicmeteor.ja.koma";
const NAME: &str = "COMICメテオ";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://kirapo.jp";
const CLIENT: &str = "Koma-Source-comicmeteor-ja/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "A snake-tailed demon keeps plotting against the girl who summoned her in Dropkick on My Devil!, a supernatural roommate comedy. Flex Comix’s magazine also runs fantasy adventures.";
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
        koma_source_sdk::koma_source_exports!("comicmeteor_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
