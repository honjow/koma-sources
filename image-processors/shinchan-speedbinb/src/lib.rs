#![no_std]
extern crate alloc;
use alloc::vec;
use serde_json::Value;
#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;
// Protocol reference: Keiyoushi 8d597e1, PtBinbDescramblerF (Apache-2.0).
// Only the verified F format is accepted; unsupported formats fail closed.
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
struct Key {
    cols: usize,
    rows: usize,
    pad: usize,
    data: alloc::vec::Vec<usize>,
}
struct Tile {
    sx: usize,
    sy: usize,
    dx: usize,
    dy: usize,
    w: usize,
    h: usize,
}
fn key(s: &str, sign: char) -> Option<Key> {
    let (cols, rest) = s.strip_prefix('=')?.split_once('-')?;
    let (rows, rest) = rest.split_once(sign)?;
    let (pad, data) = rest.split_once('-')?;
    let cols = cols.parse::<usize>().ok()?;
    let rows = rows.parse::<usize>().ok()?;
    let pad = pad.parse::<usize>().ok()?;
    if !(8..=32).contains(&cols)
        || !(8..=32).contains(&rows)
        || cols.checked_mul(rows)? > 64
        || pad > 32
    {
        return None;
    }
    let bytes = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let data = data
        .bytes()
        .map(|b| bytes.iter().position(|x| *x == b))
        .collect::<Option<alloc::vec::Vec<_>>>()?;
    if data.len() != cols + rows + cols * rows {
        return None;
    }
    let out = Key {
        cols,
        rows,
        pad,
        data,
    };
    // Lookup and permutation indices must be valid before any pixel operation.
    if out.data[..cols].iter().any(|n| *n >= rows)
        || out.data[cols..cols + rows].iter().any(|n| *n >= cols)
    {
        return None;
    }
    let mut seen = vec![false; cols * rows];
    for n in &out.data[cols + rows..] {
        if *n >= seen.len() || seen[*n] {
            return None;
        }
        seen[*n] = true;
    }
    Some(out)
}
fn copy(
    sx: usize,
    sy: usize,
    w: usize,
    h: usize,
    dx: usize,
    dy: usize,
    input_w: usize,
    input_h: usize,
    out_w: usize,
    out_h: usize,
) -> Option<()> {
    // Identity/thumbnail path only: the host accepts sequential full-width rows.
    if dx != 0
        || dy != 0
        || w != out_w
        || h != out_h
        || sx.checked_add(w)? > input_w
        || sy.checked_add(h)? > input_h
        || dx.checked_add(w)? > out_w
        || dy.checked_add(h)? > out_h
    {
        return None;
    }
    let len = w.checked_mul(4)?;
    if len == 0 || len > 128 * 1024 {
        return None;
    }
    let mut row = vec![0; len];
    for y in 0..h {
        if unsafe { check_cancel() } != 0 {
            return None;
        }
        if unsafe {
            read_region(
                sx as i32,
                (sy + y) as i32,
                w as i32,
                1,
                row.as_mut_ptr(),
                len as i32,
            )
        } != len as i32
        {
            return None;
        }
        if unsafe {
            output_write(
                dx as i32,
                (dy + y) as i32,
                w as i32,
                1,
                row.as_ptr(),
                len as i32,
            )
        } != len as i32
        {
            return None;
        }
    }
    Some(())
}
fn restore() -> Option<()> {
    let n = usize::try_from(unsafe { config_len() }).ok()?;
    if n == 0 || n > 8192 {
        return None;
    }
    let mut raw = vec![0; n];
    if unsafe { config_read(raw.as_mut_ptr(), n as i32) } != n as i32 {
        return None;
    }
    let v: Value = serde_json::from_slice(&raw).ok()?;
    if v["mode"] != "speedbinb_f" {
        return None;
    }
    let src = key(v["s"].as_str()?, '-')?;
    let dst = key(v["u"].as_str()?, '+')?;
    if src.cols != dst.cols || src.rows != dst.rows || src.pad != dst.pad {
        return None;
    }
    let (iw, ih) = (
        usize::try_from(unsafe { width() }).ok()?,
        usize::try_from(unsafe { height() }).ok()?,
    );
    if iw == 0 || ih == 0 || iw > 32768 || ih > 32768 {
        return None;
    }
    let (nx, ny, p) = (src.cols, src.rows, src.pad);
    let minw = 2 * nx * p;
    let minh = 2 * ny * p;
    // Same minimum-size rule as the public reader: thumbnails are unpermuted.
    if iw < 64 + minw || ih < 64 + minh || iw.checked_mul(ih)? < (320 + minw) * (320 + minh) {
        if unsafe { output_create(iw as i32, ih as i32) } != 0 {
            return None;
        }
        return copy(0, 0, iw, ih, 0, 0, iw, ih, iw, ih);
    }
    let (ow, oh) = (iw.checked_sub(minw)?, ih.checked_sub(minh)?);
    let pw = ow.div_ceil(nx);
    let ph = oh.div_ceil(ny);
    let rw = ow - (nx - 1) * pw;
    let rh = oh - (ny - 1) * ph;
    if unsafe { output_create(ow as i32, oh as i32) } != 0 {
        return None;
    }
    let adjust = |pos: usize, lookup: usize, rest: usize, normal: usize| -> isize {
        if lookup < pos {
            rest as isize - normal as isize
        } else {
            0
        }
    };
    let mut tiles = alloc::vec::Vec::with_capacity(nx * ny);
    for o in 0..nx * ny {
        let (x, y) = (o % nx, o / nx);
        let dest = dst.data[nx + ny + src.data[nx + ny + o]];
        let (dx, dy) = (dest % nx, dest / nx);
        let sx = p as isize + (x * (pw + 2 * p)) as isize + adjust(x, src.data[nx + y], rw, pw);
        let sy = p as isize + (y * (ph + 2 * p)) as isize + adjust(y, src.data[x], rh, ph);
        let tx = (dx * pw) as isize + adjust(dx, dst.data[nx + dy], rw, pw);
        let ty = (dy * ph) as isize + adjust(dy, dst.data[dx], rh, ph);
        let w = if src.data[nx + y] == x { rw } else { pw };
        let h = if src.data[x] == y { rh } else { ph };
        let tile = Tile {
            sx: usize::try_from(sx).ok()?,
            sy: usize::try_from(sy).ok()?,
            dx: usize::try_from(tx).ok()?,
            dy: usize::try_from(ty).ok()?,
            w,
            h,
        };
        if w == 0
            || h == 0
            || tile.sx.checked_add(w)? > iw
            || tile.sy.checked_add(h)? > ih
            || tile.dx.checked_add(w)? > ow
            || tile.dy.checked_add(h)? > oh
        {
            return None;
        }
        tiles.push(tile);
    }
    // Production WriteOutput requires x=0, width=ow, y=nextOutputRow.
    // Destination tile heights/starts differ between columns: select tiles for
    // each exact scanline, never assume a common row band (dst.data[dx]).
    let len = ow.checked_mul(4)?;
    let mut row = vec![0; len];
    let mut active = alloc::vec::Vec::with_capacity(nx);
    for out_y in 0..oh {
        if unsafe { check_cancel() } != 0 {
            return None;
        }
        row.fill(0);
        active.clear();
        active.extend(tiles.iter().filter(|t| out_y >= t.dy && out_y < t.dy + t.h));
        active.sort_unstable_by_key(|t| t.dx);
        let mut covered = 0;
        for tile in &active {
            // Contiguous intervals validate both complete coverage and no overlap.
            if tile.dx != covered {
                return None;
            }
            covered = covered.checked_add(tile.w)?;
            let pixels = row.get_mut(tile.dx * 4..covered * 4)?;
            if unsafe {
                read_region(
                    tile.sx as i32,
                    (tile.sy + out_y - tile.dy) as i32,
                    tile.w as i32,
                    1,
                    pixels.as_mut_ptr(),
                    pixels.len() as i32,
                )
            } != pixels.len() as i32
            {
                return None;
            }
        }
        if covered != ow {
            return None;
        }
        if unsafe { output_write(0, out_y as i32, ow as i32, 1, row.as_ptr(), len as i32) }
            != len as i32
        {
            return None;
        }
    }
    Some(())
}
