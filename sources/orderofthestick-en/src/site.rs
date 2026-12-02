use super::*;
use alloc::collections::BTreeMap;

pub(super) const WORKS: &[Work] = &[Work {
    id: "/comics/oots.html",
    title: NAME,
    archive: "https://www.giantitp.com/comics/oots.html",
    cover: "https://i.giantitp.com/comics/Comics_Head_OOTS.gif",
    description: DESCRIPTION,
}];

fn number(path: &str) -> Option<usize> {
    let digits = path.strip_prefix("/comics/oots")?.strip_suffix(".html")?;
    if digits.len() != 4 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse::<usize>().ok().filter(|&number| number > 0)
}

pub(super) fn episodes(work: &Work) -> Result<Vec<Episode>> {
    let archive = document(work.archive)?;
    let mut episodes = BTreeMap::new();
    for anchor in archive.all("p.ComicList a[href]")? {
        let path = anchor.attr("href")?;
        let Some(number) = number(&path) else {
            continue;
        };
        if let alloc::collections::btree_map::Entry::Vacant(entry) = episodes.entry(number) {
            entry.insert(Episode {
                path,
                title: anchor.text()?,
                page_count: 1,
            });
        }
    }
    // The archive is newest first. Keep the original numbered strips as individual chapters.
    if episodes.is_empty() || !episodes.keys().copied().eq(1..=episodes.len()) {
        return Err("parse_error");
    }
    Ok(episodes.into_values().collect())
}

pub(super) fn is_image(url: &Url) -> bool {
    url.host_str() == Some("i.giantitp.com")
        && (url.path().starts_with("/comics/oots/") || url.path() == "/comics/Comics_Head_OOTS.gif")
}

pub(super) fn pages(chapter: &str) -> Result<Value> {
    number(chapter).ok_or("not_found")?;
    let reader = format!("{BASE}{chapter}");
    let doc = document(&reader)?;
    let images = doc.all(r#"img[src*="/comics/oots/"]"#)?;
    if images.is_empty() {
        return Err("chapter_unavailable");
    }
    let pages: Result<Vec<_>> = images.into_iter().enumerate().map(|(index, img)| {
        let url = image_url(&reader, &img.attr("src")?)?;
        Ok(json!({"id":format!("{chapter}#{}",index + 1),"index":index,"image":{"kind":"url","url":url}}))
    }).collect();
    Ok(json!({"pages":pages?}))
}

pub(super) fn resolve(raw: &str, page_id: Option<&str>) -> Result<(String, String)> {
    let url = image_url(BASE, raw)?;
    let referer = page_id
        .and_then(|id| id.split_once('#'))
        .map(|(path, _)| path)
        .filter(|path| number(path).is_some())
        .map_or_else(referer, |path| format!("{BASE}{path}"));
    Ok((url, referer))
}
