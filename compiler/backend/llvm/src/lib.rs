#![deny(unsafe_code)]

//! Optional direct LLVM C API backend. LLVM FFI is confined to `ffi`.

#[cfg(feature = "llvm")]
#[allow(unsafe_code)]
mod ffi;

#[cfg(feature = "llvm")]
mod lowering;

#[cfg(feature = "llvm")]
pub use lowering::{LlvmBackend, private_symbol_name};

pub use saenvar_codegen as codegen_contract;

/// Reports whether the optional LLVM integration was compiled into this crate.
#[must_use]
pub const fn is_llvm_enabled() -> bool {
    cfg!(feature = "llvm")
}
