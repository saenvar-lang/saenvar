#![forbid(unsafe_code)]

//! Initial Saenvar command-line compiler driver.

pub mod cli;
pub mod diagnostics;
pub mod entry_point;
pub mod linker;
pub mod pipeline;
pub mod startup;
pub mod toolchain;

pub use cli::{CliCommand, EmitKind, Optimization, ProgramKind, parse_args};
pub use entry_point::{EntryPoint, EntryResult, validate_entry_point};
pub use pipeline::{PreparedProgram, prepare_program};

/// Parses and executes one `saenvarc` invocation, returning the compiler process exit code.
pub fn run(args: impl IntoIterator<Item = std::ffi::OsString>) -> i32 {
    cli::run(args)
}
