use url::Url;

pub(crate) const SITE: &str = "https://blog.beetlebum.de/";

pub(crate) fn is_archive_post(id: u32, categories: &[u32]) -> bool {
    // 21 and 24 are the author's photography and podcast categories. The
    // listed IDs are reviewed announcements, event photos, or audio posts in
    // other categories. See README for the source evidence.
    !categories
        .iter()
        .any(|category| matches!(category, 21 | 24))
        && !matches!(id, 1715 | 1717 | 1727 | 1757 | 7000)
}

pub(crate) fn artwork_url(base: &str, raw: &str) -> Option<Url> {
    let mut url = Url::parse(base).ok()?.join(raw).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || !matches!(
            url.host_str(),
            Some("blog.beetlebum.de" | "www.beetlebum.de" | "beetlebum.de")
        )
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || !["/blogold/pic/", "/wp-content/uploads/"]
            .iter()
            .any(|prefix| url.path().starts_with(prefix))
    {
        return None;
    }
    let name = url.path().rsplit('/').next()?;
    let (stem, extension) = name.rsplit_once('.')?;
    if !["jpg", "jpeg", "png", "gif", "webp"]
        .iter()
        .any(|kind| extension.eq_ignore_ascii_case(kind))
    {
        return None;
    }
    let stem = stem.to_ascii_lowercase();
    let first_word = stem.split(['_', '-']).next()?;
    if matches!(
        first_word,
        "avatar"
            | "gravatar"
            | "comment"
            | "comments"
            | "descommentaires"
            | "facebook"
            | "twitter"
            | "rss"
            | "social"
            | "icon"
            | "logo"
            | "button"
            | "emoji"
            | "badge"
            | "spacer"
            | "banner"
            | "smiley"
            | "favicon"
    ) {
        return None;
    }
    url.set_scheme("https").ok()?;
    url.set_fragment(None);
    Some(url)
}

// These documentary photos follow the drawn panels inside mixed posts.
pub(crate) fn is_supplement(post: u32, url: &Url) -> bool {
    let file = url.path().rsplit('/').next().unwrap_or_default();
    match post {
        355 => file == "podcaststud.jpg",
        620 => file == "blogtreff1.jpg",
        663 => file == "webmonday5.jpg",
        6914 => file.starts_with("helm_wrapup-"),
        6923 => {
            file.starts_with("69874B7A-41DD-40D4-B166-979DDE63F671")
                || file.starts_with("map_b")
                || file.starts_with("IMG_1450")
                || file.starts_with("IMG_1423")
                || file.starts_with("IMG_1476")
        }
        _ => false,
    }
}

pub(crate) fn is_decoration(class: &str, width: Option<u32>, height: Option<u32>) -> bool {
    class.split_ascii_whitespace().any(|name| {
        matches!(
            name,
            "avatar"
                | "gravatar"
                | "emoji"
                | "wp-smiley"
                | "social-icon"
                | "share-icon"
                | "comment-icon"
        )
    }) || width.is_some_and(|width| width < 128)
        || height.is_some_and(|height| height < 96)
}

pub(crate) fn best_srcset(base: &str, srcset: &str) -> Option<Url> {
    srcset
        .split(',')
        .filter_map(|candidate| {
            let mut parts = candidate.split_ascii_whitespace();
            let raw = parts.next()?;
            let width = parts.next()?.strip_suffix('w')?.parse::<u32>().ok()?;
            if width == 0 || parts.next().is_some() {
                return None;
            }
            Some((width, artwork_url(base, raw)?))
        })
        .max_by_key(|(width, _)| *width)
        .map(|(_, url)| url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_legacy_artwork_and_largest_first_party_variant() {
        let old = artwork_url(SITE, "http://www.beetlebum.de/blogold/pic/041005.jpg").unwrap();
        assert_eq!(
            old.as_str(),
            "https://www.beetlebum.de/blogold/pic/041005.jpg"
        );
        let resized =
            "http://blog.beetlebum.de/wp-content/uploads/2013/08/hochzeitsrituale-157x300.jpg";
        let original = "https://blog.beetlebum.de/wp-content/uploads/2013/08/hochzeitsrituale.jpg";
        let set = alloc::format!("{original} 450w, {resized} 157w, https://example.org/wp-content/uploads/other.jpg 9000w");
        assert_eq!(best_srcset(SITE, &set).unwrap().as_str(), original);
    }

    #[test]
    fn rejects_photo_audio_and_decorative_candidates() {
        assert!(!is_archive_post(367, &[24]));
        assert!(!is_archive_post(1727, &[1]));
        assert!(!is_archive_post(7000, &[1]));
        assert!(is_archive_post(166, &[1]));
        assert!(is_archive_post(7008, &[1]));
        assert!(artwork_url(
            SITE,
            "http://www.beetlebum.de/wordpress/img/descommentaires.gif"
        )
        .is_none());
        assert!(artwork_url(SITE, "/wp-content/uploads/2008/10/twitter_icon.png").is_none());
        assert!(is_decoration(
            "wp-image-123 avatar avatar-96",
            Some(450),
            Some(450)
        ));
        assert!(is_decoration("", Some(90), Some(86)));
        assert!(!is_decoration("", None, None));
    }
}
