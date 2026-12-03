use alloc::{format, string::String};

pub(crate) const WP_PAGE_SIZE: usize = 100;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Cursor {
    pub(crate) cutoff: u64,
    pub(crate) page: u32,
    pub(crate) offset: usize,
}

impl Cursor {
    pub(crate) fn first(local_seconds: u64) -> Self {
        Self {
            cutoff: local_seconds,
            page: 1,
            offset: 0,
        }
    }

    pub(crate) fn encode(self, key: &str) -> String {
        format!("wp1.{key}.{}.{}.{}", self.cutoff, self.page, self.offset)
    }

    pub(crate) fn decode(token: &str, key: &str) -> Option<Self> {
        let mut fields = token.split('.');
        if fields.next()? != "wp1" || fields.next()? != key {
            return None;
        }
        let cutoff = fields.next()?.parse().ok()?;
        let page = fields.next()?.parse().ok()?;
        let offset = fields.next()?.parse().ok()?;
        if fields.next().is_some()
            || !(1..253_402_300_800).contains(&cutoff)
            || page == 0
            || offset >= WP_PAGE_SIZE
            || (page == 1 && offset == 0)
        {
            return None;
        }
        Some(Self {
            cutoff,
            page,
            offset,
        })
    }

    pub(crate) fn position(self) -> u64 {
        u64::from(self.page - 1) * WP_PAGE_SIZE as u64 + self.offset as u64
    }

    pub(crate) fn next_page(&mut self) -> Option<()> {
        self.page = self.page.checked_add(1)?;
        self.offset = 0;
        Some(())
    }
}

pub(crate) fn wp_date(local_seconds: u64) -> String {
    let mut days = local_seconds / 86_400;
    let secs = local_seconds % 86_400;
    let mut year = 1970;
    let leap = |year: u64| year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    loop {
        let length = 365 + u64::from(leap(year));
        if days < length {
            break;
        }
        days -= length;
        year += 1;
    }
    let months = [
        31,
        28 + u64::from(leap(year)),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut month = 1;
    for length in months {
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    let day = days + 1;
    let (hour, minute, second) = (secs / 3600, secs / 60 % 60, secs % 60);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resumes_mid_page_with_the_same_cutoff_and_raw_position() {
        let mut cursor = Cursor::first(1_709_251_199);
        assert_eq!(wp_date(cursor.cutoff), "2024-02-29T23:59:59");
        cursor.next_page().unwrap();
        cursor.offset = 7;
        let token = cursor.encode("work");
        assert_eq!(Cursor::decode(&token, "work"), Some(cursor));
        assert!(Cursor::decode(&token, "other").is_none());
        assert_eq!(cursor.position(), 107);
    }
}
