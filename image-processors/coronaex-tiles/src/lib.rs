#![no_std]

extern crate alloc;
use alloc::vec;
use serde_json::Value;

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const GRID: i32 = 4;
const TILE_COUNT: usize = (GRID * GRID) as usize;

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

fn permutation() -> Option<[i32; TILE_COUNT]> {
    let size = unsafe { config_len() };
    let mut raw = [0u8; 512];
    if !(1..=raw.len() as i32).contains(&size)
        || unsafe { config_read(raw.as_mut_ptr(), size) } != size
    {
        return None;
    }
    let config: Value = serde_json::from_slice(&raw[..size as usize]).ok()?;
    if config["cols"].as_i64()? != i64::from(GRID) || config["rows"].as_i64()? != i64::from(GRID) {
        return None;
    }
    let values = config["order"].as_array()?;
    if values.len() != TILE_COUNT {
        return None;
    }
    let mut order = [0; TILE_COUNT];
    let mut seen = 0u16;
    for (dst, value) in order.iter_mut().zip(values) {
        let src = u32::try_from(value.as_u64()?).ok()?;
        let bit = 1u16.checked_shl(src)?;
        if seen & bit != 0 {
            return None;
        }
        seen |= bit;
        *dst = src as i32;
    }
    Some(order)
}

fn read_row(x: i32, y: i32, w: i32, out: &mut [u8]) -> Option<()> {
    let size = out.len() as i32;
    (unsafe { read_region(x, y, w, 1, out.as_mut_ptr(), size) } == size).then_some(())
}

fn restore() -> Option<()> {
    let order = permutation()?;
    let (w, h) = unsafe { (width(), height()) };
    if !(8..=32768).contains(&w) || !(8..=32768).contains(&h) {
        return None;
    }

    // ImageInterceptor aligns down to a multiple of eight before dividing the
    // grid. Pixels in the right and bottom margins keep their coordinates.
    let block_w = (w - w % 8) / GRID;
    let block_h = (h - h % 8) / GRID;
    let area_w = block_w * GRID;
    let area_h = block_h * GRID;
    if unsafe { output_create(w, h) } != 0 {
        return None;
    }
    let mut row = vec![0u8; (w * 4) as usize];
    for y in 0..h {
        if unsafe { check_cancel() } != 0 {
            return None;
        }
        if y >= area_h {
            read_row(0, y, w, &mut row)?;
        } else {
            let band = y / block_h;
            for col in 0..GRID {
                let src = order[(band * GRID + col) as usize];
                let src_x = (src % GRID) * block_w;
                let src_y = (src / GRID) * block_h + y % block_h;
                let begin = (col * block_w * 4) as usize;
                let end = begin + (block_w * 4) as usize;
                read_row(src_x, src_y, block_w, &mut row[begin..end])?;
            }
            if w > area_w {
                read_row(area_w, y, w - area_w, &mut row[(area_w * 4) as usize..])?;
            }
        }
        if unsafe { output_write(0, y, w, 1, row.as_ptr(), w * 4) } != w * 4 {
            return None;
        }
    }
    Some(())
}
