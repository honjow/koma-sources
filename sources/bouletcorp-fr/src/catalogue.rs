use alloc::string::String;

pub(crate) fn archive_date<'a>(path: &'a str, key: &str) -> Option<&'a str> {
    let path = path
        .strip_prefix('/')?
        .strip_prefix(key)?
        .strip_prefix('/')?;
    let date = path.get(..10)?;
    let bytes = date.as_bytes();
    if !bytes.iter().enumerate().all(|(i, b)| {
        if i == 4 || i == 7 {
            *b == b'/'
        } else {
            b.is_ascii_digit()
        }
    }) || !matches!(path.as_bytes().get(10), None | Some(b'/'))
    {
        return None;
    }
    if let Some(suffix) = path.get(11..) {
        if suffix.is_empty()
            || !suffix
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return None;
        }
    }
    let year = date[..4].parse::<u16>().ok()?;
    let month = date[5..7].parse::<usize>().ok()?;
    let day = date[8..].parse::<u8>().ok()?;
    let max_day = match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => return None,
    };
    (year >= 2004 && day > 0 && day <= max_day).then_some(date)
}

pub(crate) struct Entry {
    pub(crate) date: String,
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) url: String,
}

pub(crate) fn sort_archive(entries: &mut [Entry]) {
    // Month containers disagree on direction. Read dates from links, and keep the
    // site's same-day anchor order for distinct URLs if a day has multiple entries.
    entries.sort_by(|a, b| b.date.cmp(&a.date));
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::{string::ToString, vec::Vec};

    #[test]
    fn orders_mixed_months_and_keeps_distinct_same_date_entries() {
        let key = "notes";
        let paths = [
            "/notes/2026/01/05",
            "/notes/2026/04/24",
            "/notes/2004/07/23",
            "/notes/2026/01/05/second",
        ];
        let mut entries: Vec<_> = paths
            .into_iter()
            .map(|path| Entry {
                date: archive_date(path, key).unwrap().to_string(),
                id: path.to_string(),
                title: String::new(),
                url: String::new(),
            })
            .collect();
        sort_archive(&mut entries);
        assert_eq!(
            entries
                .iter()
                .map(|entry| entry.id.as_str())
                .collect::<Vec<_>>(),
            [paths[1], paths[0], paths[3], paths[2]]
        );
        assert_eq!(archive_date("/notes/2025/02/29", key), None);
        assert_eq!(archive_date("/notes/2024/02/29", key), Some("2024/02/29"));
    }
}
