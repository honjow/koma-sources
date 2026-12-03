#![no_std]

const ID: &str = "com.maliki.fr.koma";
const NAME: &str = "Maliki";
const LANG: &str = "fr";
const BASE: &str = "https://maliki.com";
const DESCRIPTION: &str = "Pink-haired Maliki and her cats Fëanor and Fleya go about their day until a little magic gets in the way. French cartoonist Souillon’s public strips follow friends and family through everyday mishaps and fantastical detours.";
const RATING: &str = "safe";
const IMAGE_REQUEST: bool = false;
const PAGING: bool = true;

include!("runtime.rs");
include!("site.rs");

koma_source_sdk::koma_source_exports!("maliki_fr", typed_chapters, chapter_failure);
