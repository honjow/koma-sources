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
        description: "角色扮演主題成人攝影圖集目錄，收錄以日本動畫、漫畫與遊戲角色為題材的真人扮裝套圖（包含成人向內容）。",
        ..super::SOURCE_INFO
    };

    koma_source_sdk::koma_source_exports!("kiutaku_source");
}
