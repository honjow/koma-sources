use url::Url;

pub(crate) const SITE: &str = "https://www.umsabadoqualquer.com/";
pub(crate) const SITE_HOST: &str = "www.umsabadoqualquer.com";

fn is_site(host: &str) -> bool {
    matches!(host, SITE_HOST | "umsabadoqualquer.com")
}

pub(crate) fn original(raw: &str) -> Option<Url> {
    let mut url = Url::parse(SITE).ok()?.join(raw).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let path = match url.host_str()? {
        host if is_site(host) => url.path(),
        "i0.wp.com" | "i1.wp.com" | "i2.wp.com" | "i3.wp.com" => {
            let (host, _) = url.path().strip_prefix('/')?.split_once('/')?;
            if !is_site(host) {
                return None;
            }
            &url.path()[host.len() + 1..]
        }
        _ => return None,
    };
    let extension = path.rsplit_once('.')?.1.to_ascii_lowercase();
    if !path.starts_with("/wp-content/uploads/")
        || !matches!(extension.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif")
    {
        return None;
    }
    // Jetpack embeds the canonical origin path before the resize parameters.
    // Build from that already escaped path, preserving the original encoded name.
    url = Url::parse(SITE).ok()?.join(path).ok()?;
    Some(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unwraps_resized_jetpack_images_and_preserves_escaped_path() {
        let resized = "https://i2.wp.com/www.umsabadoqualquer.com/wp-content/uploads/2026/03/4469.png?resize=2560%2C1048&ssl=1";
        let full = "https://www.umsabadoqualquer.com/wp-content/uploads/2026/03/4469.png";
        assert_eq!(original(resized).unwrap().as_str(), full);
        let legacy = "http://umsabadoqualquer.com/wp-content/uploads/2012/01/Tirinha%20A.jpg";
        assert_eq!(
            original(legacy).unwrap().as_str(),
            "https://www.umsabadoqualquer.com/wp-content/uploads/2012/01/Tirinha%20A.jpg"
        );
        assert!(original("https://i2.wp.com/other.example/wp-content/uploads/a.png").is_none());
        assert!(original("https://www.umsabadoqualquer.com/wp-content/themes/cover.png").is_none());
    }
}
