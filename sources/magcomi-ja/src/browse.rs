use serde_json::{json, Value};

pub(crate) use super::shared_browse::{
    collection, gigaviewer_exports, page, search, selected, settings, Collection, Sort,
};
use super::{port::Result, port_catalog::Labels};

pub(crate) fn listings(labels: &Labels<'_>, ids: &[&str]) -> Result<Value> {
    let mut result = super::shared_browse::listings(labels, ids)?;
    let listings = result["listings"].as_array_mut().ok_or("internal_error")?;
    for listing in listings {
        listing["supportsFilters"] = json!(false);
    }
    Ok(result)
}

pub(crate) fn filters(_: &Labels<'_>, _: &[Collection]) -> Result<Value> {
    // GigaViewer applies collection filters only to empty queries.
    Ok(json!({"filters":[],"useSearchForFilters":false}))
}
