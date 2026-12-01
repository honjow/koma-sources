#![no_std]
const ID: &str = "com.akitoscosplay.zh-hant.koma";
const NAME: &str = "Akito.S Cosplay（PIXNET）";
const LANG: &str = "zh-Hant";
const LANG_BYTES: &[u8] = b"zh-Hant";
const BASE: &str = "https://akitosbus.pixnet.net";
const CLIENT: &str = "Koma-Source-akitoscosplay-zh-hant/0.1.0";
const HAS_FILTERS: bool = true;
const DESCRIPTION: &str = "Public cosplay albums from Taiwanese photographer Akito.S, including outdoor sessions at PF, FF and CWT. Browse photos in the site's album order.";
const RATING: &str = "suggestive";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: ID,
    name: NAME,
    language: LANG,
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: DESCRIPTION,
    content_rating: RATING,
};
macro_rules! exports {
    () => {
        koma_source_sdk::koma_source_exports!(
            "akitoscosplay_zh_hant",
            typed_chapters,
            chapter_failure
        );
    };
}
include!("runtime.rs");
include!("protocol.rs");
