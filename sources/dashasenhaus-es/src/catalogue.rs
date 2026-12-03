use alloc::{format, string::String, vec::Vec};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

const CURSOR_PREFIX: &str = "dh1.";
const MAX_CURSOR_BYTES: usize = 180 * 1024;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct Entry(pub(crate) u32, pub(crate) String, pub(crate) String);

pub(crate) fn search_key(text: &str) -> String {
    text.trim()
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect()
}

pub(crate) fn date(text: &str) -> Option<u32> {
    let (month, rest) = text.split_once(' ')?;
    let (day, year) = rest.split_once(',')?;
    let month = [
        "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
    ]
    .iter()
    .position(|m| month.trim_end_matches('.').eq_ignore_ascii_case(m))?
        + 1;
    let day = day.parse::<u32>().ok()?;
    let year = year.trim().parse::<u32>().ok()?;
    (day > 0 && day <= 31 && (1900..=9999).contains(&year))
        .then_some(year * 10000 + month as u32 * 100 + day)
}

pub(crate) fn display_date(date: u32) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        date / 10000,
        date / 100 % 100,
        date % 100
    )
}

pub(crate) fn slug(path: &str) -> Option<&str> {
    let slug = path.strip_prefix("/comic/")?.trim_end_matches('/');
    (!slug.is_empty()
        && slug.len() <= 256
        && slug
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'%')))
    .then_some(slug)
}

pub(crate) fn sort_archive(entries: &mut [Entry]) {
    // Order within the six known buckets comes from ComicPress Next links,
    // which can cross archive group boundaries. New ties keep stable DOM order.
    const NEXT_ORDER: &[&str] = &[
        "y-que-paso-con-los-gira-locos",
        "gracias-por-todo-subcultura",
        "conejandalias-das-hasenhaus",
        "unschuldigen-kleine-tauben",
        "greta-vs-la-critica",
        "hansito-en-las-redes-sociales",
        "dux-hasenhaus-el-viaje",
        "hostile-takeover",
        "dux-hasenhaus-el-viaje-2",
        "dux-hasenhaus-el-viaje-3",
        "dux-hasenhaus-por-fin",
        "dux-hasenhaus-rapido",
        "dux-hasenhaus-reunion-epica",
        "dux-hasenhaus-recuerdos",
        "dux-hasenhaus-epilogo",
        "hostile-takeover-original",
        "ovejas-iii",
        "repeticion",
    ];
    entries.sort_by_cached_key(|entry| {
        // Take the rank only within a date, so future archive updates can
        // introduce new dates without changing the rest of the catalogue.
        let rank = NEXT_ORDER.iter().position(|key| *key == entry.1);
        (entry.0, rank.unwrap_or(NEXT_ORDER.len()))
    });
}

pub(crate) fn encode_cursor(position: usize, entries: &[Entry]) -> Result<String, &'static str> {
    let serialized = serde_json::to_vec(&(position, entries)).map_err(|_| "internal_error")?;
    let encoded = URL_SAFE_NO_PAD.encode(serialized);
    if encoded.len() > MAX_CURSOR_BYTES {
        return Err("result_too_large");
    }
    Ok(format!("{CURSOR_PREFIX}{encoded}"))
}

pub(crate) fn decode_cursor(cursor: &str) -> Result<(usize, Vec<Entry>), &'static str> {
    let encoded = cursor
        .strip_prefix(CURSOR_PREFIX)
        .filter(|value| value.len() <= MAX_CURSOR_BYTES)
        .ok_or("invalid_request")?;
    let bytes = URL_SAFE_NO_PAD
        .decode(encoded)
        .map_err(|_| "invalid_request")?;
    let (position, entries): (usize, Vec<Entry>) =
        serde_json::from_slice(&bytes).map_err(|_| "invalid_request")?;
    if position == 0
        || entries.is_empty()
        || position.checked_add(entries.len()).is_none()
        || entries.iter().any(|row| {
            slug(&format!("/comic/{}", row.1)) != Some(row.1.as_str()) || row.2.trim().is_empty()
        })
    {
        return Err("invalid_request");
    }
    Ok((position, entries))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_cross_group_ties_and_resumes_at_the_saved_position() {
        let mut rows = [
            Entry(
                date("Jul 05, 2020").unwrap(),
                "hostile-takeover".to_owned(),
                "B".to_owned(),
            ),
            Entry(
                date("Ago 11, 2020").unwrap(),
                "third".to_owned(),
                "C".to_owned(),
            ),
            Entry(
                date("Jul 05, 2020").unwrap(),
                "dux-hasenhaus-el-viaje".to_owned(),
                "A".to_owned(),
            ),
        ];
        sort_archive(&mut rows);
        assert_eq!(&rows[0].2, "A");
        assert_eq!(&rows[1].2, "B");
        let (position, remaining) = decode_cursor(&encode_cursor(13, &rows[1..]).unwrap()).unwrap();
        assert_eq!(position, 13);
        assert_eq!(&remaining[1].2, "C");
        assert_eq!(display_date(remaining[1].0), "2020-08-11");
        assert_eq!(search_key("  CÁSA De los CoNEJoS  "), "casa de los conejos");
    }
}
