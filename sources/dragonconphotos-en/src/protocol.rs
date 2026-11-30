const WORK: &str = "dragoncon:work:";
const CHAPTER: &str = "dragoncon:gallery:";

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
    host == "adventuresinatlanta.com"
}

fn picture(raw: &str) -> Option<Url> {
    let u = Url::parse(BASE).ok()?.join(raw).ok()?;
    let u = image_url(u.as_str()).ok()?;
    (u.path().starts_with("/wp-content/uploads/") && u.fragment().is_none() && is_picture(&u))
        .then_some(u)
}

fn slug(s: &str) -> Option<&str> {
    (s.len() <= 100
        && s.contains("dragon-con")
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
    .then_some(s)
}

fn path(work: &str) -> String {
    format!("{BASE}/{work}/")
}

struct Gallery {
    slug: String,
    title: String,
    cover: String,
    date: String,
}

impl Gallery {
    fn row(&self) -> Value {
        let mut row = item(&format!("{WORK}{}", self.slug), &self.title, &self.cover);
        row["url"] = json!(path(&self.slug));
        row["status"] = json!("completed");
        row["authors"] = json!(["Liz and John Attaway"]);
        if !self.date.is_empty() {
            row["description"] = json!(self.date);
        }
        row
    }
}

fn catalog() -> Result<Vec<Gallery>> {
    let doc = Node::parse(&http(&format!("{BASE}/detours/"))?)?;
    let mut seen = BTreeSet::new();
    Ok(doc
        .all("article")?
        .into_iter()
        .filter_map(|article| {
            let a = article.one(".entry-title a[href]")?;
            let title = a.text().ok()?;
            let key = title.to_ascii_lowercase();
            if !key.contains("dragon con") || !key.contains("gallery") {
                return None;
            }
            let href = a.attr("href").ok()?;
            let u = image_url(&href).ok()?;
            let slug = slug(u.path().trim_matches('/'))?;
            seen.insert(slug.to_string()).then(|| Gallery {
                slug: slug.to_string(),
                title,
                cover: picture(&attr(&article, "img.wp-post-image[src]", "src"))
                    .map(|u| u.to_string())
                    .unwrap_or_default(),
                date: text(&article, "time"),
            })
        })
        .collect())
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let mut rows = catalog()?;
    if search {
        let q = search_term(v);
        rows.retain(|r| r.title.to_lowercase().contains(&q) || r.date.to_lowercase().contains(&q));
        if filter_value(v, "order", &["oldest"])? == "oldest" {
            rows.reverse();
        }
    }
    browse_page(v, rows.into_iter().map(|r| r.row()).collect(), 3)
}

fn work(v: &Value) -> Result<Gallery> {
    let key = args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(slug)
        .ok_or("invalid_request")?;
    catalog()?
        .into_iter()
        .find(|r| r.slug == key)
        .ok_or("not_found")
}

fn details(v: &Value) -> Result<Value> {
    Ok(work(v)?.row())
}

fn photos(doc: &Node) -> Result<Vec<Url>> {
    let mut seen = BTreeSet::new();
    Ok(doc
        .all(".entry-content .wp-block-gallery figure")?
        .into_iter()
        .filter_map(|node| {
            let u = picture(&attr(&node, "a[href]", "href"))
                .or_else(|| picture(&attr(&node, "img[src]", "src")))?;
            seen.insert(u.to_string()).then_some(u)
        })
        .collect())
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let gallery = work(v)?;
    let url = path(&gallery.slug);
    let doc = Node::parse(&http(&url)?)?;
    let count = photos(&doc)?.len();
    if count == 0 {
        return Err("chapter_unavailable");
    }
    Ok(vec![C {
        id: format!("{CHAPTER}{}", gallery.slug),
        title: gallery.title,
        url,
        order: 0,
        count: Some(count),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let slug = chapter
        .strip_prefix(CHAPTER)
        .and_then(slug)
        .ok_or("invalid_request")?;
    let doc = Node::parse(&http(&path(slug))?)?;
    let title = text(&doc, ".entry-title").to_ascii_lowercase();
    if !title.contains("dragon con") || !title.contains("gallery") {
        return Err("not_found");
    }
    Ok(photos(&doc)?
        .into_iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &(i + 1).to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
