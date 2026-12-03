use url::Url;

pub(super) const SITE: &str = "https://citytoon.org/";
pub(super) const LOCK: &str = "form.post-password-form, form input[name=post_password]";
pub(super) const READER_IMAGES: &str = "#spliced-comic img[src]";
pub(super) const FRENCH_IMAGES: &str = "#spliced-comic .default-lang img[src]";
#[cfg(target_arch = "wasm32")]
pub(super) const SERIES_LINKS: &str = "main .elementor-image-box-title a[href]";
pub(super) const SERIES: &[&str] = &[
    "labbaye-de-charroux-86-en-webtoon",
    "le-site-gallo-romain-de-sanxay-86-en-webtoon",
    "argenteuil-en-webtoon",
];

pub(super) fn site_url(raw: &str) -> Option<Url> {
    if raw.trim().is_empty() {
        return None;
    }
    let mut url = Url::parse(SITE).ok()?.join(raw).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || !matches!(url.host_str(), Some("citytoon.org" | "www.citytoon.org"))
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return None;
    }
    url.set_scheme("https").ok()?;
    url.set_host(Some("citytoon.org")).ok()?;
    url.set_fragment(None);
    Some(url)
}

pub(super) fn comic_url(raw: &str) -> Option<Url> {
    let mut url = site_url(raw)?;
    let slug = url.path().strip_prefix("/comic/")?.trim_end_matches('/');
    if slug.is_empty() || slug.contains('/') {
        return None;
    }
    url.set_query(None);
    Some(url)
}

pub(super) fn artwork(raw: &str) -> Option<Url> {
    let url = site_url(raw)?;
    url.path()
        .starts_with("/wp-content/uploads/")
        .then_some(url)
}

pub(super) fn protected(text: &str) -> bool {
    let text = text.trim().to_lowercase();
    text.starts_with("protégé")
        || text.starts_with("protected:")
        || text.contains("publication est protégée")
}

pub(super) fn series_slug(url: &Url) -> Option<&str> {
    let slug = url.path().trim_matches('/');
    (!slug.contains('/') && (SERIES.contains(&slug) || slug.ends_with("-en-webtoon")))
        .then_some(slug)
}

#[cfg(test)]
mod tests {
    use super::*;
    use scraper::{Html, Selector};

    #[test]
    fn password_form_is_detected_even_if_open_graph_title_has_no_marker() {
        let html = Html::parse_document(include_str!("../tests/protected.html"));
        assert!(html
            .select(&Selector::parse(LOCK).unwrap())
            .next()
            .is_some());
        assert!(comic_url("/les-webtoons/").is_none());
        assert!(series_slug(&site_url("/labbaye-de-charroux-86-en-webtoon/").unwrap()).is_some());
        assert!(protected("Protégé\u{a0}: BTP en Webtoon"));
        assert!(!protected("Le sportif le plus titré du monde"));
    }

    #[test]
    fn only_reader_images_are_encoded_in_document_order() {
        let html = Html::parse_document(include_str!("../tests/cognac.html"));
        let selector = Selector::parse(FRENCH_IMAGES).unwrap();
        assert_eq!(
            html.select(&Selector::parse(READER_IMAGES).unwrap())
                .count(),
            9
        );
        let images: alloc::vec::Vec<_> = html
            .select(&selector)
            .filter_map(|node| artwork(node.value().attr("src")?))
            .collect();
        assert_eq!(images.len(), 9);
        assert!(images[0].path().ends_with("/ScrollDebut.jpg"));
        assert!(images[1]
            .path()
            .ends_with("/01-A%E2%95%A0C-05-Cognac-HD.jpg"));
        assert!(images[8].path().ends_with("/Conclusion.jpg"));
        assert_eq!(artwork(images[1].as_str()).unwrap(), images[1]);
    }
}
