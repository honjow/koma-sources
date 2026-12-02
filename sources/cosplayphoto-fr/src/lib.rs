#![no_std]
const ID: &str = "com.cosplayphoto.fr.koma";
const NAME: &str = "cosplay.photo";
const LANG: &str = "fr";
const LANG_BYTES: &[u8] = b"fr";
const BASE: &str = "https://cosplay.photo";
const CLIENT: &str = "Koma-Source-cosplayphoto-fr/0.1.0";
const HAS_FILTERS: bool = false;
const DESCRIPTION: &str = "Sur la Côte d’Azur, Fabrice Fiorucci compose des portraits de cosplay comme des couvertures de BD. Ses rencontres en convention mettent en valeur les costumes cousus main et les accessoires travaillés.";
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
        koma_source_sdk::koma_source_exports!("cosplayphoto_fr", typed_chapters, chapter_failure);
    };
}
include!("runtime.rs");
include!("protocol.rs");
