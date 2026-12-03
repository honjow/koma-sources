// Shared page identities and archive groups for single-work comic sites.
use alloc::{collections::BTreeSet, string::String, vec::Vec};
use url::Url;

pub(crate) struct ArchivePage {
    pub url: Url,
    pub title: String,
}

pub(crate) struct ArchiveGroup {
    pub key: String,
    pub title: String,
    pub pages: Vec<ArchivePage>,
}

pub(crate) fn deduplicate_pages(groups: &mut [ArchiveGroup]) {
    let mut seen = BTreeSet::new();
    for group in groups {
        group.pages.retain(|page| seen.insert(page.url.clone()));
    }
}

pub(crate) fn permalink_path(path: &str, prefix: &str) -> bool {
    path.strip_prefix(prefix)
        .and_then(|path| path.strip_suffix('/'))
        .is_some_and(|slug| !slug.is_empty() && !slug.contains('/'))
}
