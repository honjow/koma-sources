#![cfg_attr(target_arch = "wasm32", no_std)]

extern crate alloc;

mod catalogue;

#[cfg(target_arch = "wasm32")]
mod runtime;
