use alloc::{format, string::String, vec::Vec};

#[derive(Debug)]
pub(crate) struct Volume {
    pub(crate) title: String,
    pub(crate) number: usize,
    pub(crate) paths: Vec<String>,
}

pub(crate) fn book_symbol(handler: &str) -> Option<&str> {
    let name = handler
        .trim()
        .trim_end_matches(';')
        .strip_prefix("openReader(")?
        .strip_suffix(')')?
        .trim();
    let number = name.strip_prefix("book")?;
    (!number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())).then_some(name)
}

fn assignment<'a>(html: &'a str, symbol: &str, field: &str) -> Option<&'a str> {
    let property = format!("{symbol}.{field}");
    let mut values = html.lines().filter_map(|line| {
        let (key, value) = line.trim().split_once('=')?;
        (key.trim_end() == property).then(|| value.trim().trim_end_matches(';'))
    });
    let value = values.next()?;
    values.next().is_none().then_some(value)
}

pub(crate) fn volume(html: &str, key: &str, symbol: &str) -> Option<Volume> {
    let title: String = serde_json::from_str(assignment(html, symbol, "title")?).ok()?;
    let number = title
        .strip_prefix(key)?
        .strip_prefix('-')?
        .parse::<usize>()
        .ok()?;
    if number == 0 {
        return None;
    }
    let paths: Vec<String> = serde_json::from_str(assignment(html, symbol, "filepaths")?).ok()?;
    let prefix = format!("/uploads/{title}/");
    if paths.is_empty()
        || paths.iter().any(|path| {
            !path.strip_prefix(&prefix).is_some_and(|name| {
                !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_digit())
            })
        })
    {
        return None;
    }
    Some(Volume {
        title,
        number,
        paths,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_the_bound_book_and_keeps_the_viewers_file_order() {
        let script = r#"
book1.title = "comme-convenu-1"
book1.filepaths = ["/uploads/comme-convenu-1/001"]
book2.title = "comme-convenu-2";
book2.filepaths = ["/uploads/comme-convenu-2/252","/uploads/comme-convenu-2/251"];
"#;
        let volume = volume(
            script,
            "comme-convenu",
            book_symbol("openReader(book2)").unwrap(),
        )
        .unwrap();
        assert_eq!(volume.title, "comme-convenu-2");
        assert_eq!(volume.number, 2);
        assert_eq!(
            volume.paths,
            [
                "/uploads/comme-convenu-2/252",
                "/uploads/comme-convenu-2/251"
            ]
        );
        assert!(book_symbol("openReader(other)").is_none());
        assert!(super::volume(script, "californid", "book1").is_none());
    }
}
