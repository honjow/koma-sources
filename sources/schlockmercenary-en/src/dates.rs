extern crate alloc;
use alloc::{format, string::String, vec::Vec};
fn leap(y: u32) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}
fn month_days(y: u32, m: u32) -> u32 {
    match m {
        2 => {
            if leap(y) {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => 0,
    }
}
pub(super) fn parse(s: &str) -> Option<(u32, u32, u32)> {
    let b = s.as_bytes();
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || !b
            .iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        return None;
    };
    let y = s[..4].parse().ok()?;
    let m = s[5..7].parse().ok()?;
    let d = s[8..].parse().ok()?;
    if !(2000..=2020).contains(&y) || d == 0 || d > month_days(y, m) {
        return None;
    };
    Some((y, m, d))
}
pub(super) fn range(start: &str, end: &str) -> Option<Vec<String>> {
    let mut cur = parse(start)?;
    let last = parse(end)?;
    if cur >= last {
        return None;
    };
    let mut out = Vec::new();
    while cur < last {
        if out.len() >= 1000 {
            return None;
        };
        out.push(format!("{:04}-{:02}-{:02}", cur.0, cur.1, cur.2));
        cur.2 += 1;
        if cur.2 > month_days(cur.0, cur.1) {
            cur.2 = 1;
            cur.1 += 1;
            if cur.1 > 12 {
                cur.1 = 1;
                cur.0 += 1
            }
        }
    }
    Some(out)
}
