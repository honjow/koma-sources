use super::catalogue::*;
use koma_source_sdk::source::SourceInfo;

const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.willtirando.pt-br.koma",
    name: "WillTirando",
    language: "pt-BR",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    author: "Koma source contributors",
    description: "Dona Anésia brings the sharp remarks, Astolfo the cat has his own troubles, and Viva Intensamente! finds jokes in everyday life. These three series by Brazilian cartoonist Willian Leite are told in short strips in Brazilian Portuguese.",
    content_rating: "suggestive",
};
const METADATA: &[u8] = include_bytes!("../metadata.json");

#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
include!("../../fixed_comic_catalogue.rs");

koma_source_sdk::koma_source_exports!("willtirando_pt_br", typed_chapters, chapter_failure);

const SITE: &str = "https://www.willtirando.com.br/";
const SITE_HOST: &str = "www.willtirando.com.br";
const AUTHOR: &str = "Willian Leite";
const SEARCH_AUTHOR: bool = false;
const WP_UTC_OFFSET_SECONDS: u64 = 2 * 3600;
const ENTRY_SELECTOR: &str = ".entry-content";

const WORKS: &[Work] = &[
    Work {
        key: "anesia",
        title: "Dona Anésia",
        url: "https://www.willtirando.com.br/category/anesia/",
        cover: "https://www.willtirando.com.br/wp-content/uploads/2015/09/ICONES-MAIORES_01.png",
        description: || Ok("Tirinhas de Willian Leite protagonizadas por Dona Anésia.".into()),
    },
    Work {
        key: "viva-intensamente",
        title: "Viva Intensamente!",
        url: "https://www.willtirando.com.br/category/viva-intensamente/",
        cover: "https://www.willtirando.com.br/wp-content/uploads/2015/09/ICONES-MAIORES_03.png",
        description: || {
            Ok("Série de tirinhas de Willian Leite sobre o cotidiano de seres humanos e seus cães.".into())
        },
    },
    Work {
        key: "astolfo",
        title: "Astolfo: Um gato num mundo cão",
        url: "https://www.willtirando.com.br/category/astolfo/",
        cover: "https://www.willtirando.com.br/wp-content/uploads/2015/09/ICONES-MAIORES_05.png",
        description: || {
            Ok("Série de tirinhas de Willian Leite protagonizadas pelo gato Astolfo.".into())
        },
    },
];

fn work_category(work: &Work) -> (u32, &str) {
    let category = match work.key {
        "anesia" => 11,
        "viva-intensamente" => 15,
        "astolfo" => 12,
        _ => unreachable!("fixed catalogue contains only three WordPress categories"),
    };
    (category, work.key)
}

fn omit_post(id: u32) -> bool {
    // Each of these is a verified interview or product announcement with no
    // strips in the body. Other posts keep their original WordPress identity.
    matches!(id, 5525 | 9949 | 10346 | 10447 | 11136 | 11326)
}

fn image_url(base: &str, raw: &str) -> Result<Url> {
    let mut url = port::absolute(base, raw)?;
    if url.port().is_some() {
        return Err("parse_error");
    }
    let upload = url.path().starts_with("/wp-content/uploads/");
    match url.host_str() {
        Some(SITE_HOST | "willtirando.com.br") if upload || url.path().starts_with("/imagens/") => {
        }
        Some("ww2.willtirando.com.br") if upload => {
            // This legacy TLS origin fails. Its official upload still exists at
            // the identical, already escaped path on the current site.
            url.set_host(Some(SITE_HOST)).map_err(|_| "parse_error")?;
        }
        Some(
            "lh3.googleusercontent.com"
            | "lh4.googleusercontent.com"
            | "lh5.googleusercontent.com"
            | "lh6.googleusercontent.com",
        ) => {}
        _ => return Err("parse_error"),
    }
    url.set_scheme("https").map_err(|_| "parse_error")?;
    url.set_fragment(None);
    Ok(url)
}

fn comic_image(base: &str, raw: &str, post: u32) -> Result<Option<Url>> {
    if raw.starts_with("https://s3-sa-east-1.amazonaws.com/cdn.br.catarse/") {
        return Ok(None);
    }
    let url = image_url(base, raw)?;
    let filename = url.path().rsplit('/').next().unwrap_or_default();
    // A Catarse link can wrap an actual comic. Exclude verified promo artwork
    // by the file itself and retain the separately published strips.
    if matches!(
        filename,
        "LIVRO-AN%C3%89SIA-LOJINHA.jpg"
            | "CARD-ANUNCIO-SIMPLES.png"
            | "CARD-CATARSE.png"
            | "BOT%C3%83O-LIVRO-NOVO-DOLORES-ANESIA.jpg"
            | "LIVRO-VIVA-INTENSAMENTE-RECORTADO.png"
            | "ANUNCIO-LIVRO.jpg"
    ) || matches!(
        (post, filename),
        (7637, "CLIQUE.jpg")
            | (13347, "AUTORES.jpg")
            | (13588, "CALEND%C3%81RIO-medidas.jpg")
            | (
                14230 | 14254,
                "ANESIA-COMIGO-NGM-PODE-5.jpg" | "ANESIA-COMIGO-NGM-PODE-6.jpg"
            )
            | (14275, "IM%C3%81-DE-GELADEIRA.jpg")
    ) {
        return Ok(None);
    }
    Ok(Some(url))
}

fn image_request_url(raw: &str) -> Result<Url> {
    image_url(SITE, raw)
}

fn image_headers(url: &Url) -> Value {
    if matches!(url.host_str(), Some(SITE_HOST | "willtirando.com.br")) {
        json!({"User-Agent":BROWSER_AGENT,"Accept":"image/avif,image/webp,image/*,*/*;q=0.8","Referer":SITE})
    } else {
        json!({})
    }
}

include!("../../wordpress_comic_catalogue.rs");
