use url::Url;

pub(crate) const HOME: &str = "https://mamekichimameko.blog.jp/";
pub(crate) const DEFAULT_COVER: &str =
    "https://livedoor.blogimg.jp/mamekichimameko/imgs/5/f/5f26e19e.png";

pub(crate) fn post_id(path: &str) -> Option<u32> {
    let id = path.strip_prefix("/archives/")?.strip_suffix(".html")?;
    numbered_id(id)
}

pub(crate) fn numbered_id(id: &str) -> Option<u32> {
    if id.is_empty() || id.starts_with('0') || !id.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    id.parse().ok()
}

pub(crate) fn image(raw: &str) -> Option<Url> {
    let mut url = Url::parse(HOME).ok()?.join(raw).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str() != Some("livedoor.blogimg.jp")
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || !url.path().starts_with("/mamekichimameko/imgs/")
        || !matches!(
            url.path().rsplit_once('.')?.1.to_ascii_lowercase().as_str(),
            "png" | "jpg" | "jpeg" | "webp"
        )
    {
        return None;
    }
    url.set_scheme("https").ok()?;
    url.set_fragment(None);
    Some(url)
}

pub(crate) fn panel(width: Option<u32>, height: Option<u32>, alt: &str) -> bool {
    // The template puts shop banners, notice cards and author portraits in the
    // same article section. Keep shorter final slices as well as tall panels.
    if ["告知用", "インスタ告知", "バナー", "ボタン", "自己紹介"]
        .iter()
        .any(|label| alt.contains(label))
    {
        return false;
    }
    match (width, height) {
        (Some(w), Some(h)) => w >= 250 && h >= 230 && h >= w / 2,
        // Old posts sometimes omit dimensions on an otherwise ordinary pict.
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_short_final_panel_and_rejects_real_linked_banner_shape() {
        assert!(panel(Some(407), Some(1256), "20261108-1"));
        assert!(panel(Some(400), Some(250), "20261108-3"));
        assert!(!panel(Some(639), Some(445), "告知用バナー3"));
        assert!(!panel(Some(250), Some(30), ""));
    }

    #[test]
    fn identifies_only_this_blog_posts_and_upgrades_legacy_cdn_links() {
        assert_eq!(post_id("/archives/46882474.html"), Some(46882474));
        assert_eq!(post_id("/archives/cat_1244058.html"), None);
        assert!(image("https://livedoor.blogimg.jp/other/imgs/x.png").is_none());
        let url =
            image("http://livedoor.blogimg.jp/mamekichimameko/imgs/d/3/d3613c23.png").unwrap();
        assert_eq!(url.scheme(), "https");
    }
}
