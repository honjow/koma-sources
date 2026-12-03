#![cfg_attr(target_arch = "wasm32", no_std)]

extern crate alloc;

#[cfg(target_arch = "wasm32")]
mod description;
#[cfg(any(test, target_arch = "wasm32"))]
mod provider;
#[cfg(target_arch = "wasm32")]
mod runtime;
