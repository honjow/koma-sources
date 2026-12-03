#![cfg_attr(target_arch = "wasm32", no_std)]
extern crate alloc;

#[cfg(any(test, target_arch = "wasm32"))]
mod description;
#[cfg(any(test, target_arch = "wasm32"))]
mod image;
#[cfg(target_arch = "wasm32")]
mod runtime;
#[cfg(any(test, target_arch = "wasm32"))]
#[path = "../../wordpress_comic_cursor.rs"]
mod wp_cursor;
