use super::catalogue::*;
use koma_source_sdk::source::SourceInfo;

const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.bichinhosdejardim.pt-br.koma",
    name: "Bichinhos de Jardim",
    language: "pt-BR",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: "Bichinhos de Jardim is a Portuguese-language comic strip by Brazilian cartoonist Clara Gomes. Its characters are small creatures found in a garden. The strip appeared in Tribuna de Petrópolis and Diário do Vale and began running in O Globo in 2010.",
    content_rating: "safe",
};
const METADATA: &[u8] = include_bytes!("../metadata.json");

#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
include!("../../fixed_comic_catalogue.rs");

koma_source_sdk::koma_source_exports!("bichinhosdejardim_pt_br", typed_chapters, chapter_failure);

const SITE: &str = "https://bichinhosdejardim.com/";
const SITE_HOST: &str = "bichinhosdejardim.com";
const ABOUT: &str = "https://bichinhosdejardim.com/about/";
const AUTHOR: &str = "Clara Gomes";
const SEARCH_AUTHOR: bool = true;
const WP_UTC_OFFSET_SECONDS: u64 = 3 * 3600;
const ENTRY_SELECTOR: &str = ".entry";

const WORKS: &[Work] = &[Work {
    key: "bichinhos-de-jardim",
    title: "Bichinhos de Jardim",
    url: "https://bichinhosdejardim.com/category/uncategorized/",
    cover: "https://bichinhosdejardim.com/wp-content/uploads/2026/08/planeja01.jpg",
    description: detail_description,
}];

fn detail_description() -> Result<String> {
    let doc = document(ABOUT)?;
    for paragraph in doc.require("article .entry")?.all("p")? {
        let text = paragraph.text()?;
        if text.starts_with("Clara Gomes") {
            return Ok(text);
        }
    }
    Err("parse_error")
}

fn work_category(_: &Work) -> (u32, &str) {
    // The official Quadrinhos category retains the old WordPress slug.
    (1, "uncategorized")
}

fn omit_post(_: u32) -> bool {
    false
}

fn image_url(base: &str, raw: &str) -> Result<Url> {
    let mut url = port::absolute(base, raw)?;
    if url.port().is_some() {
        return Err("parse_error");
    }
    match url.host_str() {
        Some(SITE_HOST | "www.bichinhosdejardim.com")
            if url.path().starts_with("/wp-content/uploads/") => {}
        Some("static.flickr.com" | "farm2.static.flickr.com") => {}
        _ => return Err("parse_error"),
    }
    url.set_scheme("https").map_err(|_| "parse_error")?;
    url.set_fragment(None);
    Ok(url)
}

fn comic_image(base: &str, raw: &str, _: u32) -> Result<Option<Url>> {
    image_url(base, raw).map(Some)
}

fn image_request_url(raw: &str) -> Result<Url> {
    image_url(SITE, raw)
}

fn image_headers(url: &Url) -> Value {
    // The author's Apache site returns 406 to the default script agent.
    if matches!(
        url.host_str(),
        Some(SITE_HOST | "www.bichinhosdejardim.com")
    ) {
        json!({"User-Agent":BROWSER_AGENT,"Accept":"image/avif,image/webp,image/*,*/*;q=0.8"})
    } else {
        json!({})
    }
}

include!("../../wordpress_comic_catalogue.rs");
