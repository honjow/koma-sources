#[path = "../../port_support.rs"]
#[allow(dead_code)]
pub(super) mod port;

const SOURCE_ID: &str = "com.tamberlanecomic.en";
const TITLE: &str = "Tamberlane";
const DESCRIPTION: &str = "English-language fantasy webcomic illustrated by Caytlin Vilbrandt and co-written with Ari Noble since 2016. Set in the animal town of Treehollow, the story follows a bat named Belfry raising a human child named Tamberlane across five main chapters and interludes.";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const AUTHORS: &[&str] = &["Caytlin Vilbrandt", "Ari Noble"];
const ARTISTS: &[&str] = &["Caytlin Vilbrandt"];
const HOME: &str = "https://www.tamberlanecomic.com/";
const ARCHIVE_URL: &str = "https://www.tamberlanecomic.com/archive/";
const COVER_PAGE: &str = "https://www.tamberlanecomic.com/comic/Chapter%201/";
const COVER: &str =
    "https://www.tamberlanecomic.com/your_content/comics/Chapter%201/_thumbnail.jpg";
const WORK_ID: &str = "manga:tamberlane";
const CHAPTER_PREFIX: &str = "chapter:tamberlane:";
const HTTP_BYTES: usize = 512 * 1024;
const BODY_BYTES: usize = 384 * 1024;

include!("../../single_work_archive_runtime.rs");

koma_source_sdk::koma_source_exports!("tamberlane_en", typed_chapters, chapter_failure);
