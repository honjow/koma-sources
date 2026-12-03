#![no_std]

const ID: &str = "com.mangadraft.fr.koma";
const NAME: &str = "MangaDraft";
const LANG: &str = "fr";
const BASE: &str = "https://www.mangadraft.com";
const DESCRIPTION: &str = "MangaDraft is a French digital comics platform run by MangaDraft SAS that publishes French-language comics and vertical-scroll series from creators and publishers.";

include!("runtime.rs");
include!("protocol.rs");

koma_source_sdk::koma_source_exports!("mangadraft_fr", typed_chapters, chapter_failure);
