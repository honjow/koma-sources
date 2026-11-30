const ARCHIVE: &str = "https://www.hrcm.ntpc.gov.tw/Service/Publications/Comic";
const WORK: &str = "hrcm:work:";
const CHAPTER: &str = "hrcm:strip:";
const UPLOADS: &str = "/Cms_Data/Contents/HRCM/Media/%E6%AA%94%E6%A1%88%E5%BA%AB/%E6%B0%91%E7%9C%BE%E6%9C%8D%E5%8B%99/%E5%87%BA%E7%89%88%E5%93%81/";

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
    host == "www.hrcm.ntpc.gov.tw"
}

fn pair(s: &str) -> Option<u64> {
    let (start, end) = s.split_once('-')?;
    let start = positive(start)?;
    let end = positive(end)?;
    (start.checked_add(1) == Some(end)).then_some(start)
}

fn picture(raw: &str) -> Option<Url> {
    let url = Url::parse(ARCHIVE).ok()?.join(raw).ok()?;
    let url = image_url(url.as_str()).ok()?;
    if url.query().is_some() || url.fragment().is_some() {
        return None;
    }
    pair(url.path().strip_prefix(UPLOADS)?.strip_suffix(".jpg")?)?;
    Some(url)
}

struct Comic {
    key: String,
    title: String,
    image: Url,
}
impl Comic {
    fn row(&self) -> Value {
        let mut row = item(
            &format!("{WORK}{}", self.key),
            &self.title,
            self.image.as_str(),
        );
        row["url"] = json!(self.image.as_str());
        row["authors"] = json!(["新北市政府高灘地工程管理處"]);
        row["status"] = json!("completed");
        row
    }
}

fn catalog() -> Result<Vec<Comic>> {
    let doc = Node::parse(&http(ARCHIVE)?)?;
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for li in doc.all("#centercontainer .download li")? {
        let Some(image) = picture(&attr(&li, "a.icon-file-picture[href]", "href")) else {
            continue;
        };
        let Some(name) = image
            .path()
            .strip_prefix(UPLOADS)
            .and_then(|s| s.strip_suffix(".jpg"))
        else {
            continue;
        };
        let title = text(&li, "span");
        if title.is_empty() || !seen.insert(name.to_string()) {
            continue;
        }
        rows.push(Comic {
            key: name.into(),
            title,
            image,
        });
    }
    if rows.is_empty() {
        return Err("parse_error");
    }
    Ok(rows)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let mut rows = catalog()?;
    if search {
        let q = search_term(v);
        rows.retain(|a| a.title.contains(&q) || a.key.contains(&q) || "四格漫畫".contains(&q));
        if filter_value(v, "order", &["oldest"])? == "oldest" {
            rows.reverse();
        }
    }
    browse_page(v, rows.into_iter().map(|c| c.row()).collect(), 8)
}

fn selected(v: &Value) -> Result<Comic> {
    let key = args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .filter(|s| pair(s).is_some())
        .ok_or("invalid_request")?;
    catalog()?
        .into_iter()
        .find(|r| r.key == key)
        .ok_or("not_found")
}

fn details(v: &Value) -> Result<Value> {
    Ok(selected(v)?.row())
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let c = selected(v)?;
    Ok(vec![C {
        id: format!("{CHAPTER}{}", c.key),
        title: c.title,
        url: c.image.to_string(),
        order: 0,
        count: Some(1),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let key = chapter
        .strip_prefix(CHAPTER)
        .filter(|s| pair(s).is_some())
        .ok_or("invalid_request")?;
    let u = picture(&format!("{UPLOADS}{key}.jpg")).ok_or("invalid_request")?;
    Ok(vec![page_value(chapter, "1", 0, u.as_str())])
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
