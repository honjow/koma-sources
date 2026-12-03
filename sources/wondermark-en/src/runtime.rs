#[path = "../../port_support.rs"]
#[allow(dead_code)]
pub(super) mod port;

const SOURCE_ID: &str = "com.wondermark.en";
const TITLE: &str = "Wondermark";
const DESCRIPTION: &str = "Classical woodcuts and copperplate engravings clipped from 19th-century books and periodicals are recombined with deadpan modern dialogue and dry social commentary. David Malki has published these collage satire strips since 2003, archived by year across more than 1,600 installments.";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const AUTHORS: &[&str] = &["David Malki"];
const ARTISTS: &[&str] = AUTHORS;
const HOME: &str = "https://wondermark.com/";
const ARCHIVE_URL: &str = "https://wondermark.com/archive/";
const COVER_PAGE: &str = "https://wondermark.com/c/001/";
const COVER: &str = "https://wondermark.com/storage/2023/06/2003-04-25-001pox-1024x395.png";
const WORK_ID: &str = "manga:wondermark";
const CHAPTER_PREFIX: &str = "chapter:wondermark:";
// The full archive HTML is currently about 0.9 MB before JSON escaping.
const HTTP_BYTES: usize = 1536 * 1024;
const BODY_BYTES: usize = 1152 * 1024;

include!("../../single_work_archive_runtime.rs");

koma_source_sdk::koma_source_exports!("wondermark_en", typed_chapters, chapter_failure);
