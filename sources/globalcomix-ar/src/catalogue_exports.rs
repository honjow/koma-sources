// Only these language crates opt into this catalogue export. Other consumers
// of globalcomix_common.rs retain their original exports.
pub(crate) use ::koma_source_sdk::*;

macro_rules! globalcomix_exports {
    ($name:literal, typed_chapters, $chapter_error:path) => {
        mod catalogue_exports {
            use super::*;

            fn run_get_listings(request: &[u8]) -> u32 {
                ui::remember(request);
                execute("get_listings", catalogue_listings(request))
            }

            fn catalogue_listings(request: &[u8]) -> Result<usize, &'static str> {
                let ui = UiText::new(request)?;
                let out = payload_buf();
                let mut n = 0;
                bytes(out, &mut n, br#"{"listings":[{"id":"popular","name":"#)?;
                ui.write(out, &mut n, "listing.popular", "Popular")?;
                bytes(
                    out,
                    &mut n,
                    br#","kind":"popular","supportsPaging":true,"supportsFilters":false},{"id":"latest","name":"#,
                )?;
                ui.write(out, &mut n, "listing.latest", "Latest")?;
                bytes(
                    out,
                    &mut n,
                    br#","kind":"latest","supportsPaging":true,"supportsFilters":false}]}"#,
                )?;
                Ok(n)
            }

            fn run_get_filters(request: &[u8]) -> u32 {
                ui::remember(request);
                let data = br#"{"filters":[],"useSearchForFilters":false}"#;
                payload_buf()[..data.len()].copy_from_slice(data);
                execute("get_filters", Ok(data.len()))
            }

            ::koma_source_sdk::koma_source_exports!($name, typed_chapters, $chapter_error);
        }
    };
}

pub(crate) use globalcomix_exports as koma_source_exports;
