use alloc::{format, string::String};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};
use url::Url;

pub(crate) struct StripRoute<'a> {
    pub(crate) number: u32,
    pub(crate) slug: &'a str,
}

pub(crate) fn chapter_number(raw: &str) -> Option<u32> {
    (raw.len() == 4 && raw.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| raw.parse().ok())
        .flatten()
}

pub(crate) fn strip_route(raw: &str) -> Option<StripRoute<'_>> {
    let (number, slug) = raw
        .strip_prefix("all/")?
        .strip_suffix(".html")?
        .split_once('-')?;
    if slug.is_empty()
        || !slug
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_' | b'%'))
    {
        return None;
    }
    Some(StripRoute {
        number: chapter_number(number)?,
        slug,
    })
}

pub(crate) fn strip_title(label: &str, slug: &str) -> String {
    // Sphinx derives these titles from the author PNG filenames.
    let title = label.rsplit_once(" (").map_or(label, |(title, _)| title);
    let title = title.rsplit_once('.').map_or(title, |(name, _)| name);
    if slug == "EOF" {
        return "EOF".into();
    }
    title.replace('-', " ")
}

fn search_key(value: &str) -> String {
    value
        .trim()
        .nfd()
        .filter(|ch| !is_combining_mark(*ch))
        .flat_map(char::to_lowercase)
        .collect()
}

pub(crate) fn match_rank(number: u32, title: &str, slug: &str, query: &str) -> Option<u8> {
    let title = search_key(title);
    let label = format!("{number:04} {title}");
    let slug = search_key(&slug.replace('-', " "));
    let query = search_key(query);
    if query == title || query == label || query == slug {
        return Some(0);
    }
    query
        .split_whitespace()
        .all(|token| label.contains(token) || slug.contains(token))
        .then_some(1)
}

pub(crate) fn image_url(base: &str, raw: &str) -> Option<Url> {
    let mut url = Url::parse(base).ok()?.join(raw).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str() != Some("tira.danigm.net")
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || !url.path().starts_with("/_images/")
        || !url
            .path()
            .rsplit_once('.')
            .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("png"))
    {
        return None;
    }
    url.set_scheme("https").ok()?;
    url.set_fragment(None);
    Some(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_routes_and_search_preserve_the_authors_numbering() {
        let first = strip_route("all/0001-paintball.html").unwrap();
        let title = strip_title("Paintball.Png (19 de octubre de 2004)", first.slug);
        assert_eq!(
            match_rank(first.number, &title, first.slug, "0001 Paintball"),
            Some(0)
        );
        let agua = strip_route("all/1141-agua.html").unwrap();
        assert_eq!(match_rank(agua.number, "Agua", agua.slug, "Agua"), Some(0));
        assert_eq!(match_rank(80, "Paraguas", "paraguas", "Agua"), Some(1));
        let final_strip = strip_route("all/1143-EOF.html").unwrap();
        let title = strip_title("Eof.Png (08 de septiembre de 2026)", final_strip.slug);
        assert_eq!(title, "EOF");
        assert_eq!(
            match_rank(final_strip.number, &title, final_strip.slug, "1143 EOF"),
            Some(0)
        );
        let mountain = strip_route("all/0919-monta%C3%B1a.html").unwrap();
        assert_eq!(
            match_rank(mountain.number, "Montaña", mountain.slug, "montana"),
            Some(0)
        );
        assert_eq!(
            match_rank(mountain.number, "Montaña", mountain.slug, "paintball"),
            None
        );
        assert!(strip_route("all/0042-../../other.html").is_none());
    }

    #[test]
    fn preserves_original_png_path_and_case() {
        let page = "https://tira.danigm.net/all/1143-EOF.html";
        let image = image_url(page, "../_images/EOF.png").unwrap();
        assert_eq!(image.as_str(), "https://tira.danigm.net/_images/EOF.png");
        assert!(image_url(page, "//example.org/_images/EOF.png").is_none());
        assert!(image_url(page, "../_static/logo.png").is_none());
    }
}
