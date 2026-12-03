#![no_std]
const ID: &str = "com.wpb.gravure.ja.koma";
const NAME: &str = "週プレNEWS グラビア";
const LANG: &str = "ja";
const LANG_BYTES: &[u8] = b"ja";
const BASE: &str = "https://wpb.shueisha.co.jp";
const CLIENT: &str = "Koma-Source-wpbgravure-ja/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str = "Shueisha’s Weekly Playboy groups studio and location portraits into public photo features, sometimes alongside Japanese interviews with the people in front of or behind the camera. Some galleries include nudity or adult themes.";
const RATING: &str = "explicit";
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
        koma_source_sdk::koma_source_exports!("wpbgravure_ja", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
