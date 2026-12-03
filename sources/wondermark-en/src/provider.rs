use url::Url;

use super::archive::{permalink_path, ArchiveGroup};
#[cfg(target_arch = "wasm32")]
use super::runtime::{
    port::{Node, Result},
    read_pages,
};
#[cfg(target_arch = "wasm32")]
use alloc::{string::String, vec::Vec};

pub(crate) fn valid_permalink(url: &Url) -> bool {
    permalink_path(url.path(), "/c/") && url.fragment().is_none()
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn valid_image_path(path: &str) -> bool {
    path.starts_with("/storage/")
}

fn oldest_first(groups: &mut [ArchiveGroup]) {
    // The official table shows newest years first and newest strips first
    // within each year. Reverse both sequences, including special slugs.
    groups.reverse();
    for group in groups {
        group.pages.reverse();
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn parse_archive(doc: &Node) -> Result<Vec<ArchiveGroup>> {
    let mut groups: Vec<_> = doc
        .all("table.comicarchive-table")?
        .into_iter()
        .map(|table| {
            let year = table.require(".comicarchive-year")?.text()?;
            if year.len() != 4 || !year.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err("parse_error");
            }
            Ok(ArchiveGroup {
                key: year.clone(),
                title: year,
                pages: read_pages(&table, ".comicarchive-title a[href]", None)?,
            })
        })
        .collect::<Result<_>>()?;
    oldest_first(&mut groups);
    Ok(groups)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn comic_image(doc: &Node, _: Option<&str>) -> Result<String> {
    doc.require(".webcomic-media img.attachment-full")?
        .attr("src")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::{deduplicate_pages, ArchivePage};

    fn group(year: &str, slugs: &[&str]) -> ArchiveGroup {
        ArchiveGroup {
            key: year.into(),
            title: year.into(),
            pages: slugs
                .iter()
                .map(|slug| {
                    let url = Url::parse(&format!("https://wondermark.com/c/{slug}/")).unwrap();
                    assert!(valid_permalink(&url));
                    ArchivePage {
                        url,
                        title: (*slug).into(),
                    }
                })
                .collect(),
        }
    }

    #[test]
    fn oldest_first_preserves_year_gap_and_reprint_order() {
        let mut groups = [
            group("2023", &["1000", "reprint"]),
            group("2021", &["reprint", "0999"]),
        ];
        oldest_first(&mut groups);
        deduplicate_pages(&mut groups);
        assert_eq!(groups[0].key, "2021");
        assert_eq!(groups[0].pages[0].title, "0999");
        assert_eq!(groups[0].pages[1].title, "reprint");
        assert_eq!(groups[1].title, "2023");
        assert_eq!(groups[1].pages.len(), 1);
        assert_eq!(groups[1].pages[0].title, "1000");
    }
}
