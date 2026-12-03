use url::Url;

use super::archive::permalink_path;

#[cfg(target_arch = "wasm32")]
use super::{
    archive::ArchiveGroup,
    runtime::{
        port::{Node, Result},
        read_pages,
    },
};
#[cfg(target_arch = "wasm32")]
use alloc::{format, string::String, vec::Vec};

fn is_comic_image_anchor(anchor: &str) -> bool {
    anchor.strip_prefix("comic-image-").is_some_and(|number| {
        !number.starts_with('0')
            && number.parse::<u32>().is_ok_and(|number| number > 0)
            && number.bytes().all(|byte| byte.is_ascii_digit())
    })
}

pub(crate) fn valid_permalink(url: &Url) -> bool {
    permalink_path(url.path(), "/comic/") && url.fragment().is_some_and(is_comic_image_anchor)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn valid_image_path(path: &str) -> bool {
    path.starts_with("/your_content/comics/")
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn parse_archive(doc: &Node) -> Result<Vec<ArchiveGroup>> {
    let archive = doc.require("#archive-content")?;
    let banners = archive.all(".archive-banner-container")?;
    let grids = archive.all(".archive-banner-container + .archive-grid")?;
    if banners.len() != grids.len() {
        return Err("parse_error");
    }
    banners
        .into_iter()
        .zip(grids)
        .map(|(banner, grid)| {
            let chapter = banner.require(".archive-section[id]")?;
            Ok(ArchiveGroup {
                key: chapter.attr("id")?,
                title: chapter.text()?,
                pages: read_pages(&grid, "a[href]", Some(".archive-thumbnail-title"))?,
            })
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn comic_image(doc: &Node, anchor: Option<&str>) -> Result<String> {
    let anchor = anchor
        .filter(|anchor| is_comic_image_anchor(anchor))
        .ok_or("parse_error")?;
    // Each anchor selects its own image, even when several share a permalink.
    doc.require(&format!("img.comic-image#{anchor}"))?
        .attr("src")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_identity_preserves_utf8_spaces_and_each_image_anchor() {
        use crate::archive::{deduplicate_pages, ArchiveGroup, ArchivePage};

        let base = Url::parse("https://www.tamberlanecomic.com/").unwrap();
        let cover = base.join("/comic/Chapter 1/#comic-image-1").unwrap();
        assert!(valid_permalink(&cover));
        assert_eq!(cover.path(), "/comic/Chapter%201/");
        let utf8 = base.join("/comic/前 半/#comic-image-2").unwrap();
        assert!(valid_permalink(&utf8));
        assert_eq!(utf8.path(), "/comic/%E5%89%8D%20%E5%8D%8A/");

        let mut group = ArchiveGroup {
            key: "chapter".into(),
            title: "Chapter".into(),
            pages: Vec::new(),
        };
        for i in 1..=5 {
            let url = base
                .join(&format!("/comic/475-479/#comic-image-{i}"))
                .unwrap();
            assert!(valid_permalink(&url));
            for _ in 0..2 {
                group.pages.push(ArchivePage {
                    url: url.clone(),
                    title: format!("Page {i}"),
                });
            }
        }
        deduplicate_pages(core::slice::from_mut(&mut group));
        assert_eq!(group.key, "chapter");
        assert_eq!(group.title, "Chapter");
        assert_eq!(group.pages.len(), 5);
        assert_eq!(group.pages[4].title, "Page 5");
        for bad in [
            "/comic/475-479/",
            "/comic/475-479/#comic-image-0",
            "/comic/475-479/#comic-image-+1",
            "/comic/475-479/#comic-image-1,body",
        ] {
            assert!(!valid_permalink(&base.join(bad).unwrap()));
        }
    }
}
