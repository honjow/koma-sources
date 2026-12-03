use alloc::vec::Vec;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde_json::Value;

pub(crate) const CURSOR_PREFIX: &str = "q1.";
pub(crate) const MAX_ARCHIVE_ENTRIES: usize = 10_000;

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

pub(crate) fn number(value: &str) -> Option<u16> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse::<u16>().ok().filter(|n| *n > 0)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Entry {
    pub(crate) id: u16,
    pub(crate) date: u16,
}

impl Entry {
    pub(crate) fn ymd(self) -> (u16, u16, u16) {
        (
            2000 + (self.date >> 9),
            (self.date >> 5) & 15,
            self.date & 31,
        )
    }

    pub(crate) fn bytes(self) -> [u8; 4] {
        let [a, b] = self.id.to_le_bytes();
        let [c, d] = self.date.to_le_bytes();
        [a, b, c, d]
    }

    pub(crate) fn from_bytes(bytes: [u8; 4]) -> Option<Self> {
        let [a, b, c, d] = bytes;
        let row = Self {
            id: u16::from_le_bytes([a, b]),
            date: u16::from_le_bytes([c, d]),
        };
        let (year, month, day) = row.ymd();
        (row.id != 0 && pack_date(year, month, day).is_some()).then_some(row)
    }
}

fn pack_date(year: u16, month: u16, day: u16) -> Option<u16> {
    if (2000..2128).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day) {
        Some(((year - 2000) << 9) | (month << 5) | day)
    } else {
        None
    }
}

pub(crate) fn parse_date(text: &str) -> Option<u16> {
    let (month, rest) = text.split_once(' ')?;
    let (ordinal, year) = rest.split_once(", ")?;
    let month = MONTHS.iter().position(|m| *m == month)? as u16 + 1;
    let day = ordinal.get(..ordinal.len().checked_sub(2)?)?.parse().ok()?;
    pack_date(year.parse().ok()?, month, day)
}

pub(crate) fn snapshot(cursor: &Value) -> Result<Vec<u8>, &'static str> {
    let encoded = cursor
        .as_str()
        .and_then(|token| token.strip_prefix(CURSOR_PREFIX))
        .filter(|token| token.len() <= (MAX_ARCHIVE_ENTRIES * 4).div_ceil(3) * 4)
        .ok_or("invalid_request")?;
    let bytes = URL_SAFE_NO_PAD
        .decode(encoded)
        .map_err(|_| "invalid_request")?;
    if bytes.is_empty() || bytes.len() % 4 != 0 || bytes.len() / 4 > MAX_ARCHIVE_ENTRIES {
        return Err("invalid_request");
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;
    use serde_json::json;

    #[test]
    fn cursor_replays_parsed_entries_in_original_order() {
        let dates = [
            "December 2nd, 2026",
            "February 29th, 2024",
            "February 1st, 2003",
        ];
        let entries = [4549, 123, 1]
            .into_iter()
            .zip(dates)
            .map(|(id, date)| Entry {
                id,
                date: parse_date(date).unwrap(),
            })
            .collect::<Vec<_>>();
        let encoded = URL_SAFE_NO_PAD.encode(
            entries
                .iter()
                .flat_map(|entry| entry.bytes())
                .collect::<Vec<_>>(),
        );
        let decoded = snapshot(&json!(format!("{CURSOR_PREFIX}{encoded}"))).unwrap();
        assert_eq!(
            decoded
                .chunks_exact(4)
                .map(|chunk| Entry::from_bytes(chunk.try_into().unwrap()).unwrap())
                .collect::<Vec<_>>(),
            entries
        );
        assert_eq!(entries[2].ymd(), (2003, 2, 1));
        assert!(snapshot(&json!("q1.AA")).is_err());
    }
}
