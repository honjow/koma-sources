#![no_std]

const ID: &str = "com.girlgenius.en.koma";
const NAME: &str = "Girl Genius";
const LANG: &str = "en";
const BASE: &str = "https://www.girlgeniusonline.com";
const DESCRIPTION: &str = "English gaslamp fantasy comic by Phil and Kaja Foglio that evolved from print to a long-running webcomic starring Agatha Heterodyne amid airships and mad science.";
const RATING: &str = "suggestive";
const IMAGE_REQUEST: bool = true;

include!("runtime.rs");
include!("site.rs");

koma_source_sdk::koma_source_exports!("girlgenius_en", typed_chapters, chapter_failure);
