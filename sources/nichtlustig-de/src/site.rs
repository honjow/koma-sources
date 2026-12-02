const LISTINGS: &[&str] = &["archive"];
const ARCHIVE: &str = "https://joscha.com/get_cartoons_list.php";
const MEDIA: &str = "https://joscha.com/data/media/cartoons";
const PAGE_SIZE: usize = 24;

// The publisher has no archive-wide age rating. Exclude the known boundary families
// before exposing any card or resolving a direct ID. The remaining dark humor is suggestive.
const BOUNDARY_TAGS: &[&str] = &[
    "beischlaf",
    "brust",
    "brüste",
    "erotik",
    "fetisch",
    "halbnackt",
    "hinricht",
    "nackt",
    "nackig",
    "nackich",
    "nackedei",
    "penis",
    "porno",
    "pervers",
    "sex",
    "selbstmord",
    "strippoker",
    "strippen",
    "suizid",
    "vergewaltig",
    "vagina",
];

struct Cartoon {
    id: String,
    title: String,
    image: String,
    tags: String,
}

fn valid_id(id: &str) -> bool {
    id.len() == 6 && id.bytes().all(|b| b.is_ascii_digit())
}

fn archive() -> Result<Vec<Cartoon>> {
    let value: Value =
        serde_json::from_str(&port_support::get(ARCHIVE)?).map_err(|_| "parse_error")?;
    let rows = value
        .as_array()
        .filter(|rows| !rows.is_empty())
        .ok_or("parse_error")?;
    let mut seen = BTreeSet::new();
    Ok(rows
        .iter()
        .filter_map(|row| {
            let id = row["slug"].as_str().filter(|id| valid_id(id))?;
            let title = row["title"].as_str()?.trim();
            let image = row["image"].as_str()?;
            let stem = image.strip_suffix(".png")?;
            if title.is_empty() || stem.len() != 32 || !stem.bytes().all(|b| b.is_ascii_hexdigit())
            {
                return None;
            }
            let tags = row["tags"].as_str()?.trim().to_lowercase();
            let title_words = title.to_lowercase();
            let restricted = tags
                .split_whitespace()
                .chain(title_words.split(|c: char| !c.is_alphanumeric()))
                .any(|word| BOUNDARY_TAGS.iter().any(|s| word.contains(s)));
            if restricted || !seen.insert(id) {
                return None;
            }
            Some(Cartoon {
                id: id.into(),
                title: title.into(),
                image: image.into(),
                tags,
            })
        })
        .collect())
}

fn permalink(id: &str) -> String {
    format!("{BASE}/nichtlustig/{id}/")
}

fn cartoon_card(cartoon: &Cartoon) -> Value {
    let cover = format!("{MEDIA}/thumbs/{}", cartoon.image);
    let mut value = card(
        &cartoon.id,
        &cartoon.title,
        Some(&cover),
        &permalink(&cartoon.id),
    );
    value["authors"] = json!(["Joscha Sauer"]);
    value["status"] = json!("completed");
    value
}

fn browse(v: &Value, search: bool) -> Result<Value> {
    let page = cursor(v)?;
    let q = if search {
        let q = query(v)?.to_lowercase();
        if q.is_empty() {
            return Ok(port_support::items(vec![], None));
        }
        q
    } else {
        if arg(v, "listingId")? != "archive" {
            return Err("invalid_request");
        }
        String::new()
    };
    let tag = format!(" {q} ");
    let start = (page - 1) * PAGE_SIZE;
    let mut cards: Vec<_> = archive()?
        .iter()
        .filter(|s| {
            !search || s.title.to_lowercase().contains(&q) || format!(" {} ", s.tags).contains(&tag)
        })
        .skip(start)
        .take(PAGE_SIZE + 1)
        .map(cartoon_card)
        .collect();
    let next = (cards.len() > PAGE_SIZE).then_some(page + 1);
    cards.truncate(PAGE_SIZE);
    Ok(port_support::items(cards, next))
}

fn read_cartoon(id: &str) -> Result<(Cartoon, Url)> {
    if !valid_id(id) {
        return Err("invalid_request");
    }
    let cartoon = archive()?
        .into_iter()
        .find(|c| c.id == id)
        .ok_or("not_found")?;
    let doc = Node::parse(&port_support::get(&permalink(id))?)?;
    let title = doc.require("title")?.text()?;
    if title.strip_prefix("NICHTLUSTIG-Cartoon: ").map(str::trim) != Some(&cartoon.title) {
        return Err("parse_error");
    }
    let image = doc.one("img.current").ok_or("chapter_unavailable")?;
    let url = site_url(&image.attr("src")?)?;
    if url.as_str() != format!("{MEDIA}/{}", cartoon.image) {
        return Err("chapter_unavailable");
    }
    Ok((cartoon, url))
}

fn details(v: &Value) -> Result<Value> {
    let (cartoon, _) = read_cartoon(arg(v, "mangaId")?)?;
    Ok(cartoon_card(&cartoon))
}

fn episodes(id: &str) -> Result<Vec<Episode>> {
    let (cartoon, _) = read_cartoon(id)?;
    Ok(vec![Episode {
        id: format!("strip:{id}"),
        title: cartoon.title,
        url: permalink(id),
        number: Some(1),
        pages: Some(1),
        published: None,
    }])
}

fn pages(v: &Value) -> Result<Value> {
    let chapter = arg(v, "chapterId")?;
    let id = chapter.strip_prefix("strip:").ok_or("invalid_request")?;
    let (_, url) = read_cartoon(id)?;
    Ok(json!({"chapterId":chapter, "pages":[port_support::page(0, chapter, url)]}))
}
