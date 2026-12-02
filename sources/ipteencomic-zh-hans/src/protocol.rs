const CATALOG: &str = "https://www.ipd.gov.hk/filemanager/ipd/Comic/sc/list_Comic_267.js";
const ARCHIVE: &str = "https://www.ip-kids.gov.hk/sc/comics/index.html";
const MEDIA: &str = "https://www.ipd.gov.hk";
const UPLOADS: &str = "/filemanager/ipd/Comic/sc/upload/";
const WORK: &str = "ipteen:comic:";
const CHAPTER: &str = "ipteen:strip:";

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[
        listing(r, "archive", "listing.archive")?,
        listing(r, "1", "filter.ip1")?,
        listing(r, "2", "filter.ip2")?,
        listing(r, "3", "filter.sun")?
    ]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(vec![
        localized_filter(
            r,
            "order",
            "filter.order",
            &[("", "filter.newest"), ("oldest", "filter.oldest")],
        )?,
        localized_filter(
            r,
            "category",
            "filter.category",
            &[
                ("", "filter.all"),
                ("1", "filter.ip1"),
                ("2", "filter.ip2"),
                ("3", "filter.sun"),
            ],
        )?,
    ]))
}

fn allowed_image_host(host: &str) -> bool {
    host == "www.ipd.gov.hk"
}

fn picture(raw: &str) -> Option<(u64, Url)> {
    let u = Url::parse(MEDIA).ok()?.join(raw).ok()?;
    let u = image_url(u.as_str()).ok()?;
    if !is_picture(&u) || u.query().is_some() || u.fragment().is_some() {
        return None;
    }
    let (id, file) = u.path().strip_prefix(UPLOADS)?.split_once('/')?;
    if file.contains('/') {
        return None;
    }
    Some((positive(id)?, u))
}

// The public file contains JSON-shaped arrays with single-quoted strings.
// Normalize the quotes as data, keeping all JavaScript execution outside the source.
fn array(body: &str, name: &str) -> Result<Value> {
    let data = body
        .split_once(&format!("var {name} = "))
        .and_then(|(_, rest)| rest.split_once("];").map(|(head, _)| head))
        .ok_or("parse_error")?;
    let mut json = String::with_capacity(data.len() + 1);
    let mut quote = None;
    let mut chars = data.chars();
    while let Some(c) = chars.next() {
        if let Some(open) = quote {
            match c {
                '\\' => {
                    let next = chars.next().ok_or("parse_error")?;
                    if open != '\'' || next != '\'' {
                        json.push('\\');
                    }
                    json.push(next);
                }
                _ if c == open => {
                    json.push('"');
                    quote = None;
                }
                '"' => json.push_str("\\\""),
                _ => json.push(c),
            }
        } else if matches!(c, '\'' | '"') {
            quote = Some(c);
            json.push('"');
        } else {
            json.push(c);
        }
    }
    json.push(']');
    serde_json::from_str(&json).map_err(|_| "parse_error")
}

struct Strip {
    id: u64,
    name: String,
    category: u64,
    series: String,
    image: Url,
}

impl Strip {
    fn url(&self) -> String {
        format!("{ARCHIVE}#subIndex-{}", self.category)
    }

    fn row(&self) -> Value {
        let mut row = item(
            &format!("{WORK}{}", self.id),
            &self.name,
            self.image.as_str(),
        );
        row["url"] = json!(self.url());
        row["authors"] = json!(["香港知识产权署"]);
        row["tags"] = json!([self.series]);
        row["status"] = json!("completed");
        row
    }
}

fn catalog() -> Result<Vec<Strip>> {
    let body = http(CATALOG)?;
    let items = array(&body, "comic")?;
    let categories = array(&body, "category")?;
    let categories = categories.as_array().ok_or("parse_error")?;
    let mut seen = BTreeSet::new();
    let mut rows = items
        .as_array()
        .ok_or("parse_error")?
        .iter()
        .filter_map(|row| {
            let (id, image) = picture(row["url"].as_str()?)?;
            let name = row["title"].as_str()?.trim();
            let category = row["categoryid"].as_str().and_then(positive)?;
            let series = categories
                .iter()
                .find(|x| x["categoryid"] == row["categoryid"])?["name"]
                .as_str()?;
            if name.is_empty() || !seen.insert(id) {
                return None;
            }
            Some(Strip {
                id,
                name: name.into(),
                category,
                series: series.into(),
                image,
            })
        })
        .collect::<Vec<_>>();
    if rows.is_empty() {
        return Err("parse_error");
    }
    rows.sort_by_key(|r| r.category);
    Ok(rows)
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let mut rows = catalog()?;
    let category = if search {
        filter_value(v, "category", &["1", "2", "3"])?
    } else {
        match v["args"]["listingId"].as_str() {
            None | Some("archive") => "",
            Some(id @ ("1" | "2" | "3")) => id,
            _ => return Err("invalid_request"),
        }
    }
    .parse::<u64>()
    .ok();
    if let Some(category) = category {
        rows.retain(|row| row.category == category);
    }
    if search {
        let q = search_term(v);
        rows.retain(|row| {
            row.name.to_lowercase().contains(&q) || row.series.to_lowercase().contains(&q)
        });
        if filter_value(v, "order", &["oldest"])? == "oldest" {
            rows.reverse();
        }
    }
    browse_page(v, rows.into_iter().map(|r| r.row()).collect(), 12)
}

fn get(raw: &str, prefix: &str) -> Result<Strip> {
    let id = raw
        .strip_prefix(prefix)
        .and_then(positive)
        .ok_or("invalid_request")?;
    catalog()?
        .into_iter()
        .find(|r| r.id == id)
        .ok_or("not_found")
}

fn details(v: &Value) -> Result<Value> {
    Ok(get(args_id(v, "mangaId")?, WORK)?.row())
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let strip = get(args_id(v, "mangaId")?, WORK)?;
    Ok(vec![C {
        id: format!("{CHAPTER}{}", strip.id),
        url: strip.url(),
        title: strip.name,
        order: 0,
        count: Some(1),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let strip = get(chapter, CHAPTER)?;
    Ok(vec![page_value(chapter, "1", 0, strip.image.as_str())])
}

fn image_request(v: &Value) -> Result<Value> {
    let (_, u) = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
