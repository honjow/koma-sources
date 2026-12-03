#![no_std]

const ID: &str = "com.nichtlustig.de.koma";
const NAME: &str = "NICHTLUSTIG";
const LANG: &str = "de";
const BASE: &str = "https://joscha.com";
const DESCRIPTION: &str = "NICHTLUSTIG is a German-language cartoon series by Joscha Sauer, first published online in 2000. Its standalone cartoons often use absurd situations and dark humor, and have been collected in print.";
const RATING: &str = "suggestive";
const IMAGE_REQUEST: bool = false;
const PAGING: bool = true;

include!("runtime.rs");
include!("site.rs");

koma_source_sdk::koma_source_exports!("nichtlustig_de", typed_chapters, chapter_failure);
