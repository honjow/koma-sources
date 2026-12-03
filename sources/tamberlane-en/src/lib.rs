#![cfg_attr(target_arch = "wasm32", no_std)]

extern crate alloc;

#[cfg(any(test, target_arch = "wasm32"))]
#[path = "../../single_work_archive.rs"]
mod archive;
#[cfg(any(test, target_arch = "wasm32"))]
mod provider;

#[cfg(target_arch = "wasm32")]
mod runtime;
