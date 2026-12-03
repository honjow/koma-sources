#[path = "../../port_support.rs"]
#[allow(dead_code)]
pub(super) mod port;

const SOURCE_ID: &str = "com.skindeepcomic.en";
const TITLE: &str = "Skin Deep";
const DESCRIPTION: &str = "English-language urban fantasy webcomic written and drawn by Kory Bing since late 2006, following mythological and folklore creatures disguised among humans in modern cities. Winner of 2013 Stumptown Comics Awards, spanning 14 story arcs including Orientations and Obverse & Reverse.";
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
