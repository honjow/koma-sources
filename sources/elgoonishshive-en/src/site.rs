use super::*;
use alloc::collections::BTreeMap;

pub(super) const WORKS: &[Work] = &[
    Work {
        id: "/comic/archive",
        title: NAME,
        archive: "https://www.egscomics.com/comic/archive",
        cover: "https://www.egscomics.com/comics/20020121_cqrF.gif",
        description: DESCRIPTION,
    },
    Work {
        id: "/egsnp/archive",
        title: "EGS:NP",
        archive: "https://www.egscomics.com/egsnp/archive",
        cover: "https://www.egscomics.com/comics/20040224_TcQ2.png",
        description: "Dan Shive's companion series to El Goonish Shive, with short stories alongside the main comic.",
    },
    Work {
        id: "/sketchbook/archive",
        title: "Sketchbook",
        archive: "https://www.egscomics.com/sketchbook/archive",
        cover: "https://www.egscomics.com/comics/20020701_RyN5.gif",
        description: "Dan Shive's archive of one-off comics and sketches from the El Goonish Shive website.",
    },
];

struct Group {
    episode: Episode,
    start: usize,
}

struct Archive {
    groups: Vec<Group>,
    pages: Vec<String>,
}

fn work_for_page(path: &str) -> Option<&'static Work> {
    let (section, slug) = path.strip_prefix('/')?.split_once('/')?;
    if slug == "archive"
        || slug.is_empty()
        || !slug
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return None;
    }
    WORKS.iter().find(|work| {
        work.id
            .strip_suffix("/archive")
            .and_then(|p| p.strip_prefix('/'))
            == Some(section)
    })
}

fn archive(work: &Work) -> Result<Archive> {
    let doc = document(work.archive)?;
    let mut pages = Vec::new();
    let mut indices = BTreeMap::new();
    for option in doc.all("select[name=comic] option[value]")? {
        let value = option.attr("value")?;
        if value.trim().is_empty() {
            continue;
        }
        // The option value is relative to the site root, not the archive directory.
        let path = site_path(&referer(), &value)?;
        if work_for_page(&path).map(|work| work.id) != Some(work.id)
            || indices.insert(path.clone(), pages.len()).is_some()
        {
            return Err("parse_error");
        }
        pages.push(path);
    }

    let mut headings = BTreeMap::new();
    for group in doc.all(".cc-storyline-contain")? {
        let Some(anchor) = group.one(".cc-storyline-header a[href]") else {
            continue;
        };
        // A linked top-level heading can point deep into the series. Only child
        // headings partition the ordered dropdown, even when headings are shuffled.
        let style = group.attr("style")?;
        if style.replace(' ', "").trim_end_matches(';') == "margin-left:0px" {
            continue;
        }
        let path = site_path(work.archive, &anchor.attr("href")?)?;
        let start = *indices.get(&path).ok_or("parse_error")?;
        if headings.insert(start, (path, anchor.text()?)).is_some() {
            return Err("parse_error");
        }
    }
    if headings.first_key_value().map(|(&start, _)| start) != Some(0) {
        return Err("parse_error");
    }
    let mut groups = Vec::new();
    let mut headings = headings.into_iter().peekable();
    while let Some((start, (path, title))) = headings.next() {
        let end = headings.peek().map_or(pages.len(), |(next, _)| *next);
        groups.push(Group {
            episode: Episode {
                path,
                title,
                page_count: end - start,
            },
            start,
        });
    }
    Ok(Archive { groups, pages })
}

pub(super) fn episodes(work: &Work) -> Result<Vec<Episode>> {
    Ok(archive(work)?
        .groups
        .into_iter()
        .map(|group| group.episode)
        .collect())
}

pub(super) fn pages(chapter: &str) -> Result<Value> {
    let work = work_for_page(chapter).ok_or("not_found")?;
    let archive = archive(work)?;
    let group = archive
        .groups
        .iter()
        .find(|group| group.episode.path == chapter)
        .ok_or("not_found")?;
    let paths = &archive.pages[group.start..group.start + group.episode.page_count];
    // Resolve the actual image only when the reader requests a particular page.
    let pages: Vec<_> = paths.iter().enumerate().map(|(index, path)| {
        json!({"id":path,"index":index,"image":{"kind":"url","url":format!("{BASE}{path}")}})
    }).collect();
    Ok(json!({"pages":pages}))
}

pub(super) fn is_image(url: &Url) -> bool {
    url.host_str() == Some("www.egscomics.com") && url.path().starts_with("/comics/")
}

pub(super) fn resolve(raw: &str, _: Option<&str>) -> Result<(String, String)> {
    if let Ok(url) = image_url(BASE, raw) {
        return Ok((url, referer()));
    }
    let path = site_path(BASE, raw)?;
    work_for_page(&path).ok_or("not_found")?;
    let reader = format!("{BASE}{path}");
    let doc = document(&reader)?;
    let image = doc
        .one("#cc-comicbody img[src]")
        .ok_or("chapter_unavailable")?;
    // Joining against the reader URL normalizes the site's historical /../ paths.
    let url = image_url(&reader, &image.attr("src")?)?;
    Ok((url, reader))
}
