#![no_std]

const ID: &str = "com.mangadraft.fr.koma";
const NAME: &str = "MangaDraft";
const LANG: &str = "fr";
const BASE: &str = "https://www.mangadraft.com";
const DESCRIPTION: &str = "French-language comics by independent creators and publishers range from traditional page layouts to vertical-scroll series. You can read all-ages chapters made available without signing in.";

include!("runtime.rs");
include!("protocol.rs");

koma_source_sdk::koma_source_exports!("mangadraft_fr", typed_chapters, chapter_failure);
