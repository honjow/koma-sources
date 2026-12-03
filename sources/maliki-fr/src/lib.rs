#![no_std]

const ID: &str = "com.maliki.fr.koma";
const NAME: &str = "Maliki";
const LANG: &str = "fr";
const BASE: &str = "https://maliki.com";
const DESCRIPTION: &str = "French-language webcomic by cartoonist Souillon mixing everyday slice-of-life humor with fantasy around the title heroine, her cats, family, and friends; also published in print.";
const RATING: &str = "safe";
const IMAGE_REQUEST: bool = false;
const PAGING: bool = true;

include!("runtime.rs");
include!("site.rs");

koma_source_sdk::koma_source_exports!("maliki_fr", typed_chapters, chapter_failure);
