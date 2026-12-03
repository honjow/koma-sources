#[path = "../../port_support.rs"]
#[allow(dead_code)]
pub(super) mod port;

const SOURCE_ID: &str = "com.tamberlanecomic.en";
const TITLE: &str = "Tamberlane";
const DESCRIPTION: &str = "In the woodland critter town of Treehollow, humans are spoken of only in whispers—until a storm leaves a lone human child in the care of Belfry, an anxious, big-hearted bat. As Tamberlane grows, secrets beyond the border begin to unravel. Drawn by Caytlin Vilbrandt and co-written with Ari Noble since 2016, collecting five chapters and interludes.";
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
