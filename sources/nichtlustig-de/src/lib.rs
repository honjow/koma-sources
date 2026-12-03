#![no_std]

const ID: &str = "com.nichtlustig.de.koma";
const NAME: &str = "NICHTLUSTIG";
const LANG: &str = "de";
const BASE: &str = "https://joscha.com";
const DESCRIPTION: &str = "German-language single-panel and short gag comic series launched online by Joscha Sauer in 2000, known for absurd dark humor starring lemmings, Death, and yetis.";
const RATING: &str = "suggestive";
const IMAGE_REQUEST: bool = false;
const PAGING: bool = true;

include!("runtime.rs");
include!("site.rs");

koma_source_sdk::koma_source_exports!("nichtlustig_de", typed_chapters, chapter_failure);
