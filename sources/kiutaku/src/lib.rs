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
        description: "聚焦把熱門遊戲和動漫角色搬進鏡頭的真人 Cosplay 寫真，同一角色常能看到不同扮演者的詮釋，也有成人向圖集。",
        ..super::SOURCE_INFO
    };

    koma_source_sdk::koma_source_exports!("kiutaku_source");
}
