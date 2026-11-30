const ARCHIVE: &str = "https://www.familycouncil.gov.hk/tc/but_family/comic_strips.html";
const WORK: &str = "familycouncil:work:";
const CHAPTER: &str = "familycouncil:comic:";

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[listing(r,"archive","listing.archive")?]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        vec![localized_filter(
            r,
            "order",
            "filter.order",
            &[("", "filter.newest"), ("oldest", "filter.oldest")],
        )?],
    ))
}

fn allowed_image_host(host: &str) -> bool {
    host == "www.familycouncil.gov.hk"
}

fn picture(raw: &str) -> Option<Url> {
    let u = Url::parse(ARCHIVE).ok()?.join(raw).ok()?;
    let u = image_url(u.as_str()).ok()?;
    (u.path().starts_with("/images/comic/") && u.fragment().is_none() && is_picture(&u))
        .then_some(u)
}

struct Strip {
    id: u64,
    title: String,
    date: String,
    cover: Url,
    pages: Vec<Url>,
}

impl Strip {
    fn row(&self) -> Value {
        let mut row = item(
            &format!("{WORK}{}", self.id),
            &self.title,
            self.cover.as_str(),
        );
        row["url"] = json!(ARCHIVE);
        row["authors"] = json!(["香港家庭議會"]);
        row["description"] = json!(self.date);
        row["status"] = json!("completed");
        row
    }
}

fn gallery_id(attr: &str) -> Option<u64> {
    positive(
        attr.strip_prefix("prettyPhoto[gallery")?
            .strip_suffix(']')?,
    )
}

fn strip_id(kind: &str, image: &Url) -> Option<u64> {
    if kind == "prettyPhoto" {
        let file = image.path().rsplit('/').next()?;
        return positive(file.strip_prefix('c')?.strip_suffix("_1.jpg")?);
    }
    gallery_id(kind)
}

fn catalog() -> Result<Vec<Strip>> {
    let doc = Node::parse(&http(ARCHIVE)?)?;
    let mut works = BTreeSet::new();
    let mut rows = Vec::new();
    for card in doc.all(".comic_strips_div")? {
        let Some(first) = card.one("a[data-rel]") else {
            continue;
        };
        let Some(first_page) = picture(&first.attr("href")?) else {
            continue;
        };
        let Some(id) = strip_id(&first.attr("data-rel")?, &first_page) else {
            continue;
        };
        let title = attr(&first, "img[alt]", "alt");
        let cover = picture(&attr(&first, "img[src]", "src")).unwrap_or(first_page);
        let mut seen = BTreeSet::new();
        let pages = card
            .all("a[data-rel][href]")?
            .into_iter()
            .filter_map(|link| {
                let u = picture(&link.attr("href").ok()?)?;
                if strip_id(&link.attr("data-rel").ok()?, &u)? != id {
                    return None;
                }
                seen.insert(u.to_string()).then_some(u)
            })
            .collect::<Vec<_>>();
        if !title.is_empty() && !pages.is_empty() && works.insert(id) {
            rows.push(Strip {
                id,
                title,
                date: text(&card, ".comic_strips_text span"),
                cover,
                pages,
            });
        }
    }
    Ok(rows)
}

fn date_key(s: &str) -> [u32; 3] {
    let mut key = [0; 3];
    for (slot, field) in key.iter_mut().zip(s.split(['-', '/'])) {
        *slot = field.parse().unwrap_or(0);
    }
    key
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let mut rows = catalog()?;
    let oldest = search && filter_value(v, "order", &["oldest"])? == "oldest";
    if search {
        let q = search_term(v);
        rows.retain(|r| r.title.to_lowercase().contains(&q) || r.date.contains(&q));
    }
    rows.sort_by_key(|r| date_key(&r.date));
    if !oldest {
        rows.reverse();
    }
    browse_page(v, rows.into_iter().map(|r| r.row()).collect(), 8)
}

fn find(id: u64) -> Result<Strip> {
    catalog()?
        .into_iter()
        .find(|r| r.id == id)
        .ok_or("not_found")
}

fn selected(v: &Value) -> Result<Strip> {
    find(
        args_id(v, "mangaId")?
            .strip_prefix(WORK)
            .and_then(positive)
            .ok_or("invalid_request")?,
    )
}

fn details(v: &Value) -> Result<Value> {
    Ok(selected(v)?.row())
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let w = selected(v)?;
    Ok(vec![C {
        id: format!("{CHAPTER}{}", w.id),
        title: w.title,
        url: ARCHIVE.into(),
        order: 0,
        count: Some(w.pages.len()),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let id = chapter
        .strip_prefix(CHAPTER)
        .and_then(positive)
        .ok_or("invalid_request")?;
    Ok(find(id)?
        .pages
        .into_iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &(i + 1).to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
