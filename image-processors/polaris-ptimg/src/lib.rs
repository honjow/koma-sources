#![no_std]
extern crate alloc;
use alloc::{vec, vec::Vec};
use serde_json::Value;
#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;
// Public ptimg v1 rectangle protocol: Keiyoushi SpeedBinb PtImgDescrambler,
// fixed 8d597e1. Production output ABI requires sequential full-width rows.
#[link(wasm_import_module = "koma_image")]
extern "C" {
    fn width() -> i32;
    fn height() -> i32;
    fn config_len() -> i32;
    fn config_read(out: *mut u8, capacity: i32) -> i32;
    fn check_cancel() -> i32;
    fn read_region(x: i32, y: i32, w: i32, h: i32, out: *mut u8, capacity: i32) -> i32;
    fn output_create(w: i32, h: i32) -> i32;
    fn output_write(x: i32, y: i32, w: i32, h: i32, input: *const u8, length: i32) -> i32;
}
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}
#[no_mangle]
pub extern "C" fn koma_image_processor_abi() -> i32 {
    1
}
#[no_mangle]
pub extern "C" fn koma_image_process() -> i32 {
    if restore().is_some() {
        1
    } else {
        -1
    }
}
struct Tile {
    sx: usize,
    sy: usize,
    dx: usize,
    dy: usize,
    w: usize,
    h: usize,
}
fn pair(s: &str) -> Option<(usize, usize)> {
    let (a, b) = s.split_once(',')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}
fn tile(s: &str) -> Option<Tile> {
    let s = s.strip_prefix("i:")?;
    let (src, rest) = s.split_once('+')?;
    let (size, dst) = rest.split_once('>')?;
    let (sx, sy) = pair(src)?;
    let (w, h) = pair(size)?;
    let (dx, dy) = pair(dst)?;
    Some(Tile {
        sx,
        sy,
        dx,
        dy,
        w,
        h,
    })
}
fn restore() -> Option<()> {
    let n = usize::try_from(unsafe { config_len() }).ok()?;
    if n == 0 || n > 128 * 1024 {
        return None;
    };
    let mut raw = vec![0; n];
    if unsafe { config_read(raw.as_mut_ptr(), n as i32) } != n as i32 {
        return None;
    };
    let v: Value = serde_json::from_slice(&raw).ok()?;
    if v["mode"] != "ptimg" {
        return None;
    };
    let ow = usize::try_from(v["width"].as_u64()?).ok()?;
    let oh = usize::try_from(v["height"].as_u64()?).ok()?;
    let iw = usize::try_from(unsafe { width() }).ok()?;
    let ih = usize::try_from(unsafe { height() }).ok()?;
    if ow == 0 || oh == 0 || ow > 32768 || oh > 32768 || iw > 32768 || ih > 32768 {
        return None;
    };
    let coords = v["coords"].as_array()?;
    if coords.is_empty() || coords.len() > 4096 {
        return None;
    };
    let mut tiles = Vec::with_capacity(coords.len());
    for c in coords {
        let t = tile(c.as_str()?)?;
        if t.w == 0
            || t.h == 0
            || t.sx.checked_add(t.w)? > iw
            || t.sy.checked_add(t.h)? > ih
            || t.dx.checked_add(t.w)? > ow
            || t.dy.checked_add(t.h)? > oh
        {
            return None;
        };
        tiles.push(t);
    }
    if unsafe { output_create(ow as i32, oh as i32) } != 0 {
        return None;
    };
    let len = ow.checked_mul(4)?;
    let mut row = vec![0; len];
    let mut active = Vec::new();
    // Per-scanline selection preserves unequal, interleaved rectangle boundaries.
    for y in 0..oh {
        if unsafe { check_cancel() } != 0 {
            return None;
        };
        row.fill(0);
        active.clear();
        active.extend(tiles.iter().filter(|t| y >= t.dy && y < t.dy + t.h));
        active.sort_unstable_by_key(|t| t.dx);
        let mut covered = 0;
        for t in &active {
            if t.dx != covered {
                return None;
            };
            covered = covered.checked_add(t.w)?;
            let bytes = row.get_mut(t.dx * 4..covered * 4)?;
            if unsafe {
                read_region(
                    t.sx as i32,
                    (t.sy + y - t.dy) as i32,
                    t.w as i32,
                    1,
                    bytes.as_mut_ptr(),
                    bytes.len() as i32,
                )
            } != bytes.len() as i32
            {
                return None;
            };
        }
        if covered != ow {
            return None;
        };
        if unsafe { output_write(0, y as i32, ow as i32, 1, row.as_ptr(), len as i32) }
            != len as i32
        {
            return None;
        };
    }
    Some(())
}
