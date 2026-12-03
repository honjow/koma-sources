#![no_std]

const ID: &str = "com.nichtlustig.de.koma";
const NAME: &str = "NICHTLUSTIG";
const LANG: &str = "de";
const BASE: &str = "https://joscha.com";
const DESCRIPTION: &str = "Joscha Sauer gives yetis, lemmings, and even Death and his poodle everyday problems of their own. The punch lines are dry and the situations absurd. This selection contains the public German-language cartoons.";
const RATING: &str = "suggestive";
const IMAGE_REQUEST: bool = false;
const PAGING: bool = true;

include!("runtime.rs");
include!("site.rs");

koma_source_sdk::koma_source_exports!("nichtlustig_de", typed_chapters, chapter_failure);
