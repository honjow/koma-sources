pub(crate) const FRENCH_ROUTE: &str = "https://humormecomic.com/fr/comic/";

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Slot {
    pub(crate) volume: usize,
    pub(crate) chapter: usize,
    // Volume cover, recap, chapter cover, main pages, bonus.
    kind: u8,
    page: usize,
}

#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) fn slot(link: &str, slug: &str) -> Option<Slot> {
    if link.strip_prefix(FRENCH_ROUTE)?.strip_suffix('/')? != slug {
        return None;
    }
    if let Some(number) = slug
        .strip_prefix("volume-")
        .and_then(|slug| slug.strip_suffix("-couverture"))
    {
        let volume = number.parse::<usize>().ok().filter(|n| *n > 0)?;
        return Some(Slot {
            volume,
            chapter: 0,
            kind: 0,
            page: 0,
        });
    }
    if slug == "precedemment-dans-hm" {
        return Some(Slot {
            volume: 4,
            chapter: 0,
            kind: 1,
            page: 0,
        });
    }
    // The original chapter 14 page 3 has this misspelling in its public URL.
    // Its stable WordPress post ID and canonical URL remain usable.
    let entry = if slug == "chaptitre-14-p03" {
        "14-p03"
    } else {
        slug.strip_prefix("chapitre-")?
    };
    let (chapter, part) = entry.split_once('-')?;
    let chapter = chapter.parse::<usize>().ok().filter(|n| *n > 0)?;
    // Volume boundaries follow the four volumes in the author's archive.
    let volume = match chapter {
        1..=9 => 1,
        10..=16 => 2,
        17..=21 => 3,
        _ => 4,
    };
    let (kind, page) = match part {
        "couverture" | "couv" => (2, 0),
        "bonus" => (4, 0),
        _ if part.starts_with("bonus-") => (4, part[6..].parse().ok()?),
        _ => (3, part.strip_prefix('p')?.parse().ok()?),
    };
    Some(Slot {
        volume,
        chapter,
        kind,
        page,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repairs_known_slug_and_orders_across_volumes_without_admitting_news() {
        let key = |slug| slot(&alloc::format!("{FRENCH_ROUTE}{slug}/"), slug);
        let reading = [
            "chapitre-9-p08",
            "volume-2-couverture",
            "chapitre-10-couverture",
            "chapitre-10-p2",
            "chapitre-10-p10",
            "chapitre-10-bonus",
            "chapitre-14-p02",
            "chaptitre-14-p03",
            "chapitre-14-p04",
            "chapitre-21-p20",
            "volume-4-couverture",
            "precedemment-dans-hm",
            "chapitre-22-couv",
            "chapitre-23-couverture",
            "chapitre-23-p01",
        ];
        assert!(reading
            .windows(2)
            .all(|pair| key(pair[0]).unwrap() < key(pair[1]).unwrap()));
        assert_eq!(key("je-fais-une-petite-pause-_"), None);
        assert_eq!(
            slot(
                "https://humormecomic.com/comic/chapitre-23-p01/",
                "chapitre-23-p01"
            ),
            None
        );
    }
}
