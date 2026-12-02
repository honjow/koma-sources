macro_rules! export_photo_catalogue {
    ($name:literal) => {
        mod catalogue_exports {
            use super::*;

            // The site only accepts order, quality and tags for an empty query.
            // Keyword search uses a separate endpoint that ignores all three.
            const SOURCE_CAPS: SourceCapabilities = SourceCapabilities {
                filters: false,
                ..super::SOURCE_CAPS
            };

            fn run_get_listings(request: &[u8]) -> u32 {
                output(
                    request,
                    "get_listings",
                    (|| {
                        port::input(request)?;
                        let mut rows = alloc::vec![
                            json!({"id":"popular","kind":"popular","name":label(request,POPULAR_KEY)?,"supportsPaging":true,"supportsFilters":false})
                        ];
                        if HAS_LATEST {
                            rows.push(json!({"id":"latest","kind":"latest","name":label(request,"listing.latest")?,"supportsPaging":true,"supportsFilters":false}));
                        }
                        Ok(json!({"listings":rows}))
                    })(),
                )
            }

            fn run_get_filters(request: &[u8]) -> u32 {
                output(
                    request,
                    "get_filters",
                    port::input(request)
                        .map(|_| json!({"filters":[],"useSearchForFilters":false})),
                )
            }

            koma_source_sdk::koma_source_exports!(@common $name);
        }
    };
}
