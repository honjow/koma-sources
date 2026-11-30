const ARCHIVE: &str = "https://socalcosplayphotog.com/featuredcosplayer/";
const WORK: &str = "socalcosplay:gallery:";
const CHAPTER: &str = "socalcosplay:album:";
const EXPO: &str = "anime-expo";
const PAGE_SIZE: usize = 6;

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
            &[("", "filter.default"), ("reverse", "filter.alt")],
        )?],
    ))
}

fn allowed_image_host(host: &str) -> bool {
    matches!(host, "socalcosplayphotog.com" | "photostakenbyjc.com")
}

fn photo(raw: &str) -> Option<Url> {
    let u = image_url(raw).ok()?;
    let path = u.path();
    let gallery_asset = match u.host_str()? {
        "socalcosplayphotog.com" => {
            !path.starts_with("/wp-content/uploads/cache/")
                && (path.starts_with("/wp-content/uploads/") || path.starts_with("/featured/"))
        }
        "photostakenbyjc.com" => path.starts_with("/plinks/1featcosplayers/"),
        _ => false,
    };
    (gallery_asset && u.fragment().is_none() && is_picture(&u)).then_some(u)
}

fn catalog_slug(path: &str) -> Option<&str> {
    // The public portfolio still links these old paths. Their WordPress
    // redirects and canonical post URLs were verified on the live site.
    key(match path.trim_end_matches('/') {
        "cosplaykiddo" => "cosplayqt_",
        "hamu_cotton" => "hamu-cotton",
        "neko.waifu_" => "nekowaifu_",
        slug => slug,
    })
}

fn key(s: &str) -> Option<&str> {
    (!s.is_empty()
        && s.len() < 120
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'-' | b'_')))
    .then_some(s)
}

fn canonical(slug: &str) -> String {
    format!("{BASE}/{slug}/")
}

fn work_id(v: &Value) -> Result<&str> {
    args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .and_then(key)
        .ok_or("invalid_request")
}

fn photos(doc: &Node, slug: &str) -> Result<Vec<Url>> {
    let mut seen = BTreeSet::new();
    let (selector, attribute) = if slug == EXPO {
        (".foogallery a.fg-thumb[href]", "href")
    } else {
        ("img[src]", "src")
    };
    Ok(doc
        .all(selector)?
        .into_iter()
        .filter_map(|n| photo(&n.attr(attribute).ok()?))
        .filter(|u| seen.insert(u.to_string()))
        .collect())
}

struct Gallery {
    title: String,
    summary: String,
    photos: Vec<Url>,
}

fn content_index(slugs: &[&str], collection: &str) -> Result<Value> {
    let mut u =
        Url::parse(&format!("{BASE}/wp-json/wp/v2/{collection}")).map_err(|_| "internal_error")?;
    u.query_pairs_mut()
        .append_pair("slug", &slugs.join(","))
        .append_pair("_fields", "slug,title,content,excerpt")
        .append_pair("per_page", &slugs.len().to_string());
    let value: Value = serde_json::from_str(&http(u.as_str())?).map_err(|_| "parse_error")?;
    if !value.is_array() {
        return Err("parse_error");
    }
    Ok(value)
}

fn as_gallery(page: &Value, slug: &str) -> Result<Gallery> {
    let raw_title = page["title"]["rendered"].as_str().ok_or("parse_error")?;
    let raw = page["content"]["rendered"].as_str().ok_or("parse_error")?;
    let content = Node::parse(raw)?;
    let title_doc = Node::parse(&format!("<span>{raw_title}</span>"))?;
    let title = text(&title_doc, "span");
    if title.is_empty() {
        return Err("parse_error");
    }
    Ok(Gallery {
        title,
        summary: text(&content, "p.wp-block-paragraph"),
        photos: photos(&content, slug)?,
    })
}

fn load(slug: &str) -> Result<Gallery> {
    let collection = if slug == EXPO { "pages" } else { "posts" };
    let response = content_index(&[slug], collection)?;
    let page = response
        .as_array()
        .and_then(|a| a.iter().find(|x| x["slug"] == slug))
        .ok_or("not_found")?;
    as_gallery(page, slug)
}

fn row(slug: &str, title: &str, cover: &Url, summary: &str) -> Value {
    let mut m = item(&format!("{WORK}{slug}"), title, cover.as_str());
    m["url"] = json!(canonical(slug));
    m["authors"] = json!(["JC"]);
    m["description"] = json!(summary);
    m["status"] = json!("completed");
    m["tags"] = json!(["Cosplay", "Photography"]);
    m
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let q = if search {
        search_term(v)
    } else {
        String::new()
    };
    let reverse = search && filter_value(v, "order", &["reverse"])? == "reverse";
    let doc = Node::parse(&http(ARCHIVE)?)?;
    let mut seen = BTreeSet::new();
    let mut catalog = vec![(EXPO.to_string(), String::from("Anime Expo"))];
    seen.insert(EXPO.to_string());
    for a in doc.all(".entry-content li a[href]")? {
        let href = a.attr("href")?;
        let Some(slug) = href
            .strip_prefix(&format!("{BASE}/"))
            .and_then(catalog_slug)
        else {
            continue;
        };
        let title = a.text()?;
        if !title.is_empty() && seen.insert(slug.to_string()) {
            catalog.push((slug.to_string(), title));
        }
    }
    catalog.retain(|(slug, title)| slug.contains(&q) || title.to_lowercase().contains(&q));
    if reverse {
        catalog.reverse();
    }
    let begin = (pg(v)? - 1) * PAGE_SIZE;
    let mut rows = Vec::new();
    // Advance by the real index positions, even if a WordPress profile
    // was removed or has no locally hosted photo.
    for start in (begin..catalog.len()).step_by(PAGE_SIZE).take(3) {
        let end = (start + PAGE_SIZE).min(catalog.len());
        let slice = &catalog[start..end];
        let slugs: Vec<_> = slice
            .iter()
            .filter(|(slug, _)| slug != EXPO)
            .map(|(slug, _)| slug.as_str())
            .collect();
        let mut values = if slugs.is_empty() {
            Vec::new()
        } else {
            content_index(&slugs, "posts")?
                .as_array()
                .ok_or("parse_error")?
                .clone()
        };
        if slice.iter().any(|(slug, _)| slug == EXPO) {
            values.extend(
                content_index(&[EXPO], "pages")?
                    .as_array()
                    .ok_or("parse_error")?
                    .iter()
                    .cloned(),
            );
        }
        for (slug, title) in slice {
            let Some(page) = values.iter().find(|p| p["slug"] == slug.as_str()) else {
                continue;
            };
            if page["content"]["protected"] == true {
                continue;
            }
            let gallery = as_gallery(page, slug)?;
            if let Some(cover) = gallery.photos.first() {
                rows.push(row(slug, title, cover, &gallery.summary));
            }
        }
        if !rows.is_empty() || end == catalog.len() {
            return Ok(list_out(
                rows,
                (end < catalog.len()).then_some(start / PAGE_SIZE + 2),
            ));
        }
    }
    Ok(list_out(rows, None))
}

fn details(v: &Value) -> Result<Value> {
    let slug = work_id(v)?;
    let g = load(slug)?;
    let first = g.photos.first().ok_or("chapter_unavailable")?;
    Ok(row(slug, &g.title, first, &g.summary))
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let slug = work_id(v)?;
    let g = load(slug)?;
    if g.photos.is_empty() {
        return Err("chapter_unavailable");
    }
    Ok(vec![C {
        id: format!("{CHAPTER}{slug}"),
        title: g.title,
        url: canonical(slug),
        order: 0,
        count: Some(g.photos.len()),
    }])
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let slug = chapter
        .strip_prefix(CHAPTER)
        .and_then(key)
        .ok_or("invalid_request")?;
    Ok(load(slug)?
        .photos
        .iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &(i + 1).to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = photo(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
