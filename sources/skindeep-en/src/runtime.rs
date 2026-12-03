#[path = "../../port_support.rs"]
#[allow(dead_code)]
pub(super) mod port;

const SOURCE_ID: &str = "com.skindeepcomic.en";
const TITLE: &str = "Skin Deep";
const DESCRIPTION: &str = "Mythological and folklore creatures pass for ordinary city dwellers through disguise magic—living alongside humans while guarding secrets that threaten to spill out. Built on the premise that little is as it seems, Kory Bing's urban fantasy (2013 Stumptown Comics Award winner for Best Colorist and Best New Talent) spans 14 interconnected story arcs including Orientations and Obverse & Reverse.";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const AUTHORS: &[&str] = &["Kory Bing"];
const ARTISTS: &[&str] = AUTHORS;
const HOME: &str = "https://www.skindeepcomic.com/";
const ARCHIVE_URL: &str = "https://www.skindeepcomic.com/chapters/";
const COVER_PAGE: &str = "https://www.skindeepcomic.com/archive/issue-1-cover/";
const COVER: &str = "https://www.skindeepcomic.com/wp-content/uploads/2010/10/sdo1cover.jpg";
const WORK_ID: &str = "manga:skindeep";
const CHAPTER_PREFIX: &str = "chapter:skindeep:";
const HTTP_BYTES: usize = 640 * 1024;
const BODY_BYTES: usize = 384 * 1024;

include!("../../single_work_archive_runtime.rs");

koma_source_sdk::koma_source_exports!("skindeep_en", typed_chapters, chapter_failure);
