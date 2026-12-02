#![no_std]
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.comicfury.pt-br.koma",
    name: "Comic Fury (Brazilian Portuguese)",
    language: "pt-BR",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    description: "The Brazilian Portuguese section of Comic Fury, an independent webcomic hosting community, lists comics published in Brazilian Portuguese on sites run by their creators.",
    author: "Koma source contributors",
    content_rating: "unknown",
};
const LANG: &str = "pt-BR";
const LANG_BYTES: &[u8] = b"pt-BR";
const EXPORT_NAME: &str = "comicfury_pt_br";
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
            koma_source_sdk::koma_source_exports!(@common "comicfury_pt_br");
        }
    };
}
include!("../../comicfury_common.rs");
