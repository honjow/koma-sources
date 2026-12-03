use alloc::{format, string::String};
use core::ops::RangeInclusive;

const DIRECTORY: &str = "/syoyu/comic/viewer/";

fn positive_number(id: &str) -> Option<usize> {
    let number = id.parse::<usize>().ok()?;
    (number != 0 && !id.starts_with(['0', '+'])).then_some(number)
}

pub fn episode_key(path: &str) -> Option<&str> {
    let path = path.strip_prefix(DIRECTORY)?;
    if let Some(key) = path
        .strip_prefix("other/")
        .and_then(|path| path.strip_suffix(".html"))
    {
        positive_number(key.strip_prefix("ex")?)?;
        return Some(key);
    }
    let (key, filename) = path.split_once('/')?;
    positive_number(key)?;
    matches!(filename, "" | "index.html").then_some(key)
}

pub fn viewer_path(key: &str) -> Option<String> {
    if let Some(extra) = key.strip_prefix("ex") {
        positive_number(extra)?;
        return Some(format!("{DIRECTORY}other/{key}.html"));
    }
    positive_number(key)?;
    Some(format!("{DIRECTORY}{key}/"))
}

pub fn page_range(script: &str, expected_act: &str) -> Option<RangeInclusive<usize>> {
    let get = |name| {
        let mut values = script.split(';').filter_map(|statement| {
            let (variable, value) = statement.trim().strip_prefix("var ")?.split_once('=')?;
            (variable.trim() == name).then(|| value.trim())
        });
        let value = values.next()?;
        values.next().is_none().then_some(value)
    };
    let raw = get("act")?;
    let act = match raw.as_bytes().first()? {
        b'"' => raw.strip_prefix('"')?.strip_suffix('"')?,
        b'\'' => raw.strip_prefix('\'')?.strip_suffix('\'')?,
        _ => raw,
    };
    let first: usize = get("startP")?.parse().ok()?;
    let last: usize = get("MAXpage")?.parse().ok()?;
    (act == expected_act && first <= last && last <= 999).then_some(first..=last)
}

pub fn image_name(key: &str, number: usize) -> String {
    format!("{key}_{number:03}.jpg")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extra_keeps_zero_and_inclusive_last_page() {
        let script =
            r#"var act = "ex4"; var MAXpage = 5; var updata = 0; var Tmode = 0; var startP = 0;"#;
        let pages = page_range(script, "ex4").unwrap();
        assert_eq!(pages.clone().count(), 6);
        assert_eq!(image_name("ex4", *pages.start()), "ex4_000.jpg");
        assert_eq!(image_name("ex4", *pages.end()), "ex4_005.jpg");
        assert_eq!(episode_key(&viewer_path("ex4").unwrap()), Some("ex4"));
        assert!(page_range(script, "ex3").is_none());
    }

    #[test]
    fn main_viewer_matches_both_site_locators_and_requires_all_variables() {
        let script = "var act = 1; var MAXpage = 50; var startP = 1;";
        assert_eq!(page_range(script, "1"), Some(1..=50));
        assert!(page_range("var act = 1; var MAXpage = 50;", "1").is_none());
        assert!(page_range("var act = 1; var MAXpage = 50; var startP = 51;", "1").is_none());
        assert_eq!(episode_key("/syoyu/comic/viewer/1/index.html"), Some("1"));
        assert_eq!(episode_key(&viewer_path("1").unwrap()), Some("1"));
        assert!(viewer_path("ex4/../../").is_none());
    }
}
