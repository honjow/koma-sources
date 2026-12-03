#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.comicfury.notext.koma",
    name: "Comic Fury (No Text)",
    language: "all",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    description: "Panel composition, movement, and expressions carry the story without dialogue or captions. Comic Fury’s wordless catalogue gathers comics that independent creators publish on their own sites.",
    author: "Koma source contributors",
    content_rating: "unknown",
};
const LANG: &str = "all";
const LANG_BYTES: &[u8] = b"all";
const EXPORT_NAME: &str = "comicfury_notext";
const METADATA: &[u8] = include_bytes!("../metadata.json");
// Override only the exported schema; the shared request handlers keep their routes.
macro_rules! export_source {
    () => {
        mod exports {
            use super::*;

            fn run_get_listings(request: &[u8]) -> u32 {
                let result = labels(request, "get_listings").map(|mut payload| {
                    if let Some(rows) = payload["listings"].as_array_mut() {
                        for row in rows {
                            row["supportsFilters"] = Value::Bool(false);
                        }
                    }
                    payload
                });
                write_result(request, "get_listings", result)
            }

            fn run_get_filters(request: &[u8]) -> u32 {
                let result = labels(request, "get_filters").map(|mut payload| {
                    // Comic Fury's search endpoint combines these filters with a keyword.
                    if let Some(filters) = payload["filters"].as_array_mut() {
                        for filter in filters {
                            filter["scope"] = json!("search");
                        }
                    }
                    payload["useSearchForFilters"] = Value::Bool(false);
                    payload
                });
                write_result(request, "get_filters", result)
            }
            koma_source_sdk::koma_source_exports!(@common "comicfury_notext");
        }
    };
}
include!("../../comicfury_common.rs");
