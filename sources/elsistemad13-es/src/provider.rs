use alloc::{collections::BTreeSet, vec::Vec};
use url::Url;

pub(super) const SITE: &str = "https://www.elsistemad13.com/";
pub(super) const IMAGE_NODES: &str = "#comic img[src]";
pub(super) const SNAPSHOT: &str = include_str!("../assets/chapters-2026-12-03.json");

pub(super) type Entry = (alloc::string::String, alloc::string::String, u16);

fn site_url(raw: &str) -> Option<Url> {
    if raw.trim().is_empty() {
        return None;
    }
    let mut url = Url::parse(SITE).ok()?.join(raw).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || !matches!(
            url.host_str(),
            Some("www.elsistemad13.com" | "elsistemad13.com")
        )
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return None;
    }
    url.set_scheme("https").ok()?;
    url.set_host(Some("www.elsistemad13.com")).ok()?;
    url.set_fragment(None);
    Some(url)
}

pub(super) fn comic_url(raw: &str) -> Option<Url> {
    let mut url = site_url(raw)?;
    let slug = entry_slug(&url)?;
    if slug.is_empty() || slug.contains('/') {
        return None;
    }
    url.set_query(None);
    Some(url)
}

pub(super) fn entry_slug(url: &Url) -> Option<&str> {
    if let Some(path) = url.path().strip_prefix("/comic/") {
        return Some(path.trim_end_matches('/'));
    }
    let slug = url
        .path()
        .strip_prefix("/uncategorized/")?
        .trim_end_matches('/');
    matches!(slug, "425-puntiaguda" | "estreno").then_some(slug)
}

pub(super) fn chapter_url(slug: &str) -> Option<Url> {
    let directory = if matches!(slug, "425-puntiaguda" | "estreno") {
        "uncategorized"
    } else {
        "comic"
    };
    comic_url(&alloc::format!("{SITE}{directory}/{slug}/"))
}

pub(super) fn artwork(raw: &str) -> Option<Url> {
    let url = site_url(raw)?;
    (url.path().starts_with("/comics/") || url.path().starts_with("/wp-content/uploads/"))
        .then_some(url)
}

pub(super) fn snapshot() -> Result<Vec<Entry>, &'static str> {
    serde_json::from_str(SNAPSHOT).map_err(|_| "internal_error")
}

/// The live archive is newest-first. Stop at its first known permalink so
/// the packaged history and live updates touch exactly once.
pub(super) fn merge(archived: Vec<Entry>, mut live: Vec<Entry>) -> Option<Vec<Entry>> {
    let archived_ids: BTreeSet<_> = archived.iter().map(|entry| entry.0.as_str()).collect();
    let overlap = live
        .iter()
        .position(|entry| archived_ids.contains(entry.0.as_str()))?;
    let anchor = archived
        .iter()
        .position(|entry| entry.0 == live[overlap].0)?;
    let mut seen = BTreeSet::new();
    live.truncate(overlap + 1);
    live.retain(|entry| seen.insert(entry.0.clone()));
    live.extend(archived.into_iter().skip(anchor + 1));
    Some(live)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::{borrow::ToOwned, vec};
    use scraper::{Html, Selector};

    #[test]
    fn historical_snapshot_and_live_overlap_preserve_unique_order() {
        let old = snapshot().unwrap();
        assert_eq!(old.len(), 1941);
        assert_eq!(old.last().unwrap().0, "webcomic-01-manifiestate-2");
        assert_eq!(
            old.iter().map(|row| &row.0).collect::<BTreeSet<_>>().len(),
            old.len()
        );

        let new = ("test-chapter".to_owned(), "Test chapter".to_owned(), 2026);
        let live = vec![new.clone(), new, old[0].clone(), old[1].clone()];
        let merged = merge(old.clone(), live).unwrap();
        assert_eq!(merged.len(), old.len() + 1);
        assert_eq!(&merged[1..], old.as_slice());
        assert!(merge(old, Vec::new()).is_none());
    }

    #[test]
    fn oldest_comic_uses_https_and_excludes_sidebar_graphics() {
        let doc = Html::parse_document(include_str!("../tests/oldest.html"));
        let selector = Selector::parse(IMAGE_NODES).unwrap();
        let images: Vec<_> = doc
            .select(&selector)
            .filter_map(|img| artwork(img.value().attr("src")?))
            .collect();
        assert_eq!(images.len(), 1);
        assert_eq!(
            images[0].as_str(),
            "https://www.elsistemad13.com/comics/2009-12-10-Tira001.jpg"
        );
        assert!(
            comic_url("http://elsistemad13.com/comic/dirigismo/#respond")
                .unwrap()
                .as_str()
                .starts_with(SITE)
        );
        assert!(artwork("//example.org/comics/a.jpg").is_none());
        assert_eq!(
            chapter_url("425-puntiaguda").unwrap().path(),
            "/uncategorized/425-puntiaguda/"
        );
        assert_eq!(
            chapter_url("estreno").unwrap().path(),
            "/uncategorized/estreno/"
        );
    }
}
