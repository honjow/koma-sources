use alloc::{borrow::Cow, format, string::String, vec::Vec};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};

const CURSOR_PREFIX: &str = "ff1.";
const NUMBER_MASK: u32 = (1 << 17) - 1;
const FOLDER_MASK: u32 = (1 << 10) - 1;
const COLOR_FLAG: u32 = 1 << 27;
const MAX_NUMBER: u32 = 99_999;
const MAX_CURSOR_BYTES: usize = 256 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Variant {
    Gray,
    Color,
}

impl Variant {
    pub(crate) fn prefix(self) -> &'static str {
        match self {
            Self::Gray => "fv",
            Self::Color => "fc",
        }
    }
}

pub(crate) fn number(value: &str) -> Option<u32> {
    if value.is_empty() || value.len() > 5 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok().filter(|n| (1..=MAX_NUMBER).contains(n))
}

pub(crate) fn title_number(title: &str) -> Option<u32> {
    let mut words = title.split_ascii_whitespace();
    if !words.next()?.eq_ignore_ascii_case("Freefall") {
        return None;
    }
    number(words.next()?)
}

pub(crate) fn image_number(name: &str) -> Option<(Variant, u32)> {
    let (stem, extension) = name.rsplit_once('.')?;
    if !matches!(
        extension.to_ascii_lowercase().as_str(),
        "gif" | "png" | "jpg" | "jpeg"
    ) {
        return None;
    }
    strip_number(stem)
}

fn strip_number(stem: &str) -> Option<(Variant, u32)> {
    if stem.len() != 7 {
        return None;
    }
    let variant = match stem.get(..2)?.to_ascii_lowercase().as_str() {
        "fc" => Variant::Color,
        "fv" => Variant::Gray,
        _ => return None,
    };
    Some((variant, number(stem.get(2..)?)?))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Entry {
    pub(crate) number: u32,
    pub(crate) folder: u32,
    pub(crate) variant: Variant,
}

impl Entry {
    pub(crate) fn from_path(path: &str) -> Option<Self> {
        let (folder, name) = path.strip_prefix("/ff")?.split_once('/')?;
        let folder: u32 = folder.parse().ok()?;
        if folder == 0 || folder % 100 != 0 || folder / 100 > FOLDER_MASK {
            return None;
        }
        let (variant, number) = strip_number(name.strip_suffix(".htm")?)?;
        Some(Self {
            number,
            folder,
            variant,
        })
    }

    pub(crate) fn archived_route(number: u32) -> Self {
        // Every current archive link changes folder at a hundred-strip boundary,
        // and the preferred index switches from grayscale to color at #1253.
        Self {
            number,
            folder: number.div_ceil(100) * 100,
            variant: if number < 1253 {
                Variant::Gray
            } else {
                Variant::Color
            },
        }
    }

    pub(crate) fn path(self) -> String {
        if self.folder == 0 {
            return "default.htm".into();
        }
        format!(
            "ff{}/{}{:05}.htm",
            self.folder,
            self.variant.prefix(),
            self.number
        )
    }

    fn packed(self) -> u32 {
        self.number
            | ((self.folder / 100) << 17)
            | if self.variant == Variant::Color {
                COLOR_FLAG
            } else {
                0
            }
    }

    fn unpack(packed: u32) -> Option<Self> {
        let number = packed & NUMBER_MASK;
        if packed >> 28 != 0 || !(1..=MAX_NUMBER).contains(&number) {
            return None;
        }
        let folder = ((packed >> 17) & FOLDER_MASK) * 100;
        let variant = if packed & COLOR_FLAG == 0 {
            Variant::Gray
        } else {
            Variant::Color
        };
        Some(Self {
            number,
            folder,
            variant,
        })
    }
}

pub(crate) fn decode_html(bytes: &[u8]) -> Cow<'_, str> {
    // Official pages declare ISO-8859-1. Accept valid UTF-8 too because some
    // producers or hosts already transcode the old documents before delivery.
    match core::str::from_utf8(bytes) {
        Ok(text) => Cow::Borrowed(text),
        Err(_) => Cow::Owned(bytes.iter().copied().map(char::from).collect()),
    }
}

pub(crate) fn encode_cursor(upper: u32, entries: &[Entry]) -> Result<String, &'static str> {
    let mut bytes = Vec::with_capacity((entries.len() + 1) * 4);
    bytes.extend_from_slice(&upper.to_le_bytes());
    for entry in entries {
        bytes.extend_from_slice(&entry.packed().to_le_bytes());
    }
    let encoded = URL_SAFE_NO_PAD.encode(bytes);
    if encoded.len() > MAX_CURSOR_BYTES {
        return Err("result_too_large");
    }
    Ok(format!("{CURSOR_PREFIX}{encoded}"))
}

pub(crate) fn decode_cursor(cursor: &str) -> Result<(u32, Vec<Entry>), &'static str> {
    let encoded = cursor
        .strip_prefix(CURSOR_PREFIX)
        .filter(|value| value.len() <= MAX_CURSOR_BYTES)
        .ok_or("invalid_request")?;
    let bytes = URL_SAFE_NO_PAD
        .decode(encoded)
        .map_err(|_| "invalid_request")?;
    if bytes.len() < 8 || bytes.len() % 4 != 0 {
        return Err("invalid_request");
    }
    let mut values = bytes
        .chunks_exact(4)
        .map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
    let upper = values.next().ok_or("invalid_request")?;
    let entries = values
        .map(Entry::unpack)
        .collect::<Option<Vec<_>>>()
        .ok_or("invalid_request")?;
    if entries.last().map(|entry| entry.number) != Some(upper)
        || entries
            .windows(2)
            .any(|pair| pair[0].number >= pair[1].number || pair[0].folder == 0)
    {
        return Err("invalid_request");
    }
    Ok((upper, entries))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_archive_routes_and_the_home_strip_when_resuming() {
        let entries = [
            Entry::from_path("/ff100/fv00001.htm").unwrap(),
            Entry::from_path("/ff4500/fc04459.htm").unwrap(),
            Entry {
                number: 4460,
                folder: 0,
                variant: Variant::Color,
            },
        ];
        let token = encode_cursor(4460, &entries).unwrap();
        assert_eq!(decode_cursor(&token).unwrap(), (4460, entries.to_vec()));
        assert_eq!(entries[0].path(), "ff100/fv00001.htm");
        assert_eq!(entries[2].path(), "default.htm");
        assert_eq!(Entry::archived_route(1), entries[0]);
        assert!(decode_cursor(&encode_cursor(4459, &entries).unwrap()).is_err());
        assert_eq!(title_number("Freefall 4460 December 2, 2026"), Some(4460));
        assert_eq!(image_number("fc04461.png"), Some((Variant::Color, 4461)));
        assert_eq!(image_number("fc04461.htm"), None);
        assert_eq!(decode_html(b"caf\xe9"), "café");
        assert_eq!(decode_html("café".as_bytes()), "café");
    }
}
