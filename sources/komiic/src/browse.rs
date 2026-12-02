//! Directory requests, including parameters from older clients.
use super::{gql_body_buf, json_object_member, strict_json};
use koma_source_sdk::json_utils::{append_json_escaped, write_bytes, write_usize};

const POPULAR: &[u8] = super::QUERY_POPULAR;
const LATEST: &[u8] = b"query recentUpdate($pagination: Pagination!) { comics: recentUpdate(pagination: $pagination) { id title description status imageUrl authors { id name } categories { id name } } }";
const FILTERED: &[u8] = b"query comicByCategories($categoryId: [ID!]!, $pagination: Pagination!) { comics: comicByCategories(categoryId: $categoryId, pagination: $pagination) { id title description status imageUrl authors { id name } categories { id name } } }";

pub fn feature(req: &[u8], name: &[u8]) -> bool {
    let Some(raw) = json_object_member(req, b"hostFeatures") else { return false };
    let raw = raw.trim_ascii();
    if raw.first() != Some(&b'[') || raw.last() != Some(&b']') { return false; }
    raw[1..raw.len()-1].split(|b| *b == b',').any(|item| {
        let item = item.trim_ascii();
        item.len() == name.len()+2 && item.first()==Some(&b'"') && item.last()==Some(&b'"') && &item[1..item.len()-1]==name
    })
}
fn scalar<'a>(obj: &'a [u8], key: &[u8]) -> Result<&'a [u8], ()> {
    let Some(v) = json_object_member(obj,key) else { return Ok(b"") };
    if v.len()<2 || v.first()!=Some(&b'"') || v.last()!=Some(&b'"') { return Err(()); }
    Ok(&v[1..v.len()-1])
}
fn category_array(raw: &[u8]) -> Result<usize, ()> {
    if !strict_json::valid(raw) || raw.first()!=Some(&b'[') || raw.last()!=Some(&b']') { return Err(()); }
    let inside=raw[1..raw.len()-1].trim_ascii();
    if inside.is_empty(){return Ok(0)}
    let mut count=0usize;
    for value in inside.split(|b|*b==b',') {
        let v=value.trim_ascii();
        if v.len()<3 || v.len()>18 || v.first()!=Some(&b'"') || v.last()!=Some(&b'"') || !v[1..v.len()-1].iter().all(u8::is_ascii_digit) || v[1..v.len()-1].iter().all(|b|*b==b'0') {return Err(())}
        count+=1;if count>128{return Err(())}
    }
    Ok(count)
}
// Requests always use provider PAGE_SIZE=30; App's limit=20 is a hint and
// cursor numbers refer to provider pages. Nonempty keyword search stays separate.
pub fn build_list(req:&[u8],page:usize)->Result<usize,()> {
    let args=json_object_member(req,b"args").unwrap_or(req);
    let listing=scalar(args,b"listingId")?;
    let latest=match listing {b""|b"popular"|b"listing:popular"=>false,b"latest"|b"listing:latest"=>true,_=>return Err(())};
    let filters=if feature(req,b"source_filter_scope_header_v1") {json_object_member(args,b"filters").unwrap_or(b"{}")}else{b"{}"};
    if !strict_json::valid(filters)||filters.first()!=Some(&b'{'){return Err(())}
    let categories=json_object_member(filters,b"categories").unwrap_or(b"[]");let cat_count=category_array(categories)?;
    let sort=scalar(filters,b"sort")?;
    if !matches!(sort,b""|b"DATE_UPDATED"|b"MONTH_VIEWS"|b"VIEWS"|b"FAVORITE_COUNT"){return Err(())}
    let status=scalar(filters,b"status")?;if !matches!(status,b""|b"ONGOING"|b"END"){return Err(())}
    let rating=scalar(filters,b"rating")?;if !matches!(rating,b""|b"0"|b"1"|b"2"|b"3"|b"4"|b"5"){return Err(())}
    let filtered=cat_count>0 || !sort.is_empty() || !status.is_empty() || !rating.is_empty();
    let query=if filtered{FILTERED}else if latest{LATEST}else{POPULAR};
    let order: &[u8]=if !sort.is_empty(){sort}else if filtered||latest{b"DATE_UPDATED"}else{b"MONTH_VIEWS"};
    let dst=gql_body_buf();let mut n=0;let offset=page.checked_sub(1).and_then(|v|v.checked_mul(30)).ok_or(())?;
    if !(write_bytes(dst,&mut n,br#"{"query":""#) && append_json_escaped(dst,&mut n,query)
      && write_bytes(dst,&mut n,br#"","variables":{"pagination":{"offset":"#) && write_usize(dst,&mut n,offset)
      && write_bytes(dst,&mut n,br#","orderBy":""#) && write_bytes(dst,&mut n,order)
      && write_bytes(dst,&mut n,br#"","status":""#) && write_bytes(dst,&mut n,status)
      && write_bytes(dst,&mut n,br#"","asc":false,"limit":30,"sexyLevel":"#)
      && write_bytes(dst,&mut n,if rating.is_empty(){b"null"}else{rating})
      && write_bytes(dst,&mut n,br#"},"categoryId":"#) && write_bytes(dst,&mut n,categories)
      && write_bytes(dst,&mut n,b"}}")) { return Err(()); }
    Ok(n)
}
