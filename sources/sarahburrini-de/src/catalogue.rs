use alloc::{format, string::String};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

pub(crate) fn search_key(text: &str) -> String {
    text.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split_whitespace()
        .collect::<alloc::vec::Vec<_>>()
        .join(" ")
}

pub(crate) fn date(text: &str) -> Option<String> {
    let mut tokens = text.split_whitespace();
    let day: u8 = tokens.next()?.strip_suffix('.')?.parse().ok()?;
    let label = tokens.next()?;
    let month = [
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ]
    .iter()
    .position(|month| *month == label)?
        + 1;
    let year: u16 = tokens.next()?.parse().ok()?;
    if tokens.next().is_some() || !(1..=31).contains(&day) || !(1900..=9999).contains(&year) {
        return None;
    }
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

pub(crate) fn post_number(number: &str) -> Option<u32> {
    if !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    number.parse().ok().filter(|number| *number > 0)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Cursor {
    pub(crate) page: usize,
    pub(crate) offset: usize,
    pub(crate) position: u64,
}

impl Cursor {
    pub(crate) const FIRST: Self = Self {
        page: 1,
        offset: 0,
        position: 0,
    };

    pub(crate) fn encode(self, key: &str) -> String {
        format!("sb1.{key}.{}.{}.{}", self.page, self.offset, self.position)
    }

    pub(crate) fn decode(value: &str, key: &str) -> Option<Self> {
        let mut fields = value.split('.');
        if fields.next()? != "sb1" || fields.next()? != key {
            return None;
        }
        let page = fields.next()?.parse().ok()?;
        let offset = fields.next()?.parse().ok()?;
        let position = fields.next()?.parse().ok()?;
        if fields.next().is_some()
            || page == 0
            || position < offset as u64
            || position > u32::MAX as u64
        {
            return None;
        }
        Some(Self {
            page,
            offset,
            position,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continuation_keeps_page_offset_and_global_position_for_its_own_work() {
        assert_eq!(post_number("10312"), Some(10312));
        assert_eq!(post_number("post-10312"), None);
        assert_eq!(Cursor::FIRST.position, 0);
        let cursor = Cursor {
            page: 4,
            offset: 10,
            position: 100,
        };
        let token = cursor.encode("ponyhof");
        assert_eq!(Cursor::decode(&token, "ponyhof"), Some(cursor));
        assert_eq!(Cursor::decode(&token, "mini"), None);
        assert_eq!(date("8. März 2021").as_deref(), Some("2021-03-08"));
        assert_eq!(search_key("  KOOP  Abhängig "), "koop abhangig");
    }
}
