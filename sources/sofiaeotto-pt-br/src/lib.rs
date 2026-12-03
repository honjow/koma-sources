#![cfg_attr(target_arch = "wasm32", no_std)]

extern crate alloc;

#[cfg(any(test, target_arch = "wasm32"))]
mod feed;
#[cfg(target_arch = "wasm32")]
mod runtime;
