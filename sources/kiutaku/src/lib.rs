#![no_std]

const BASE: &str = "https://kiutaku.com";
const IMAGE_HOST: &str = "mitaku.net";
const NAME: &str = "Kiutaku";
const SOURCE_ID: &str = "com.kiutaku.koma";
const KIUTAKU: bool = true;
const CARD_LINK: &[u8] = b"a.item-link";

include!("../../taku_gallery.rs");

mod source_metadata {
    use super::*;

    // Only this source's display copy overrides the shared metadata template.
    const SOURCE_INFO: SourceInfo = SourceInfo {
        description: "同一位動漫或遊戲角色，換一位 Cosplayer 就有不同的造型和演繹。這裡以成套的真人角色寫真為主，部分圖集為成人向。",
        ..super::SOURCE_INFO
    };

    koma_source_sdk::koma_source_exports!("kiutaku_source");
}
