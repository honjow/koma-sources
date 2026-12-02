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
        description: "想成套看秀人網的棚拍寫真，可以沿著連續編號一期一期看。這裡也收錄畫語界、尤蜜薈等旗下品牌的成人向攝影。",
        ..super::SOURCE_INFO
    };

    koma_source_sdk::koma_source_exports!("xiutaku_source");
}
