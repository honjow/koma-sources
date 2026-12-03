#![no_std]

const ID: &str = "com.girlgenius.en.koma";
const NAME: &str = "Girl Genius";
const LANG: &str = "en";
const BASE: &str = "https://www.girlgeniusonline.com";
const DESCRIPTION: &str = "Airships, clockwork contraptions, and mad science drive this gaslamp fantasy where young inventor Agatha Heterodyne is swept into her family’s hidden past. Created by Phil and Kaja Foglio (recommended for teens and up).";
const RATING: &str = "suggestive";
const IMAGE_REQUEST: bool = true;

include!("runtime.rs");
include!("site.rs");

koma_source_sdk::koma_source_exports!("girlgenius_en", typed_chapters, chapter_failure);
