use url::Url;

pub(crate) const SITE: &str = "https://www.zerocalcare.net/";

pub(crate) fn image_url(raw: &str) -> Option<Url> {
    let mut url = Url::parse(SITE).ok()?.join(raw).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str() != Some("www.zerocalcare.net")
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || !url.path().starts_with("/wp-content/uploads/")
        || !url.path().rsplit_once('.').is_some_and(|(_, ext)| {
            ["jpeg", "jpg", "png", "gif", "webp"]
                .iter()
                .any(|kind| ext.eq_ignore_ascii_case(kind))
        })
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
    fn accepts_public_uploads_and_excludes_linked_promotions() {
        let image = image_url("/wp-content/uploads/2024/01/1-4.jpg").unwrap();
        assert_eq!(
            image.as_str(),
            "https://www.zerocalcare.net/wp-content/uploads/2024/01/1-4.jpg"
        );
        assert!(image_url("https://store.example/wp-content/uploads/cover.jpg").is_none());
        assert!(image_url("/wp-content/themes/theme/logo.png").is_none());
        assert!(image_url("/wp-content/uploads/2024/01/offer.html").is_none());
    }
}
