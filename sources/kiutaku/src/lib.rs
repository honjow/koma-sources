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
        description: "Kiutaku 是角色扮演攝影網站，收錄以動畫和遊戲角色為主題的真人扮裝圖集，包含成人向作品。",
        ..super::SOURCE_INFO
    };

    koma_source_sdk::koma_source_exports!("kiutaku_source");
}
