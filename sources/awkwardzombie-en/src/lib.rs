#![no_std]

const ID: &str = "com.awkwardzombie.en.koma";
const NAME: &str = "Awkward Zombie";
const LANG: &str = "en";
const BASE: &str = "https://www.awkwardzombie.com";
const DESCRIPTION: &str = "Katie Tiedrich’s gag strips poke fun at the odd rules of video games, the ways characters react, and the things players do without thinking twice.";

include!("runtime.rs");
include!("protocol.rs");

koma_source_sdk::koma_source_exports!("awkwardzombie_en", typed_chapters, chapter_failure);
