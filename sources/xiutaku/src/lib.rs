#![no_std]

const BASE: &str = "https://xiutaku.com";
const IMAGE_HOST: &str = "i.xiutaku.com";
const NAME: &str = "Xiutaku";
const SOURCE_ID: &str = "com.xiutaku.koma";
const KIUTAKU: bool = false;
const CARD_LINK: &[u8] = b".item-content .item-link";

include!("../../taku_gallery.rs");

mod source_metadata {
    use super::*;

    // Only this source's display copy overrides the shared metadata template.
    const SOURCE_INFO: SourceInfo = SourceInfo {
        description: "秀人網成人向攝影圖集目錄，收錄旗下畫語界、尤蜜薈等品牌的編號寫真及成套模特兒人像攝影。",
        ..super::SOURCE_INFO
    };

    koma_source_sdk::koma_source_exports!("xiutaku_source");
}
