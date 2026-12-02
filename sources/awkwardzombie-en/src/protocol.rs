const LISTINGS: &[&str] = &["archive", "games"];
const SITE: &[&str] = &["www.awkwardzombie.com"];
const COVER: &str = "https://hiveworkscomics.com/frontboxes/hubbox_AWKWARD%20ZOMBIE.png";
const AUTHOR: &str = "Katie Tiedrich";
const PAGE_SIZE: usize = 24;

struct Strip {
    slug: String,
    title: String,
    game: Option<(u64, String)>,
    number: Option<usize>,
    date: Option<String>,
}

fn archive() -> Result<Vec<Strip>> {
    let doc = Node::parse(&get(&format!("{BASE}/comic/archive/"), false)?)?;
    let rows = doc.all(".archive-line")?;
    if rows.is_empty() {
        return Err("parse_error");
    }
    let mut seen = BTreeSet::new();
    let mut out = vec![];
    for row in rows {
        let link = row.require(".archive-title a")?;
        let url = https(&link.attr("href")?, SITE)?;
        let Some(name) = url.path().strip_prefix("/comic/") else {
            continue;
        };
        let Ok(name) = slug(name) else { continue };
        if !seen.insert(name.to_string()) {
            continue;
        }
        let game = row.one(".archive-game a").and_then(|a| {
            let href = a.attr("href").ok()?;
            let url = https(&href, SITE).ok()?;
            let id = number(url.path().strip_prefix("/comic/archive/")?).ok()?;
            Some((id, a.text().ok()?))
        });
        let stamp = row.require(".archive-date")?.text()?;
        let (number, date) = stamp.split_once(',').unwrap_or((stamp.as_str(), ""));
        out.push(Strip {
            slug: name.to_string(),
            title: link.text()?,
            game,
            number: number.trim().trim_start_matches('#').parse().ok(),
            date: iso_date(date.trim()),
        });
    }
    Ok(out)
}

fn iso_date(raw: &str) -> Option<String> {
    let mut fields = raw.split('-');
    let month: u8 = fields.next()?.parse().ok()?;
    let day: u8 = fields.next()?.parse().ok()?;
    let year: u16 = fields.next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || fields.next().is_some() {
        return None;
    }
    let year = match year {
        0..=69 => 2000 + year,
        70..=99 => 1900 + year,
        _ => year,
    };
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

fn strip_card(s: &Strip) -> Value {
    let mut value = card(&format!("az:{}", s.slug), &s.title, Some(COVER));
    value["authors"] = json!([AUTHOR]);
    value["status"] = json!("completed");
    value["links"] = json!([{"kind":"source","url":format!("{BASE}/comic/{}",s.slug)}]);
    if let Some((_, game)) = &s.game {
        value["subtitle"] = json!(game);
        value["tags"] = json!([game]);
    }
    value
}

fn game_card(id: u64, title: &str) -> Value {
    let mut value = card(&format!("az-game:{id}"), title, Some(COVER));
    value["authors"] = json!([AUTHOR]);
    value["links"] = json!([{"kind":"source","url":format!("{BASE}/comic/archive/{id}")}]);
    value
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = cursor(v)?;
    let listing = if search {
        "search"
    } else {
        arg(v, "listingId")?
    };
    if !matches!(listing, "archive" | "games" | "search") || (!search && listing == "search") {
        return Err("invalid_request");
    }
    let q = if search {
        query(v)?.to_lowercase()
    } else {
        String::new()
    };
    if search && q.is_empty() {
        return Ok(port_support::items(vec![], None));
    }
    let archive = archive()?;
    let mut cards = vec![];
    if listing != "archive" {
        let mut games = BTreeMap::new();
        for s in &archive {
            if let Some((id, name)) = &s.game {
                if name.to_lowercase().contains(&q) {
                    games.entry(*id).or_insert(name.as_str());
                }
            }
        }
        let mut games: Vec<_> = games.into_iter().collect();
        games.sort_by(|a, b| {
            a.1.to_lowercase()
                .cmp(&b.1.to_lowercase())
                .then(a.0.cmp(&b.0))
        });
        cards.extend(games.into_iter().map(|(id, name)| game_card(id, name)));
    }
    if listing != "games" {
        cards.extend(
            archive
                .iter()
                .filter(|s| {
                    s.title.to_lowercase().contains(&q)
                        || s.game
                            .as_ref()
                            .is_some_and(|(_, name)| name.to_lowercase().contains(&q))
                })
                .map(strip_card),
        );
    }
    let start = (page - 1) * PAGE_SIZE;
    let next = (start + PAGE_SIZE < cards.len()).then_some(page + 1);
    Ok(port_support::items(
        cards.into_iter().skip(start).take(PAGE_SIZE).collect(),
        next,
    ))
}

fn selected<'a>(strips: &'a [Strip], id: &str) -> Result<Vec<&'a Strip>> {
    if let Some(game) = id.strip_prefix("az-game:") {
        let game = number(game)?;
        let matches: Vec<_> = strips
            .iter()
            .filter(|s| s.game.as_ref().is_some_and(|(id, _)| *id == game))
            .collect();
        return if matches.is_empty() {
            Err("not_found")
        } else {
            Ok(matches)
        };
    }
    let name = slug(id.strip_prefix("az:").ok_or("invalid_request")?)?;
    Ok(vec![strips
        .iter()
        .find(|s| s.slug == name)
        .ok_or("not_found")?])
}

fn details(v: &Value) -> Result<Value> {
    let id = arg(v, "mangaId")?;
    let strips = archive()?;
    let matches = selected(&strips, id)?;
    if let Some(game) = id.strip_prefix("az-game:") {
        return Ok(game_card(
            number(game)?,
            matches[0].game.as_ref().ok_or("parse_error")?.1.as_str(),
        ));
    }
    Ok(strip_card(matches[0]))
}

fn episodes(id: &str) -> Result<Vec<Episode>> {
    let strips = archive()?;
    let selected = selected(&strips, id)?;
    Ok(selected
        .into_iter()
        .rev()
        .map(|s| Episode {
            id: format!("az-ch:{}", s.slug),
            title: s.title.clone(),
            url: format!("{BASE}/comic/{}", s.slug),
            number: s.number,
            pages: None,
            published: s.date.clone(),
        })
        .collect())
}

fn body_image(raw: &str) -> Result<Url> {
    let url = https(raw, SITE)?;
    if url.fragment().is_some()
        || !url.path().starts_with("/comics/")
        || !matches!(
            url.path()
                .rsplit('.')
                .next()
                .map(str::to_ascii_lowercase)
                .as_deref(),
            Some("png" | "jpg" | "jpeg" | "gif" | "webp")
        )
    {
        return Err("invalid_request");
    }
    Ok(url)
}

fn pages(v: &Value) -> Result<Value> {
    let id = arg(v, "chapterId")?;
    let name = slug(id.strip_prefix("az-ch:").ok_or("invalid_request")?)?;
    let archive = archive()?;
    selected(&archive, &format!("az:{name}"))?;
    let doc = Node::parse(&get(&format!("{BASE}/comic/{name}"), false)?)?;
    let mut pages = vec![];
    for image in doc.all("#cc-comicbody img")? {
        let raw = image.attr("src")?;
        let url = body_image(&raw)?;
        pages.push(port_support::page(pages.len(), id, url));
    }
    if pages.is_empty() {
        return Err("chapter_unavailable");
    }
    Ok(json!({"chapterId":id,"pages":pages}))
}

fn resolve(v: &Value, _: &[u8]) -> Result<Value> {
    let url = arg(v, "url")?;
    let page = arg(v, "pageId")?;
    if url == COVER && (page.starts_with("az:") || page.starts_with("az-game:")) {
        return Ok(json!({"url":COVER,"headers":image_headers()}));
    }
    if !page.starts_with("az-ch:") {
        return Err("invalid_request");
    }
    Ok(json!({"url":body_image(url)?.as_str(),"headers":image_headers()}))
}
