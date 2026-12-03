#![no_std]

const ID: &str = "com.mangaz.ja.koma";
const NAME: &str = "マンガ図書館Z";
const LANG: &str = "ja";
const BASE: &str = "https://www.mangaz.com";
const DESCRIPTION: &str = "Out-of-print manga and stories that never made it into collected volumes return with the rights holders’ permission. Manga artist Ken Akamatsu launched J-Comi with his own Love Hina. You can read full volumes open to guests.";

include!("runtime.rs");
include!("protocol.rs");

koma_source_sdk::koma_source_exports!("mangaz_ja", typed_chapters, chapter_failure);
