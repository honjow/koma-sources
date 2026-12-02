#![no_std]

const ID: &str = "com.mangaz.ja.koma";
const NAME: &str = "マンガ図書館Z";
const LANG: &str = "ja";
const BASE: &str = "https://www.mangaz.com";
const DESCRIPTION: &str = "Manga Library Z is a Japanese digital manga service run by J Comic Terrace. It grew out of Ken Akamatsu’s J-Comi and republishes licensed manga, including out-of-print titles.";

include!("runtime.rs");
include!("protocol.rs");

koma_source_sdk::koma_source_exports!("mangaz_ja", typed_chapters, chapter_failure);
