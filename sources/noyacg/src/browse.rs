use super::*;
use koma_source_sdk::list_info::{self, ListInfo};

const OP: &str = "get_manga_list";

enum ListingRoute {
    Books {
        sort: &'static [u8],
        finished: &'static [u8],
    },
    ReadRank,
    FavoriteRank(&'static [u8]),
    Recommend,
    Random,
}

struct Listing {
    id: &'static [u8],
    name: &'static str,
    kind: &'static [u8],
    route: ListingRoute,
}

impl Listing {
    const fn books(
        id: &'static [u8],
        name: &'static str,
        kind: &'static [u8],
        sort: &'static [u8],
        finished: &'static [u8],
    ) -> Self {
        Self {
            id,
            name,
            kind,
            route: ListingRoute::Books { sort, finished },
        }
    }

    const fn category(id: &'static [u8], name: &'static str, route: ListingRoute) -> Self {
        Self {
            id,
            name,
            kind: b"category",
            route,
        }
    }
}

const LISTINGS: &[Listing] = &[
    Listing {
        id: b"popular",
        name: "阅读榜",
        kind: b"popular",
        route: ListingRoute::ReadRank,
    },
    Listing::books(b"latest", "最近更新", b"latest", b"new", b""),
    Listing::books(b"most_viewed", "最多浏览", b"category", b"views", b""),
    Listing::books(
        b"most_favorited",
        "最多收藏",
        b"category",
        b"favorites",
        b"",
    ),
    Listing::books(b"highest_rated", "最高评分", b"category", b"rating", b""),
    Listing::books(b"ongoing", "连载中", b"category", b"new", b"false"),
    Listing::books(b"completed", "已完结", b"category", b"new", b"true"),
    Listing::category(
        b"favorite_day",
        "收藏日榜",
        ListingRoute::FavoriteRank(b"day"),
    ),
    Listing::category(
        b"favorite_week",
        "收藏周榜",
        ListingRoute::FavoriteRank(b"week"),
    ),
    Listing::category(
        b"favorite_month",
        "收藏月榜",
        ListingRoute::FavoriteRank(b"moon"),
    ),
    Listing::category(b"recommend", "个性精选", ListingRoute::Recommend),
    Listing::category(b"random", "随机推荐", ListingRoute::Random),
];

pub(super) fn listings(_req: &[u8]) -> u32 {
    let out = payload_buf();
    let mut n = 0;
    let mut ok = write_bytes(out, &mut n, br#"{"listings":["#);
    for (index, entry) in LISTINGS.iter().enumerate() {
        ok = ok
            && (index == 0 || write_bytes(out, &mut n, b","))
            && write_bytes(out, &mut n, br#"{"id":""#)
            && write_bytes(out, &mut n, entry.id)
            && write_bytes(out, &mut n, br#"","name":""#)
            && write_bytes(out, &mut n, entry.name.as_bytes())
            && write_bytes(out, &mut n, br#"","kind":""#)
            && write_bytes(out, &mut n, entry.kind)
            && write_bytes(out, &mut n, br#"","supportsFilters":false}"#);
    }
    if !ok || !write_bytes(out, &mut n, b"]}") {
        return write_error("get_listings", "internal_error", "listing output overflow");
    }
    write_success_payload("get_listings", n)
}

pub(super) fn manga_list(req: &[u8]) -> u32 {
    let page = request_page(req);
    let id = extract_json_string(req, b"listingId").unwrap_or(b"latest");
    let route = LISTINGS
        .iter()
        .find(|entry| entry.id == id)
        .map(|entry| &entry.route);
    let body = scratch_b();
    let mut size = 0;
    let page_param = |body: &mut [u8], size: &mut usize| {
        write_bytes(body, size, b"page=") && write_usize(body, size, page)
    };
    let (path, key, page, tag, ok): (&[u8], &[u8], Option<usize>, &[u8], bool) = match route {
        Some(ListingRoute::Books { sort, finished }) => (
            b"/api/b1/booklist",
            b"info",
            Some(page),
            b"latest",
            page_param(body, &mut size)
                && write_bytes(body, &mut size, b"&sort=")
                && write_bytes(body, &mut size, sort)
                && write_bytes(body, &mut size, b"&finished=")
                && write_bytes(body, &mut size, finished),
        ),
        Some(ListingRoute::ReadRank) | None
            if matches!(id, b"popular" | b"day" | b"week" | b"month" | b"moon") =>
        {
            let period = if id == b"popular" {
                popular_type(req)
            } else {
                id
            };
            // Keep the stored month preference and old listing ID; the site expects moon.
            let period = if period == b"month" {
                b"moon".as_slice()
            } else {
                period
            };
            (
                b"/api/readLeaderboard",
                b"info",
                Some(page),
                b"popular",
                page_param(body, &mut size)
                    && write_bytes(body, &mut size, b"&type=")
                    && write_bytes(body, &mut size, period),
            )
        }
        Some(ListingRoute::FavoriteRank(period)) => (
            b"/api/favLeaderboard",
            b"info",
            Some(page),
            b"favorite",
            page_param(body, &mut size)
                && write_bytes(body, &mut size, b"&type=")
                && write_bytes(body, &mut size, period),
        ),
        Some(ListingRoute::Recommend) => (
            b"/api/favoritesrecommend",
            b"info",
            Some(page),
            b"recommend",
            page_param(body, &mut size),
        ),
        Some(ListingRoute::Random) => (b"/api/v4/book/random", b"data", None, b"random", true),
        _ => return write_error(OP, "invalid_request", "unknown listing id"),
    };
    if !ok {
        return write_error(OP, "internal_error", "listing request overflow");
    }
    let Some(url_size) = build_url(path) else {
        return write_error(OP, "internal_error", "listing URL overflow");
    };
    match fetch_post_form(scratch_a_slice(url_size), scratch_b_slice(size), req) {
        Ok(size) => write_manga_list_response(OP, body_slice(size), key, page, tag, req),
        Err(error) => {
            let (code, message) = fetch_error_code(error);
            write_error(OP, code, message)
        }
    }
}

fn card_status(obj: &[u8]) -> &'static str {
    let mode = noy_alias(obj, b"Mode", b"mode").ok().flatten();
    let status = noy_alias(obj, b"Status", b"status").ok().flatten();
    match (mode, status) {
        (Some(b"0" | b"false"), _) | (_, Some(b"1" | b"true")) => "已完结",
        (Some(b"1" | b"true"), Some(b"0" | b"false")) => "连载中",
        _ => "",
    }
}

fn numeric_text(raw: &[u8]) -> &[u8] {
    raw.strip_prefix(b"\"")
        .and_then(|value| value.strip_suffix(b"\""))
        .unwrap_or(raw)
}

fn append_stats(out: &mut [u8], obj: &[u8]) -> usize {
    let mut n = 0;
    // The web payload uses a ten-point score. Its list displays stars out of five.
    let rating = noy_alias(obj, b"RatingSUM", b"rating_sum")
        .ok()
        .flatten()
        .and_then(|raw| core::str::from_utf8(numeric_text(raw)).ok())
        .and_then(|raw| raw.parse::<f64>().ok())
        .filter(|score| *score > 0.0 && *score <= 10.0);
    if let Some(score) = rating {
        let tenths = (score * 5.0 + 0.5) as usize;
        write_bytes(out, &mut n, "★ ".as_bytes());
        write_usize(out, &mut n, tenths / 10);
        write_bytes(out, &mut n, b".");
        write_usize(out, &mut n, tenths % 10);
    }
    let favorites = noy_alias(obj, b"Favorites", b"favorites")
        .ok()
        .flatten()
        .and_then(|raw| noy_uint(numeric_text(raw)).ok());
    if let Some(count) = favorites {
        if n != 0 {
            write_bytes(out, &mut n, " · ".as_bytes());
        }
        write_bytes(out, &mut n, "♥ ".as_bytes());
        write_usize(out, &mut n, count);
    }
    n
}

pub(super) fn append_card_info(
    out: &mut [u8],
    n: &mut usize,
    obj: &[u8],
    raw_author: &[u8],
    req: &[u8],
) {
    if !noy_json::feature(req, list_info::HOST_FEATURE) {
        return;
    }
    let mut author = [0; 384];
    let author = decode_json_content(raw_author, &mut author)
        .ok()
        .and_then(|raw| core::str::from_utf8(raw).ok())
        .unwrap_or("")
        .trim();
    let status = card_status(obj);
    let mut identity = [0; 512];
    let mut identity_len = 0;
    write_bytes(&mut identity, &mut identity_len, author.as_bytes());
    if !status.is_empty() {
        if identity_len != 0 {
            write_bytes(&mut identity, &mut identity_len, " · ".as_bytes());
        }
        write_bytes(&mut identity, &mut identity_len, status.as_bytes());
    }
    let mut stats = [0; 64];
    let stats_len = append_stats(&mut stats, obj);
    let mut tags = [[0; 96]; 6];
    let mut lengths = [0; 6];
    let mut tag_count = 0;
    visit_tags(
        obj,
        &[
            b"tags", b"Ptag", b"ptag", b"pname", b"Pname", b"otag", b"Otag",
        ],
        |raw| {
            let mut decoded = [0; 96];
            if let Ok(value) = decode_json_content(raw, &mut decoded) {
                if let Ok(tag) = core::str::from_utf8(value) {
                    let tag = tag.trim().as_bytes();
                    if !tag.is_empty()
                        && tag != "未知".as_bytes()
                        && !(0..tag_count).any(|i| &tags[i][..lengths[i]] == tag)
                    {
                        tags[tag_count][..tag.len()].copy_from_slice(tag);
                        lengths[tag_count] = tag.len();
                        tag_count += 1;
                    }
                }
            }
            tag_count < tags.len()
        },
    );
    let tag_values: [&[u8]; 6] = core::array::from_fn(|i| &tags[i][..lengths[i]]);
    let mut items = [ListInfo::Text {
        text: b"",
        label: None,
    }; 3];
    let mut count = 0;
    for text in [&identity[..identity_len], &stats[..stats_len]] {
        if !text.is_empty() {
            items[count] = ListInfo::Text { text, label: None };
            count += 1;
        }
    }
    if tag_count != 0 {
        items[count] = ListInfo::Tags {
            items: &tag_values[..tag_count],
        };
        count += 1;
    }
    if count != 0 {
        let _ = list_info::append(out, n, req, &items[..count]);
    }
}
