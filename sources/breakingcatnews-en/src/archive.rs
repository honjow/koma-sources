use url::Url;

pub const HOST: &str = "www.breakingcatnews.com";

pub fn key(raw: &str) -> Option<&str> {
    (!raw.is_empty()
        && raw.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        }))
    .then_some(raw)
}

pub fn report_url(mut url: Url) -> Option<Url> {
    if !is_site(&url) {
        return None;
    }
    let path = url.path().strip_prefix("/comic/")?;
    let slug = path.strip_suffix('/').unwrap_or(path);
    key(slug)?;
    if !url.path().ends_with('/') {
        let path = alloc::format!("/comic/{slug}/");
        url.set_path(&path);
    }
    url.set_scheme("https").ok()?;
    url.set_query(None);
    url.set_fragment(None);
    Some(url)
}

pub fn is_site(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
        && url.host_str() == Some(HOST)
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_report_has_one_identity_and_sidebar_urls_are_excluded() {
        let https = Url::parse("https://www.breakingcatnews.com/comic/empty-food-bowl/").unwrap();
        let http =
            Url::parse("http://www.breakingcatnews.com/comic/empty-food-bowl?utm_source=rss#comic")
                .unwrap();
        assert_eq!(report_url(http), Some(https));
        let with_underscores = Url::parse(
            "https://www.breakingcatnews.com/comic/bcn-test-broadcast-_type-headline-here_/",
        )
        .unwrap();
        assert_eq!(report_url(with_underscores.clone()), Some(with_underscores));
        for href in [
            "https://www.breakingcatnews.com/past-reports/",
            "https://www.breakingcatnews.com/comic/empty/food-bowl/",
            "https://www.breakingcatnews.com.example.org/comic/empty-food-bowl/",
        ] {
            assert!(report_url(Url::parse(href).unwrap()).is_none());
        }
    }
}
