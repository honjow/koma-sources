// Original upstream option values/order, fixed reference documented in README.
use super::*;
pub const SETTINGS: &str = r##"{"settings":[{"id":"POPULAR_MANGA_DISPLAY","name":"热门漫画显示内容","kind":"select","default":"/top/weekvisit/%d.html","options":[{"value":"/top/monthvisit/%d.html","label":"月点击榜"},{"value":"/top/weekvisit/%d.html","label":"周点击榜"},{"value":"/top/monthvote/%d.html","label":"月推荐榜"},{"value":"/top/weekvote/%d.html","label":"周推荐榜"},{"value":"/top/monthflower/%d.html","label":"月鲜花榜"},{"value":"/top/weekflower/%d.html","label":"周鲜花榜"},{"value":"/top/monthegg/%d.html","label":"月鸡蛋榜"},{"value":"/top/weekegg/%d.html","label":"周鸡蛋榜"},{"value":"/top/postdate/%d.html","label":"最新入库"},{"value":"/top/goodnum/%d.html","label":"收藏榜"},{"value":"/top/newhot/%d.html","label":"新书榜"}]},{"id":"RATE_LIMIT","name":"请求速率限制","kind":"text","default":"10/10","description":"每段时间的请求数／秒数，例如 10/2 表示每 2 秒允许 10 个请求。默认 10/10"},{"id":"DESCRIPTION","name":"作品信息显示偏好","kind":"multiselect","default":["A","B","C"],"options":[{"value":"A","label":"作品公告"},{"value":"B","label":"作品别名"},{"value":"C","label":"跳转链接"}]}]}"##;
pub fn filter_value<'a>(r: &'a [u8], k: &[u8]) -> R<&'a [u8]> {
    let (default, values): (&[u8], &[&[u8]]) = match k {
        b"theme" => (
            b"0",
            &[
                b"0", b"1", b"2", b"3", b"4", b"5", b"6", b"7", b"8", b"9", b"10", b"11", b"12",
                b"13", b"14", b"15", b"16", b"17", b"18", b"19", b"20", b"21", b"22", b"23", b"24",
                b"25", b"26", b"27", b"28", b"29", b"30", b"31", b"32", b"33", b"34", b"35", b"36",
                b"37", b"38", b"39", b"40", b"41", b"42", b"43", b"44", b"45", b"46", b"47", b"48",
                b"49", b"50", b"51", b"52", b"53", b"54", b"55", b"56", b"57", b"58", b"59", b"60",
                b"61", b"62", b"63", b"64", b"65", b"66",
            ],
        ),
        b"type" => (
            b"0",
            &[
                b"0", b"1", b"2", b"3", b"4", b"5", b"6", b"7", b"8", b"9", b"10", b"11", b"12",
            ],
        ),
        b"region" => (b"0", &[b"0", b"1", b"2", b"3", b"4", b"5"]),
        b"sort" => (
            b"lastupdate",
            &[
                b"lastupdate",
                b"monthvisit",
                b"weekvisit",
                b"monthvote",
                b"weekvote",
                b"monthflower",
                b"weekflower",
                b"words",
                b"goodnum",
                b"postdate",
            ],
        ),
        b"anime" => (b"0", &[b"0", b"1", b"2"]),
        b"novel" => (b"0", &[b"0", b"1", b"2"]),
        b"status" => (b"0", &[b"0", b"1", b"2"]),
        b"time" => (b"0", &[b"0", b"1", b"2", b"3", b"4"]),
        b"year" => (
            b"0",
            &[
                b"0", b"2026", b"2025", b"2024", b"2023", b"2022", b"2021", b"2020", b"2019",
                b"2018", b"2017", b"2016", b"2015", b"2014", b"2013", b"2012", b"2011", b"2010",
                b"2000", b"1990", b"1980", b"1970",
            ],
        ),
        b"award" => (
            b"0",
            &[
                b"0", b"2027", b"2026", b"2025", b"2024", b"2023", b"2022", b"2021", b"2020",
                b"2019", b"2018", b"2017", b"2016", b"2015", b"2014", b"2013", b"2012", b"2011",
                b"2010", b"2009", b"2008", b"2007", b"2006",
            ],
        ),
        _ => return Err("invalid_request"),
    };
    let v = extract_json_string(r, k).unwrap_or(default);
    if values.contains(&v) {
        Ok(v)
    } else {
        Err("invalid_request")
    }
}
pub fn popular(r: &[u8]) -> R<&[u8]> {
    let v = extract_json_string(r, b"POPULAR_MANGA_DISPLAY").unwrap_or(b"/top/weekvisit/%d.html");
    match v {
        b"/top/monthvisit/%d.html" => Ok(b"monthvisit"),
        b"/top/weekvisit/%d.html" => Ok(b"weekvisit"),
        b"/top/monthvote/%d.html" => Ok(b"monthvote"),
        b"/top/weekvote/%d.html" => Ok(b"weekvote"),
        b"/top/monthflower/%d.html" => Ok(b"monthflower"),
        b"/top/weekflower/%d.html" => Ok(b"weekflower"),
        b"/top/monthegg/%d.html" => Ok(b"monthegg"),
        b"/top/weekegg/%d.html" => Ok(b"weekegg"),
        b"/top/postdate/%d.html" => Ok(b"postdate"),
        b"/top/goodnum/%d.html" => Ok(b"goodnum"),
        b"/top/newhot/%d.html" => Ok(b"newhot"),
        _ => Err("invalid_request"),
    }
}
