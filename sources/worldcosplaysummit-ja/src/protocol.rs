const WORK: &str = "wcs:work:";
const CHAPTER: &str = "wcs:team:";
const ARCHIVE: &[(&str, &str)] = &[
    ("2018", "southafrica_ichiran.png"),
    ("2017", "icon_2017_puertorico_re.png"),
    ("2016", "re_icon_2016_india.png"),
];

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
    host == "archive.worldcosplaysummit.jp"
}

fn site_url(raw: &str) -> Option<Url> {
    let u = Url::parse(BASE).ok()?.join(raw).ok()?;
    let raw = if u.scheme() == "http" {
        u.as_str()
            .strip_prefix("http://")
            .map(|suffix| format!("https://{suffix}"))?
    } else {
        u.to_string()
    };
    let u = image_url(&raw).ok()?;
    (u.query().is_none() && u.fragment().is_none()).then_some(u)
}

fn picture(raw: &str) -> Option<Url> {
    let u = site_url(raw)?;
    (is_picture(&u)
        && ARCHIVE
            .iter()
            .any(|(year, _)| u.path().starts_with(&format!("/{year}/team/files/"))))
    .then_some(u)
}

fn year_cover(year: &str) -> Option<&'static str> {
    ARCHIVE
        .iter()
        .find(|(key, _)| *key == year)
        .map(|(_, cover)| *cover)
}

fn teams_url(year: &str) -> String {
    format!("{BASE}/{year}/team/")
}

fn row(year: &str, cover: &str) -> Value {
    let title = format!("世界コスプレサミット{year} 出場チーム");
    let mut row = item(
        &format!("{WORK}{year}"),
        &title,
        &format!("{BASE}/{year}/team/files/{cover}"),
    );
    row["url"] = json!(teams_url(year));
    row["status"] = json!("completed");
    row["authors"] = json!(["世界コスプレサミット"]);
    row
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let mut rows = ARCHIVE
        .iter()
        .map(|(year, cover)| row(year, cover))
        .collect::<Vec<_>>();
    if search {
        let q = search_term(v);
        rows.retain(|r| {
            r["title"].as_str().is_some_and(|t| t.contains(&q))
                || "world cosplay summit".contains(&q)
        });
        if filter_value(v, "order", &["oldest"])? == "oldest" {
            rows.reverse();
        }
    }
    browse_page(v, rows, 2)
}

fn work(v: &Value) -> Result<(&str, &'static str)> {
    let year = args_id(v, "mangaId")?
        .strip_prefix(WORK)
        .ok_or("invalid_request")?;
    Ok((year, year_cover(year).ok_or("not_found")?))
}

fn details(v: &Value) -> Result<Value> {
    let (year, cover) = work(v)?;
    Ok(row(year, cover))
}

fn team_slug(slug: &str) -> Option<&str> {
    let key = slug.strip_suffix(".html")?;
    (!key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')))
    .then_some(slug)
}

fn chapters(v: &Value) -> Result<Vec<C>> {
    let (year, _) = work(v)?;
    let doc = Node::parse(&http(&teams_url(year))?)?;
    let prefix = format!("/{year}/team/");
    let mut seen = BTreeSet::new();
    Ok(doc
        .all(".team a[href]")?
        .into_iter()
        .filter_map(|a| {
            let url = site_url(&a.attr("href").ok()?)?;
            let slug = team_slug(url.path().strip_prefix(&prefix)?)?.to_string();
            let name = text(&a, ".teamName");
            (!name.is_empty() && seen.insert(slug.clone())).then(|| (slug, name, url))
        })
        .enumerate()
        .map(|(i, (slug, title, url))| C {
            id: format!("{CHAPTER}{year}:{slug}"),
            title,
            url: url.to_string(),
            order: i,
            count: None,
        })
        .collect())
}

fn reader(chapter: &str) -> Result<Vec<Value>> {
    let (year, slug) = chapter
        .strip_prefix(CHAPTER)
        .and_then(|s| s.split_once(':'))
        .ok_or("invalid_request")?;
    let year = year_cover(year).map(|_| year).ok_or("invalid_request")?;
    let slug = team_slug(slug).ok_or("invalid_request")?;
    let doc = Node::parse(&http(&format!("{}{slug}", teams_url(year)))?)?;
    let prefix = format!("/{year}/team/files/");
    let mut seen = BTreeSet::new();
    let mut photos: Vec<_> = doc
        .all(".editArea img[src]")?
        .into_iter()
        .filter_map(|img| {
            let u = picture(&img.attr("src").ok()?)?;
            let name = u.path().strip_prefix(&prefix)?;
            // The 2016 profiles append the same illustrated “Coming Soon” card.
            let is_photo = name != "cs03.gif"
                && !["pin_", "icon_", "re_icon_", "banner_"]
                    .iter()
                    .any(|x| name.starts_with(x));
            (is_photo && seen.insert(u.to_string())).then_some(u)
        })
        .collect();
    if photos.is_empty() && year == "2016" {
        // These archived profiles have no larger photograph. Their public
        // team cards contain actual photos, unlike the detail placeholder.
        let filename = match slug {
            "br.html" => "icon_2016_brazil.png",
            "my.html" => "icon_2016_malaysia.png",
            "sg.html" => "icon_2016_singapore.png",
            _ => return Err("chapter_unavailable"),
        };
        photos.extend(picture(&format!("{BASE}{prefix}{filename}")));
    }
    Ok(photos
        .into_iter()
        .enumerate()
        .map(|(i, u)| page_value(chapter, &(i + 1).to_string(), i, u.as_str()))
        .collect())
}

fn image_request(v: &Value) -> Result<Value> {
    let u = picture(args_id(v, "url")?).ok_or("invalid_request")?;
    Ok(json!({"url":u.as_str(),"headers":image_headers()}))
}
