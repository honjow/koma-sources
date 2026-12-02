#![no_std]

const ID: &str = "com.girlgenius.en.koma";
const NAME: &str = "Girl Genius";
const LANG: &str = "en";
const BASE: &str = "https://www.girlgeniusonline.com";
const DESCRIPTION: &str = "Girl Genius is an English-language fantasy comic by Phil and Kaja Foglio. Originally published as a periodical, it continued online and follows Agatha Heterodyne in a world of airships, elaborate machinery, and experimental science.";
const RATING: &str = "suggestive";
const IMAGE_REQUEST: bool = true;

include!("runtime.rs");
include!("site.rs");

koma_source_sdk::koma_source_exports!("girlgenius_en", typed_chapters, chapter_failure);
