const INDEX: &str = "/core/teenager/artwork_list.php?lmenuid=38&qkind=2";
const VIEW: &str = "/core/teenager/artwork_view.php";
const IMAGES: &str = "/_document/files/mediatype/kind2/";
const WORK: &str = "tntb:work:";
const CHAPTER: &str = "tntb:chapter:";
const GROUPS: &[(&str, &str)] = &[("community", "社會組"), ("school", "高中職組")];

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
    host == "www.tntb.gov.tw"
}

fn picture(raw: &str) -> Option<Url> {
    let u = Url::parse(BASE).ok()?.join(raw).ok()?;
    let u = image_url(u.as_str()).ok()?;
    (u.path().starts_with(IMAGES) && u.fragment().is_none() && is_picture(&u)).then_some(u)
}

fn detail_path(id: u64) -> String {
    format!("{BASE}{VIEW}?lmenuid=38&qkind=2&infoid={id}")
}

struct Exhibition {
    id: u64,
    title: String,
    cover: String,
}

impl Exhibition {
    fn row(&self) -> Value {
        let mut row = item(&format!("{WORK}{}", self.id), &self.title, &self.cover);
        row["url"] = json!(detail_path(self.id));
        row["status"] = json!("completed");
        row["authors"] = json!(["臺南市政府財政稅務局"]);
        row
    }
}

fn catalog() -> Result<Vec<Exhibition>> {
    let doc = Node::parse(&http(&format!("{BASE}{INDEX}"))?)?;
    let mut seen = BTreeSet::new();
    Ok(doc
        .all(".card")?
        .into_iter()
        .filter_map(|card| {
            let a = card.one(".card-text a[href]")?;
            let title = a.text().ok()?;
            if !title.contains("漫畫") {
                return None;
            }
            let href = a.attr("href").ok()?;
            let u = Url::parse(&format!("{BASE}{INDEX}"))
                .ok()?
                .join(&href)
                .ok()?;
            if u.origin().ascii_serialization() != BASE || u.path() != VIEW {
                return None;
            }
            let id = u
                .query_pairs()
                .find_map(|(k, v)| (k == "infoid").then(|| positive(&v)).flatten())?;
            seen.insert(id).then(|| Exhibition {
                id,
                title,
                cover: picture(&attr(&card, "img[src]", "src"))
                    .map(|u| u.to_string())
                    .unwrap_or_default(),
            })
        })
        .collect())
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let mut rows = catalog()?;
    if search {
        let q = search_term(v);
        rows.retain(|r| r.title.to_lowercase().contains(&q));
        if filter_value(v, "order", &["oldest"])? == "oldest" {
            rows.reverse();
        }
    }
    browse_page(v, rows.into_iter().map(|r| r.row()).collect(), 2)
}

fn work_id(v: &Value) -> Result<u64> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(positive)
        .ok_or("invalid_request")
}

fn comic_title(title: &str) -> bool {
    title.contains("漫畫")
}

fn exhibition(id: u64) -> Result<(Node, String)> {
    let doc = Node::parse(&http(&detail_path(id))?)?;
    let title = text(&doc, "h4");
    if !comic_title(&title) || doc.one("#carousel-gallery").is_none() {
        return Err("not_found");
    }
    Ok((doc, title))
}

fn details(v: &Value) -> Result<Value> {
    let id = work_id(v)?;
    let (doc, title) = exhibition(id)?;
    let cover = photo_rows(&doc, id)?
        .into_iter()
        .next()
        .map(|(_, u)| u.to_string())
        .unwrap_or_default();
    Ok(Exhibition { id, title, cover }.row())
}

fn photo_rows(doc: &Node, id: u64) -> Result<Vec<(String, Url)>> {
    let prefix = format!("{IMAGES}{id}/");
    let mut seen = BTreeSet::new();
    Ok(doc
        .all("#carousel-gallery .carousel-inner img[src]")?
        .into_iter()
        .filter_map(|img| {
            let href = img.attr("src").ok()?;
            let u = picture(&href)?;
            if !u.path().starts_with(&prefix) || !seen.insert(u.to_string()) {
                return None;
            }
            let alt = img.attr("alt").unwrap_or_default();
            let group = GROUPS
                .iter()
                .find(|(_, group)| alt.starts_with(*group))
                .map_or("other", |(key, _)| *key);
            Some((group.to_string(), u))
        })
        .collect())
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let id = work_id(v)?;
    let (doc, _) = exhibition(id)?;
    let rows = photo_rows(&doc, id)?;
    let entries = GROUPS.iter().copied().chain([("other", "其他展品")]);
    Ok(entries
        .filter_map(|(key, label)| {
            let count = rows.iter().filter(|(group, _)| group == key).count();
            (count > 0).then(|| C {
                id: format!("{CHAPTER}{id}:{key}"),
                title: label.into(),
                url: detail_path(id),
                order: 0,
                count: Some(count),
            })
        })
        .enumerate()
        .map(|(i, mut c)| {
            c.order = i;
            c
        })
        .collect())
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let (id, key) = chapter
        .strip_prefix(CHAPTER)
        .and_then(|s| s.split_once(':'))
        .ok_or("invalid_request")?;
    let id = positive(id).ok_or("invalid_request")?;
    if !GROUPS.iter().any(|(name, _)| key == *name) && key != "other" {
        return Err("invalid_request");
    }
    let (doc, _) = exhibition(id)?;
    Ok(photo_rows(&doc, id)?
        .into_iter()
        .filter(|(k, _)| k == key)
        .enumerate()
        .map(|(i, (_, u))| page_value(chapter, &(i + 1).to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
