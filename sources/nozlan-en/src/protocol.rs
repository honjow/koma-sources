const WORK: &str = "nozlan:work:";
const CHAPTER: &str = "nozlan:chapter:";

#[derive(Clone, Copy)]
enum Collection {
    Conventions,
    Galleries,
}

impl Collection {
    fn route(self) -> &'static str {
        match self {
            Self::Conventions => "cosplay",
            Self::Galleries => "gallery",
        }
    }
}

fn listings(r: &[u8]) -> Result<Value> {
    Ok(json!({"listings":[
        listing(r,"conventions","listing.conventions")?,
        listing(r,"galleries","listing.galleries")?
    ]}))
}

fn filters(r: &[u8]) -> Result<Value> {
    Ok(search_filters(
        r,
        vec![
            localized_filter(
                r,
                "collection",
                "filter.collection",
                &[
                    ("", "filter.all"),
                    ("conventions", "listing.conventions"),
                    ("galleries", "listing.galleries"),
                ],
            )?,
            localized_filter(
                r,
                "country",
                "filter.country",
                &[("", "filter.all"), ("nl", "filter.nl"), ("be", "filter.be")],
            )?,
        ],
    ))
}

fn allowed_image_host(host: &str) -> bool {
    host == "img.nozlan.com"
}

fn picture(raw: &str) -> Option<Url> {
    let u = image_url(raw).ok()?;
    (u.fragment().is_none()
        && is_picture(&u)
        && [
            "/cosplay/full/",
            "/gallery/full/",
            "/site/img/cosplay/preview/",
            "/site/img/article/",
        ]
        .iter()
        .any(|p| u.path().starts_with(p)))
    .then_some(u)
}

fn slug(s: &str) -> Option<&str> {
    (!s.is_empty()
        && s.len() <= 100
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
    .then_some(s)
}

fn detail_url(ty: Collection, id: &str, page: usize) -> String {
    let url = format!("{BASE}/{}/{id}", ty.route());
    if page == 1 {
        url
    } else {
        format!("{url}/{page}")
    }
}

fn list(ty: Collection, q: &str, country: &str) -> Result<Vec<Value>> {
    let (path, selector, title_selector) = match ty {
        Collection::Conventions => ("/cosplay", "a.card[href^='/cosplay/']", ".card-title"),
        Collection::Galleries => ("/galleries", "a.post[href^='/gallery/']", "h3"),
    };
    if matches!(ty, Collection::Galleries) && !country.is_empty() {
        return Ok(Vec::new());
    }
    let doc = Node::parse(&http(&format!("{BASE}{path}"))?)?;
    let mut seen = BTreeSet::new();
    Ok(doc
        .all(selector)?
        .into_iter()
        .filter_map(|card| {
            let href = card.attr("href").ok()?;
            let id = slug(
                href.strip_prefix('/')?
                    .strip_prefix(ty.route())?
                    .strip_prefix('/')?,
            )?;
            let title = text(&card, title_selector);
            let flag = attr(&card, ".card-meta img.flag", "src");
            if title.is_empty()
                || !title.to_lowercase().contains(q)
                || !seen.insert(id.to_string())
                || (!country.is_empty() && flag != format!("/assets/img/flags/{country}.png"))
            {
                return None;
            }
            let cover = picture(&attr(&card, "img", "src"));
            let mut row = item(
                &format!("{WORK}{}:{id}", ty.route()),
                &title,
                cover.as_ref().map_or("", Url::as_str),
            );
            row["status"] = json!("completed");
            row["url"] = json!(detail_url(ty, id, 1));
            Some(row)
        })
        .collect())
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let selected = if search {
        filter_value(v, "collection", &["conventions", "galleries"])?
    } else {
        match v["args"]["listingId"].as_str() {
            None | Some("conventions") => "conventions",
            Some("galleries") => "galleries",
            _ => return Err("invalid_request"),
        }
    };
    let country = if search {
        filter_value(v, "country", &["nl", "be"])?
    } else {
        ""
    };
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let mut items = Vec::new();
    // Use only first-party archive cards. The global /search also returns
    // member pages and submitted albums, outside this source's scope.
    if selected != "galleries" {
        items.extend(list(Collection::Conventions, &q, country)?);
    }
    if selected != "conventions" {
        items.extend(list(Collection::Galleries, &q, country)?);
    }
    browse_page(v, items, 8)
}

fn work_identity(v: &Value) -> Result<(Collection, &str)> {
    let raw = args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .ok_or("invalid_request")?;
    split_work(raw)
}

fn split_work(raw: &str) -> Result<(Collection, &str)> {
    let (route, id) = raw.split_once(':').ok_or("invalid_request")?;
    let ty = match route {
        "cosplay" => Collection::Conventions,
        "gallery" => Collection::Galleries,
        _ => return Err("invalid_request"),
    };
    Ok((ty, slug(id).ok_or("invalid_request")?))
}

fn document(ty: Collection, id: &str, page: usize) -> Result<Node> {
    let url = detail_url(ty, id, page);
    let doc = Node::parse(&http(&url)?)?;
    if doc.one("[data-lightbox] a.tile[data-full]").is_none() {
        return Err("chapter_unavailable");
    }
    Ok(doc)
}

fn title(doc: &Node) -> Result<String> {
    doc.require("h1.page-title")?.text()
}

fn details(v: &Value) -> Result<Value> {
    let (ty, id) = work_identity(v)?;
    let doc = document(ty, id, 1)?;
    let cover = picture(&attr(&doc, "meta[property='og:image']", "content"));
    let title = title(&doc)?;
    let mut row = item(
        &format!("{WORK}{}:{id}", ty.route()),
        &title,
        cover.as_ref().map_or("", Url::as_str),
    );
    row["status"] = json!("completed");
    row["url"] = json!(detail_url(ty, id, 1));
    let description = attr(&doc, "meta[name='description']", "content");
    if !description.is_empty() {
        row["description"] = json!(description);
    }
    if matches!(ty, Collection::Conventions) {
        row["authors"] = json!(["NoZLan"]);
    }
    Ok(row)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let (ty, id) = work_identity(v)?;
    let doc = document(ty, id, 1)?;
    let name = title(&doc)?;
    let mut last = 1;
    for link in doc.all(".pager a[href]")? {
        let href = link.attr("href")?;
        let Some(suffix) = href.strip_prefix(&format!("/{}/{id}/", ty.route())) else {
            continue;
        };
        if let Some(n) = positive(suffix)
            .and_then(|n| usize::try_from(n).ok())
            .filter(|n| *n <= 128)
        {
            last = last.max(n);
        }
    }
    let first_count = doc.all("[data-lightbox] a.tile[data-full]")?.len();
    Ok((1..=last)
        .map(|i| C {
            id: format!("{CHAPTER}{}:{id}:{i}", ty.route()),
            title: if last == 1 {
                name.clone()
            } else {
                format!("{name} · {i}/{last}")
            },
            url: detail_url(ty, id, i),
            order: i - 1,
            count: (i == 1).then_some(first_count),
        })
        .collect())
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let raw = chapter.strip_prefix(CHAPTER).ok_or("invalid_request")?;
    let (work, index) = raw.rsplit_once(':').ok_or("invalid_request")?;
    let (ty, id) = split_work(work)?;
    let page = positive(index)
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| *n <= 128)
        .ok_or("invalid_request")?;
    let doc = document(ty, id, page)?;
    // Later pages must identify themselves so a redirect/clamp cannot duplicate
    // an earlier set of photos under a different chapter ID.
    let active = text(&doc, ".pager [aria-current='page']");
    if page > 1 && active != page.to_string() {
        return Err("chapter_unavailable");
    }
    let mut seen = BTreeSet::new();
    Ok(doc
        .all("[data-lightbox] a.tile[data-full]")?
        .into_iter()
        .filter_map(|tile| {
            let href = tile.attr("href").ok()?;
            let key = href.strip_prefix("/photo/").and_then(positive)?;
            let img = picture(&tile.attr("data-full").ok()?)?;
            seen.insert(img.to_string()).then_some((key, img))
        })
        .enumerate()
        .map(|(i, (key, u))| page_value(chapter, &key.to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
