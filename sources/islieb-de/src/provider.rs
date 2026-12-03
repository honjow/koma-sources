use url::Url;

pub(super) const SITE: &str = "https://islieb.de/";
pub(super) const POSTS: &str = "main.content article.type-post.category-comics";
pub(super) const BODY: &str = ".entry-content";
pub(super) const IMAGE_NODES: &str = "img[src], img[data-src]";
pub(super) const COMIC_IMAGES: &str = ".comic-post img[src], .comic-post img[data-src]";
#[cfg(target_arch = "wasm32")]
pub(super) const PROMO_NODES: &str = "a[href*='patreon.com'] img, a[href*='steady.page'] img, a[href*='/club/'] img, a[href*='spreadshop'] img, a[href*='megalieb.de'] img, a[href*='ko-fi.com'] img, .wp-block-buttons img";

pub(super) fn post_url(raw: &str) -> Option<Url> {
    let mut url = site_url(raw)?;
    let slug = url.path().trim_matches('/');
    if slug.is_empty() || slug.contains('/') {
        return None;
    }
    url.set_query(None);
    url.set_fragment(None);
    Some(url)
}

fn site_url(raw: &str) -> Option<Url> {
    if raw.trim().is_empty() {
        return None;
    }
    let mut url = Url::parse(SITE).ok()?.join(raw).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || !matches!(url.host_str(), Some("islieb.de" | "www.islieb.de"))
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return None;
    }
    url.set_scheme("https").ok()?;
    url.set_host(Some("islieb.de")).ok()?;
    Some(url)
}

pub(super) fn artwork(raw: &str) -> Option<Url> {
    let mut url = site_url(raw)?;
    let path = url.path().to_ascii_lowercase();
    if !path.starts_with("/comics/") && !path.starts_with("/blog/wp-content/uploads/") {
        return None;
    }
    let filename = path.rsplit('/').next()?;
    let (stem, extension) = filename.rsplit_once('.')?;
    if !matches!(extension, "png" | "jpg" | "jpeg" | "gif" | "webp") {
        return None;
    }
    // Older single strips can link out to merchandise. Keep the artwork itself
    // and remove product photos, banners and icons by their own media identity.
    const PROMOTIONS: &[&str] = &[
        "patreon",
        "steady",
        "newsletter",
        "whatsapp",
        "telegram",
        "banner",
        "button",
        "icon",
        "logo",
        "shop",
        "shirt",
        "shirts",
        "hoodie",
        "mauspad",
        "mauspads",
        "tasse",
        "tassen",
        "mockup",
        "spreadshop",
        "kissenbezug",
        "postkarte",
        "sticker",
        "anzeige",
        "werbung",
        "produktfoto",
        "merch",
        "produkt",
        "plakat",
        "poster",
        "abo",
        "subscribe",
        "avatar",
        "promo",
        "produktbild",
        "spenden",
        "isliebclub",
        "clubkarte",
        "kuvert",
    ];
    if stem
        .split(['-', '_', '.', '+'])
        .any(|word| PROMOTIONS.contains(&word))
    {
        return None;
    }
    url.set_fragment(None);
    Some(url)
}

pub(super) fn usable_size(width: Option<u32>, height: Option<u32>) -> bool {
    width.is_none_or(|w| w >= 300) && height.is_none_or(|h| h >= 120)
}

#[cfg(test)]
mod tests {
    use super::*;
    use scraper::{Html, Selector};

    #[test]
    fn coffee_comic_and_merchandise_share_the_same_article() {
        let doc = Html::parse_document(include_str!("../tests/coffee.html"));
        let article = doc.select(&Selector::parse(POSTS).unwrap()).next().unwrap();
        let body = article
            .select(&Selector::parse(BODY).unwrap())
            .next()
            .unwrap();
        let scope = Selector::parse(COMIC_IMAGES).unwrap();
        let fallback = Selector::parse(IMAGE_NODES).unwrap();
        let select = if body.select(&scope).next().is_some() {
            scope
        } else {
            fallback
        };
        let images: alloc::vec::Vec<_> = body
            .select(&select)
            .filter_map(|img| {
                let attr = |key| img.value().attr(key);
                usable_size(
                    attr("width").and_then(|n| n.parse().ok()),
                    attr("height").and_then(|n| n.parse().ok()),
                )
                .then(|| attr("src").and_then(artwork))
                .flatten()
            })
            .collect();
        assert_eq!(images.len(), 1);
        assert_eq!(
            post_url("/kaffeekannencomic/?ref=example").unwrap().path(),
            "/kaffeekannencomic/"
        );
        assert!(images[0]
            .path()
            .ends_with("kaffeekannencomic-islieb-comic.png"));
    }

    #[test]
    fn artwork_validates_both_paths_and_rejects_promotion_assets() {
        assert!(artwork(
            "http://www.islieb.de/blog/wp-content/uploads/2025/04/mann-vs-alpaka-islieb.png"
        )
        .unwrap()
        .as_str()
        .starts_with(SITE));
        assert!(artwork("https://islieb.de/blog/wp-content/uploads/2026/11/09-buch.png").is_some());
        assert!(artwork("/blog/wp-content/uploads/2026/09/steady-islieb-1.png").is_none());
        assert!(artwork("/blog/wp-content/uploads/2026/09/kommando-kuscheln-shirt.png").is_none());
        assert!(artwork("//other.test/comics/story.png").is_none());
    }
}
