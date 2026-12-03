use alloc::string::String;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

fn slug_valid(slug: &str) -> bool {
    !slug.is_empty()
        && slug
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

pub(crate) fn work_path(path: &str) -> Option<&str> {
    let path = path.strip_prefix('/')?.strip_suffix('/')?;
    let slug = path
        .strip_prefix("serie/")
        .or_else(|| path.strip_prefix("comic/"))
        .unwrap_or(path);
    slug_valid(slug).then_some(path)
}

pub(crate) fn episode_path(path: &str) -> bool {
    path.strip_prefix("/webtoon/")
        .and_then(|slug| slug.strip_suffix('/'))
        .is_some_and(slug_valid)
}

pub(crate) fn search_key(value: &str) -> String {
    value
        .trim()
        .nfd()
        .filter(|ch| !is_combining_mark(*ch))
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_folds_accents_without_merging_provider_editions() {
        assert_eq!(
            search_key(" LÍTTLE NE\u{301}MO "),
            search_key("Little Nemo")
        );
        assert!(work_path("/serie/little-nemo/").is_some());
        assert!(work_path("/comic/little-nemo/").is_some());
        assert!(work_path("/animal-urbano/").is_some());
        assert!(work_path("/comic/../login/").is_none());
    }
}
