use alloc::{format, string::String};
use url::Url;

pub const SITE: &str = "https://amphibian.com/";
pub const AUTHOR: &str = "Casey Leonard";
pub const LANG: &str = "en";
pub const SERIES: &str = "manga:amphibian";

pub fn site_url(path: &str) -> Option<Url> {
    let url = Url::parse(SITE).ok()?.join(path).ok()?;
    (url.scheme() == "https"
        && url.host_str() == Some("amphibian.com")
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none())
    .then_some(url)
}

pub fn number(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    text.parse::<u32>().ok().filter(|id| *id != 0)
}

pub fn archive_number(href: &str) -> Option<u32> {
    number(href.strip_prefix('/')?)
}

pub fn artwork(raw: &str) -> Option<Url> {
    let url = site_url(raw)?;
    if url.query().is_some() || url.fragment().is_some() {
        return None;
    }
    archive_number(url.path().strip_prefix("/pins")?)?;
    Some(url)
}

pub fn official_pin(share: &str, id: u32) -> Option<Url> {
    let share = Url::parse(SITE).ok()?.join(share).ok()?;
    if share.host_str()? != "www.pinterest.com" || share.path() != "/pin/create/button/" {
        return None;
    }
    let media = share.query_pairs().find(|(key, _)| key == "media")?.1;
    let published = Url::parse(&media).ok()?;
    if !matches!(published.scheme(), "https" | "http")
        || published.host_str()? != "amphibian.com"
        || published.query().is_some()
        || published.fragment().is_some()
        || archive_number(published.path().strip_prefix("/pins")?) != Some(id)
    {
        return None;
    }
    // The legacy share HTML writes an http:// URL. The actual GET always uses
    // the HTTPS bare origin, with the exact published pins path.
    artwork(published.path())
}

pub fn archive_title(value: &str) -> Option<(String, &str)> {
    let (date, title) = value.split_once(" - ")?;
    if title.is_empty() {
        return None;
    }
    Some((archive_date(date)?, title))
}

fn archive_date(date: &str) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let mut parts = date.split_whitespace();
    let day = parts
        .next()?
        .parse::<u8>()
        .ok()
        .filter(|n| (1..=31).contains(n))?;
    let month_name = parts.next()?;
    let month = MONTHS.iter().position(|name| *name == month_name)? + 1;
    let year = parts
        .next()?
        .parse::<u16>()
        .ok()
        .filter(|year| *year >= 2014)?;
    (parts.next().is_none()).then(|| format!("{year:04}-{month:02}-{day:02}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_yields_only_the_matching_whole_comic_on_bare_https() {
        let share = "//www.pinterest.com/pin/create/button/?url=http%3A%2F%2Famphibian.com%2F23&media=http%3A%2F%2Famphibian.com%2Fpins%2F23&description=Beginning";
        assert_eq!(
            official_pin(share, 23).unwrap().as_str(),
            "https://amphibian.com/pins/23"
        );
        assert!(official_pin(share, 24).is_none());
        assert!(official_pin(&share.replace("pins%2F23", "cell%2F23.png"), 23).is_none());
        assert!(artwork("https://www.amphibian.com/pins/23").is_none());
    }

    #[test]
    fn archive_metadata_keeps_full_title_and_uses_calendar_date() {
        let (date, title) = archive_title("15 August 2018 - Drivers - Part 1").unwrap();
        assert_eq!(date, "2018-08-15");
        assert_eq!(title, "Drivers - Part 1");
        assert!(archive_title("No comics found!").is_none());
    }
}
