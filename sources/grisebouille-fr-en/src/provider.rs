use alloc::{format, string::String};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};
use url::Url;

pub const SITE: &str = "https://grisebouille.net/";
pub const AUTHOR: &str = "Gee";

// These are the author's series slugs and corresponding episode-* classes.
// The other index groups contain prose, art, podcasts, and site announcements.
pub const SERIES: &[(&str, &str)] = &[
    ("tu-sais-quoi", "tsq"),
    ("cases-noisette", "cn"),
    ("chez-les-grecs", "clg"),
    ("la-fourche", "lf"),
    ("depeches-melba", "dm"),
    ("comic-trip", "ct"),
    ("la-chaine-meteore", "lcm"),
    ("superflu", "sf"),
    ("grease-boy-bullshitgraphic-universe", "gbbu"),
    ("en/did-you-know", "dyk"),
    ("en/frying-panels", "fp"),
    ("en/comic-trip-en", "ct"),
    ("en/the-meteor-system", "tms"),
    ("en/superfluous", "sf"),
    ("en/floss-news", "fl"),
];

// Confirmed against the full French and English archive. These posts share
// a comic's episode class, but their bodies are announcements, making-of
// articles, or standalone illustrations. The two series intros are also
// skipped in series chapter lists, as before.
const ARCHIVE_NON_COMIC_POSTS: &[&str] = &[
    "aquarelle-et-video",
    "des-aquarelles-superflues",
    "intermede-superficiel-attacks",
    "intermede-the-fuchsia-knight",
    "le-bingo-du-troll",
    "making-of-action",
    "making-of-du-caractere-aux-personnages",
    "making-of-ecrire-un-jeu-denigmes",
    "making-of-les-bases-dun-jeu-multiplateforme",
    "making-of-les-escaliers",
    "making-of-les-themes-musicaux",
    "making-of-lhistoire-dune-bd-libre-et-open-source",
    "making-of-localisation-deplacements",
    "making-of-modelisation-des-decors",
    "making-of-porter-un-jeu-sdl-sur-android-1-2",
    "mon-premier-dessin-anime",
    "superflu-a-poil",
    "superflu-et-superflute",
    "superflu-pixelise",
    "superflu-rejoint-lecurie-marvel",
    "superflu-riteurnz",
    "superflu-riteurnz-bande-annonce",
    "superflu-riteurnz-demo-jouable",
    "superflu-riteurnz-j-10",
    "superflu-riteurnz-libere",
    "superflu-sur-game-boy",
    "superflu-une-saison-2-dont-vous-serez-lheroine",
    "votez-superflu-2017",
];

pub fn series_intro(path: &str) -> bool {
    matches!(
        path.trim_matches('/'),
        "la-chaine-meteore" | "superflu-saison-1"
    )
}

pub fn series_key(path: &str) -> Option<String> {
    let path = path.trim_matches('/');
    let key = if let Some(english) = path.strip_prefix("en/serie/") {
        format!("en/{english}")
    } else {
        path.strip_prefix("serie/")?.into()
    };
    SERIES.iter().any(|(slug, _)| *slug == key).then_some(key)
}

pub fn archive_cover(url: &Url, classes: &str) -> Option<Url> {
    let path = url.path();
    if series_intro(path) || ARCHIVE_NON_COMIC_POSTS.contains(&path.trim_matches('/')) {
        return None;
    }
    let edition = language(path);
    let (key, _) = classes
        .split_whitespace()
        .filter_map(|class| class.strip_prefix("episode-"))
        .find_map(|code| {
            SERIES
                .iter()
                .find(|(key, group)| *group == code && language(key) == edition)
        })?;
    // Both official series indexes use logo-<series slug>.png in this shared
    // directory. English logos use the English slug without its locale prefix.
    let slug = key.strip_prefix("en/").unwrap_or(key);
    artwork(&format!("/content/img/logo-{slug}.png"))
}

pub fn language(path: &str) -> &'static str {
    if path.trim_start_matches('/').starts_with("en/") {
        "en"
    } else {
        "fr"
    }
}

pub fn fold(value: &str) -> String {
    let mut normalized = String::new();
    for c in value
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
    {
        match c {
            'œ' => normalized.push_str("oe"),
            'æ' => normalized.push_str("ae"),
            c if c.is_alphanumeric() => normalized.push(c),
            _ => normalized.push(' '),
        }
    }
    let mut words = normalized.split_whitespace();
    let mut result = String::from(words.next().unwrap_or_default());
    for word in words {
        result.push(' ');
        result.push_str(word);
    }
    result
}

pub fn site_url(raw: &str) -> Option<Url> {
    let mut url = Url::parse(SITE).ok()?.join(raw).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str() != Some("grisebouille.net")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return None;
    }
    url.set_scheme("https").ok()?;
    url.set_fragment(None);
    Some(url)
}

pub fn slug(path: &str) -> bool {
    let path = path.strip_prefix("en/").unwrap_or(path);
    !path.is_empty()
        && path
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

pub fn article(raw: &str) -> Option<Url> {
    let url = site_url(raw)?;
    (url.query().is_none() && slug(url.path().trim_matches('/'))).then_some(url)
}

pub fn artwork(raw: &str) -> Option<Url> {
    let url = site_url(raw)?;
    let path = url.path().to_ascii_lowercase();
    [".png", ".jpg", ".jpeg", ".webp", ".gif"]
        .iter()
        .any(|ext| path.ends_with(ext))
        .then_some(url)
}

pub fn legacy_episode(path: &str) -> bool {
    let path = path.trim_matches('/');
    // This early Comic trip strip predates the site's .BD wrapper.
    if path == "when-its-ready" {
        return true;
    }
    let segment = path.strip_prefix("en/").unwrap_or(path);
    let b = segment.as_bytes();
    matches!(b, [b's', a, b, b'e', c, d] if [a,b,c,d].iter().all(|digit| digit.is_ascii_digit()))
}

pub fn episode_image(page: &Url, raw: &str) -> Option<Url> {
    let joined = page.join(raw).ok()?;
    let url = artwork(joined.as_str())?;
    let path = page.path().trim_end_matches('/');
    // This Comic trip strip keeps its original panel in the shared image
    // directory. Admit only the verified file for this article.
    if path == "/anti-adblock" && url.path() == "/content/img/safe_ct_015.png" {
        return Some(url);
    }
    url.path().strip_prefix(path)?.strip_prefix('/')?;
    Some(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_matches_composed_accent_decomposed_accent_and_ligatures() {
        assert!(fold("L’énigme de la porte").contains(&fold("ENIGME de la porte")));
        assert_eq!(fold("Été d’un vœu"), fold("E\u{301}te d'un VOEU"));
    }

    #[test]
    fn comic_file_stays_under_its_episode_and_preserves_translation() {
        let page = article("/en/the-door-puzzle").unwrap();
        assert!(episode_image(
            &page,
            "https://grisebouille.net/en/the-door-puzzle/fp_017_01.png"
        )
        .is_some());
        assert!(episode_image(&page, "/content/img/logo-cases-noisette.png").is_none());
        assert!(episode_image(&page, "/en/the-door-puzzle-copy/fp_017_01.png").is_none());
        assert!(legacy_episode("/en/s01e01/"));
        assert!(legacy_episode("/when-its-ready/"));
        assert!(!legacy_episode("/superflu-saison-1/"));
        let panel = "/content/img/safe_ct_015.png";
        assert!(episode_image(&article("/anti-adblock").unwrap(), panel).is_some());
        assert!(episode_image(&page, panel).is_none());
    }

    #[test]
    fn archive_excludes_non_comic_posts_in_comic_groups() {
        for (path, class) in [
            ("/la-chaine-meteore/", "episode-lcm"),
            ("/superflu-saison-1", "episode-sf"),
            ("/superflu-riteurnz-bande-annonce", "episode-sf"),
            ("/making-of-localisation-deplacements", "episode-sf"),
        ] {
            assert!(archive_cover(&article(path).unwrap(), class).is_none());
        }
        let news = article("/en/welcome-to-grise-bouille").unwrap();
        assert!(archive_cover(&news, "purple-theme episode-wu").is_none());
    }

    #[test]
    fn archive_resolves_official_logos_in_the_episodes_edition() {
        assert_eq!(
            series_key("/en/serie/frying-panels/").as_deref(),
            Some("en/frying-panels")
        );
        let door = article("/en/the-door-puzzle").unwrap();
        assert_eq!(door.as_str(), "https://grisebouille.net/en/the-door-puzzle");
        assert!(archive_cover(&door, "episode-cn").is_none());
        for (path, classes, expected) in [
            (
                "/en/the-door-puzzle",
                "blue-theme episode-fp",
                "logo-frying-panels.png",
            ),
            (
                "/lenigme-de-la-porte",
                "blue-theme episode-cn",
                "logo-cases-noisette.png",
            ),
            (
                "/en/yes-we-canon",
                "orange-theme episode-ct",
                "logo-comic-trip-en.png",
            ),
            (
                "/when-its-ready",
                "orange-theme episode-ct",
                "logo-comic-trip.png",
            ),
        ] {
            let logo = archive_cover(&article(path).unwrap(), classes).unwrap();
            assert_eq!(logo.as_str(), format!("{SITE}content/img/{expected}"));
        }
    }
}
