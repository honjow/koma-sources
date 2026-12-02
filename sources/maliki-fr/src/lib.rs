#![no_std]

const ID: &str = "com.maliki.fr.koma";
const NAME: &str = "Maliki";
const LANG: &str = "fr";
const BASE: &str = "https://maliki.com";
const DESCRIPTION: &str = "Maliki is a French-language webcomic by the cartoonist Souillon. It follows the title character, her family, and friends, mixing everyday episodes with fantasy. The comic has also been published in print.";
const RATING: &str = "safe";
const IMAGE_REQUEST: bool = false;
const PAGING: bool = true;

include!("runtime.rs");
include!("site.rs");

koma_source_sdk::koma_source_exports!("maliki_fr", typed_chapters, chapter_failure);
