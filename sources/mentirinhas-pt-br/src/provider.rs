use url::Url;

pub const SITE: &str = "https://mentirinhas.com.br/";
pub const AUTHOR: &str = "Fábio Coala";
pub const LANG: &str = "pt-BR";

pub fn site_url(raw: &str) -> Option<Url> {
    let mut url = Url::parse(SITE).ok()?.join(raw).ok()?;
    if !matches!(url.scheme(), "https" | "http")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return None;
    }
    match url.host_str()? {
        "mentirinhas.com.br" => {}
        "www.mentirinhas.com.br" => url.set_host(Some("mentirinhas.com.br")).ok()?,
        _ => return None,
    }
    url.set_scheme("https").ok()?;
    url.set_fragment(None);
    Some(url)
}

pub fn slug(path: &str) -> bool {
    !path.is_empty()
        && path
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

pub fn numbered(path: &str, prefix: &str) -> Option<usize> {
    let number = path.strip_prefix(prefix)?;
    if number.is_empty() || !number.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    number.parse().ok()
}

pub fn artwork(raw: &str) -> Option<Url> {
    let url = site_url(raw)?;
    let path = url.path().to_ascii_lowercase();
    (path.starts_with("/wp-content/uploads/")
        && [".png", ".jpg", ".jpeg", ".webp", ".gif"]
            .iter()
            .any(|ext| path.ends_with(ext)))
    .then_some(url)
}

pub fn original(src: &str, srcset: &str) -> Option<Url> {
    srcset
        .split(',')
        .filter_map(|entry| {
            let mut fields = entry.split_whitespace();
            let url = artwork(fields.next()?)?;
            let width: usize = fields.next()?.strip_suffix('w')?.parse().ok()?;
            (width > 0 && fields.next().is_none()).then_some((width, url))
        })
        .max_by_key(|(width, _)| *width)
        .map(|(_, url)| url)
        .or_else(|| artwork(src))
}

pub fn promo_image(url: &Url) -> bool {
    let file = url
        .path()
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    [
        "catarse",
        "banner",
        "capalivro",
        "pre-venda",
        "prevenda",
        "financiamento",
    ]
    .iter()
    .any(|token| file.contains(token))
}

pub fn promo_post(title: &str, prose: &str) -> bool {
    let title = title.to_lowercase();
    let prose = prose.to_lowercase();
    [
        "apoie",
        "reta final",
        "últimos dias",
        "100%",
        "nova graphic novel",
        "novo livro",
        "na comix",
    ]
    .iter()
    .any(|token| title.contains(token))
        || [
            "exclusivo no catarse",
            "catarse do",
            "para ele acontecer",
            "pra ele acontecer",
            "autografando",
            "mais de 150 páginas em quadrinhos do meu livro",
        ]
        .iter()
        .any(|token| prose.contains(token))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn io_srcset_uses_widest_local_original() {
        let base = "https://mentirinhas.com.br/wp-content/uploads/2026/04/";
        let src = alloc::format!("{base}io_01-699x1024.jpg");
        let srcset = alloc::format!(
            "{src} 699w, {base}io_01.jpg 800w, https://elsewhere.test/preview.jpg 1600w"
        );
        assert_eq!(
            original(&src, &srcset).unwrap().path(),
            "/wp-content/uploads/2026/04/io_01.jpg"
        );
        assert_eq!(original(&src, "bad.jpg invalid").unwrap().as_str(), src);
    }

    #[test]
    fn distinguishes_book_campaigns_from_an_actual_hq_post() {
        assert!(promo_post("O Monstro – Encantados 100%", ""));
        assert!(promo_post(
            "O Monstro – Encantados.",
            "Projeto exclusivo no Catarse"
        ));
        assert!(!promo_post(
            "O Monstro 2",
            "Lembrando que ‘o monstro’ não é uma história de humor"
        ));
        assert!(promo_image(
            &artwork("/wp-content/uploads/2017/06/m3_card_catarse.jpg").unwrap()
        ));
        assert!(!promo_image(
            &artwork("/wp-content/uploads/2026/04/io_01.jpg").unwrap()
        ));
    }
}
