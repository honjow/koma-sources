use super::*;
use alloc::collections::{BTreeMap, BTreeSet};

pub(super) const WORKS: &[Work] = &[Work {
    id: "/comic/archive",
    title: NAME,
    archive: "https://www.theglassscientists.com/comic/archive",
    cover: "https://www.theglassscientists.com/comicsthumbs/TGS-CH01-PG00-b.jpg",
    description: DESCRIPTION,
}];

const CHAPTER_I: &str = "/comic/chapter-i";
const CHAPTER_II: &str = "/comic/page-00";
const CHAPTER_XII: &str = "/comic/chapter-xii";
const CHAPTER_XVIII: &str = "/comic/chapter-xviii";
const XII_PAGE_30: &str = "/comic/page-30-9";
const XVIII_PAGE_17: &str = "/comic/page-16-19";
const INSERTS: &[&str] = &[
    "/comic/charity-drive-day",
    "/comic/happy-holidays-2016",
    "/comic/happy-holidays-2018",
];

struct Group {
    episode: Episode,
    pages: BTreeMap<usize, String>,
}

fn is_page(path: &str) -> bool {
    path.strip_prefix("/comic/").is_some_and(|slug| {
        slug != "archive"
            && !slug.is_empty()
            && slug
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            && !INSERTS.contains(&path)
    })
}

fn page_number(label: &str) -> Result<usize> {
    let lower = label.to_ascii_lowercase();
    let number = lower.strip_prefix("page").ok_or("parse_error")?.trim();
    if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("parse_error");
    }
    number.parse().map_err(|_| "parse_error")
}

fn insert(pages: &mut BTreeMap<usize, String>, number: usize, path: String) -> Result<()> {
    use alloc::collections::btree_map::Entry;
    match pages.entry(number) {
        Entry::Vacant(entry) => {
            entry.insert(path);
            Ok(())
        }
        Entry::Occupied(entry) if *entry.get() == path => Ok(()),
        Entry::Occupied(_) => Err("parse_error"),
    }
}

fn archive(work: &Work) -> Result<Vec<Group>> {
    let doc = document(work.archive)?;
    let mut groups = Vec::new();
    let mut move_xii_30 = false;
    for card in doc.all(".cc-storyline-contain")? {
        let header = card.require(".cc-storyline-header a[href]")?;
        let chapter = site_path(work.archive, &header.attr("href")?)?;
        if !is_page(&chapter) {
            return Err("parse_error");
        }
        let mut pages = BTreeMap::new();
        for row in card.all(".cc-pagerow a[href]")? {
            let path = site_path(work.archive, &row.attr("href")?)?;
            if INSERTS.contains(&path.as_str()) {
                continue;
            }
            if !is_page(&path) {
                return Err("parse_error");
            }
            let mut number = if path == chapter {
                0
            } else {
                page_number(&row.text()?)?
            };
            // The image filenames and both neighboring reader links establish these
            // two corrections. Keep permalink identity and dedupe if XII/30 is fixed upstream.
            if path == XII_PAGE_30 {
                if number != 30 || !matches!(chapter.as_str(), CHAPTER_I | CHAPTER_XII) {
                    return Err("parse_error");
                }
                if chapter == CHAPTER_I {
                    move_xii_30 = true;
                    continue;
                }
            }
            if path == XVIII_PAGE_17 {
                if chapter != CHAPTER_XVIII || !matches!(number, 16 | 17) {
                    return Err("parse_error");
                }
                number = 17;
            }
            insert(&mut pages, number, path)?;
        }
        groups.push(Group {
            episode: Episode {
                path: chapter,
                title: header.text()?,
                page_count: 0,
            },
            pages,
        });
    }
    if move_xii_30 {
        let target = groups
            .iter_mut()
            .find(|group| group.episode.path == CHAPTER_XII)
            .ok_or("parse_error")?;
        insert(&mut target.pages, 30, XII_PAGE_30.to_string())?;
    }
    if groups.first().map(|group| group.episode.path.as_str()) != Some(CHAPTER_I)
        || groups[0].pages.len() != 24
        || groups[0].pages.get(&23).map(String::as_str) != Some("/comic/page-23")
        || groups.get(1).map(|group| group.episode.path.as_str()) != Some(CHAPTER_II)
    {
        return Err("parse_error");
    }
    let mut seen = BTreeSet::new();
    for group in &mut groups {
        let pages = &group.pages;
        if pages.get(&0) != Some(&group.episode.path)
            || !pages.keys().copied().eq(0..pages.len())
            || pages.values().any(|path| !seen.insert(path.clone()))
        {
            return Err("parse_error");
        }
        group.episode.page_count = pages.len();
    }
    Ok(groups)
}

pub(super) fn episodes(work: &Work) -> Result<Vec<Episode>> {
    Ok(archive(work)?
        .into_iter()
        .map(|group| group.episode)
        .collect())
}

pub(super) fn pages(chapter: &str) -> Result<Value> {
    if !is_page(chapter) {
        return Err("not_found");
    }
    let group = archive(&WORKS[0])?
        .into_iter()
        .find(|group| group.episode.path == chapter)
        .ok_or("not_found")?;
    // Only the requested reader page is resolved in get_image_request.
    let pages: Vec<_> = group.pages.into_iter().map(|(index, path)| {
        json!({"id":path,"index":index,"image":{"kind":"url","url":format!("{BASE}{path}")}})
    }).collect();
    Ok(json!({"pages":pages}))
}

pub(super) fn is_image(url: &Url) -> bool {
    url.host_str() == Some("www.theglassscientists.com")
        && (url.path().starts_with("/comics/") || url.path().starts_with("/comicsthumbs/"))
}

pub(super) fn resolve(raw: &str, _: Option<&str>) -> Result<(String, String)> {
    if let Ok(url) = image_url(BASE, raw) {
        return Ok((url, referer()));
    }
    let path = site_path(BASE, raw)?;
    if !is_page(&path) {
        return Err("not_found");
    }
    let reader = format!("{BASE}{path}");
    let doc = document(&reader)?;
    let image = doc
        .one("#cc-comicbody img[src]")
        .ok_or("chapter_unavailable")?;
    let url = image_url(&reader, &image.attr("src")?)?;
    Ok((url, reader))
}
