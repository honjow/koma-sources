use alloc::string::String;
use url::Url;

use super::archive::{permalink_path, ArchiveGroup, ArchivePage};
#[cfg(target_arch = "wasm32")]
use super::runtime::{
    port::{Node, Result},
    read_pages,
};
#[cfg(target_arch = "wasm32")]
use alloc::vec::Vec;

const DOGPATCH: &str = "246";
const OBVERSE_REVERSE: &str = "258";
const BEFORE: &str = "/archive/obverse-reverse-ch3-page-10/";
const MISPLACED: &str = "/archive/obverse-reverse-ch3-page-11/";
const AFTER: &str = "/archive/obverse-reverse-ch3-page-12/";

pub(crate) fn valid_permalink(url: &Url) -> bool {
    permalink_path(url.path(), "/archive/") && url.fragment().is_none()
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn valid_image_path(path: &str) -> bool {
    path.starts_with("/wp-content/uploads/")
}

fn restore_obverse_page(groups: &mut [ArchiveGroup]) -> core::result::Result<(), &'static str> {
    let Some(origin) = groups.iter().position(|group| group.key == DOGPATCH) else {
        return Ok(());
    };
    let Some(misplaced) = groups[origin]
        .pages
        .iter()
        .position(|page| page.url.path() == MISPLACED)
    else {
        return Ok(());
    };
    let destination = groups
        .iter()
        .position(|group| group.key == OBVERSE_REVERSE)
        .ok_or("parse_error")?;
    let path = |page: &ArchivePage, expected| page.url.path() == expected;
    // The official reader links page 10 to 11 and page 12 back to 11.
    // Correct only this URL once the two verified neighbours are present.
    let pages = &groups[destination].pages;
    if pages.windows(3).any(|pages| {
        path(&pages[0], BEFORE) && path(&pages[1], MISPLACED) && path(&pages[2], AFTER)
    }) {
        groups[origin].pages.remove(misplaced);
        return Ok(());
    }
    let offset = pages
        .windows(2)
        .position(|pages| path(&pages[0], BEFORE) && path(&pages[1], AFTER))
        .ok_or("parse_error")?;
    let page = groups[origin].pages.remove(misplaced);
    groups[destination].pages.insert(offset + 1, page);
    Ok(())
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn parse_archive(doc: &Node) -> Result<Vec<ArchiveGroup>> {
    let mut groups: Vec<_> = doc
        .all(".chapters__chapter[data-id]")?
        .into_iter()
        .map(|section| {
            Ok(ArchiveGroup {
                key: section.attr("data-id")?,
                title: section.require(".chapters__link[title]")?.attr("title")?,
                pages: read_pages(&section, ".chapters__pagelist-item[href]", None)?,
            })
        })
        .collect::<Result<_>>()?;
    restore_obverse_page(&mut groups)?;
    Ok(groups)
}

fn image_source(lazy: Option<String>, noscript: impl FnOnce() -> Option<String>) -> Option<String> {
    let usable = |src: &String| !src.trim().is_empty() && !src.trim_start().starts_with("data:");
    lazy.filter(usable).or_else(|| noscript().filter(usable))
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn comic_image(doc: &Node, _: Option<&str>) -> Result<String> {
    let comic = doc.require(".webcomic-image")?;
    let lazy = comic
        .one("img.attachment-full[data-src]")
        .and_then(|img| img.attr("data-src").ok());
    image_source(lazy, || {
        let fallback = comic.one("noscript")?;
        if let Some(img) = fallback.one("img.attachment-full[src]") {
            return img.attr("src").ok();
        }
        // Some host HTML parsers expose the noscript contents as raw text.
        let fragment = Node::parse(&fallback.text().ok()?).ok()?;
        fragment.one("img.attachment-full[src]")?.attr("src").ok()
    })
    .ok_or("parse_error")
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn group(key: &str, paths: &[&str]) -> ArchiveGroup {
        ArchiveGroup {
            key: key.into(),
            title: key.into(),
            pages: paths
                .iter()
                .map(|path| {
                    let url = Url::parse(&format!("https://www.skindeepcomic.com{path}")).unwrap();
                    assert!(valid_permalink(&url));
                    ArchivePage {
                        url,
                        title: (*path).into(),
                    }
                })
                .collect(),
        }
    }

    #[test]
    fn moves_page_eleven_between_verified_neighbours_once() {
        let mut groups = [
            group(
                DOGPATCH,
                &["/archive/greetings-from-dogpatch-51-the-end/", MISPLACED],
            ),
            group(OBVERSE_REVERSE, &[BEFORE, AFTER]),
        ];
        restore_obverse_page(&mut groups).unwrap();
        restore_obverse_page(&mut groups).unwrap();
        crate::archive::deduplicate_pages(&mut groups);
        assert_eq!(groups[0].pages.len(), 1);
        assert_eq!(
            groups[1]
                .pages
                .iter()
                .map(|page| page.title.as_str())
                .collect::<alloc::vec::Vec<_>>(),
            vec![BEFORE, MISPLACED, AFTER]
        );
        assert_eq!(groups[1].title, OBVERSE_REVERSE);
    }

    #[test]
    fn lazy_image_wins_and_noscript_recovers_missing_source() {
        assert_eq!(
            image_source(Some("/art/original.jpg".into()), || panic!(
                "unused fallback"
            )),
            Some("/art/original.jpg".into())
        );
        assert_eq!(
            image_source(Some("data:image/png;base64,placeholder".into()), || Some(
                "/art/original.webp".into()
            )),
            Some("/art/original.webp".into())
        );
        assert_eq!(image_source(None, || None), None);
    }
}
