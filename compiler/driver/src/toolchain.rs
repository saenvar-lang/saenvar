use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::diagnostics::DriverDiagnostic;
use crate::linker::run_tool;

pub const LLVM_VERSION: &str = "22.1.8";
const LLVM_PREFIX_ENV: &str = "LLVM_SYS_221_PREFIX";
const SDK_ROOT_ENV: &str = "SAENVAR_WINDOWS_SDK_ROOT";
const SDK_VERSION_ENV: &str = "SAENVAR_WINDOWS_SDK_VERSION";

#[derive(Clone, Debug)]
pub struct LocalToolchain {
    pub llvm_prefix: PathBuf,
    pub clang: PathBuf,
    pub linker: PathBuf,
    pub readobj: PathBuf,
    pub objdump: PathBuf,
    pub nm: PathBuf,
    pub llvm_dll: PathBuf,
}

#[derive(Clone, Debug)]
pub struct WindowsSdk {
    pub root: PathBuf,
    pub version: String,
    pub kernel32: PathBuf,
}

/// Resolves only the project-configured LLVM installation and checks all tool identities.
pub fn local_toolchain() -> Result<LocalToolchain, DriverDiagnostic> {
    let raw = env::var_os(LLVM_PREFIX_ENV).ok_or_else(|| {
        tool_error(format!(
            "{LLVM_PREFIX_ENV} is not configured; use tools/saenvar-env.ps1"
        ))
    })?;
    let configured = PathBuf::from(raw);
    let llvm_prefix = configured.canonicalize().map_err(|error| {
        tool_error(format!(
            "configured LLVM prefix `{}` cannot be resolved: {error}",
            configured.display()
        ))
    })?;
    if !llvm_prefix.is_dir() {
        return Err(tool_error("configured LLVM prefix is not a directory"));
    }
    let bin = llvm_prefix.join("bin");
    let clang = required_file(&bin.join("clang-cl.exe"), "clang-cl")?;
    let linker = required_file(&bin.join("lld-link.exe"), "lld-link")?;
    let readobj = required_file(&bin.join("llvm-readobj.exe"), "llvm-readobj")?;
    let objdump = required_file(&bin.join("llvm-objdump.exe"), "llvm-objdump")?;
    let nm = required_file(&bin.join("llvm-nm.exe"), "llvm-nm")?;
    let llvm_config = required_file(&bin.join("llvm-config.exe"), "llvm-config")?;
    let llvm_dll = required_file(&bin.join("LLVM-C.dll"), "LLVM-C.dll")?;

    verify_version(&llvm_config, "--version", LLVM_VERSION)?;
    for tool in [&clang, &linker, &readobj, &objdump, &nm] {
        verify_version(tool, "--version", LLVM_VERSION)?;
    }

    Ok(LocalToolchain {
        llvm_prefix,
        clang,
        linker,
        readobj,
        objdump,
        nm,
        llvm_dll,
    })
}

/// Resolves the explicitly selected SDK import library; no system search is performed.
pub fn windows_sdk() -> Result<WindowsSdk, DriverDiagnostic> {
    let raw_root = env::var_os(SDK_ROOT_ENV)
        .ok_or_else(|| tool_error(format!("{SDK_ROOT_ENV} is not configured")))?;
    let root = PathBuf::from(raw_root).canonicalize().map_err(|error| {
        tool_error(format!(
            "configured Windows SDK root cannot be resolved: {error}"
        ))
    })?;
    let version = env::var(SDK_VERSION_ENV)
        .map_err(|_| tool_error(format!("{SDK_VERSION_ENV} is not configured")))?;
    if version.is_empty()
        || !version
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte == b'.')
    {
        return Err(tool_error(
            "Windows SDK version contains invalid characters",
        ));
    }
    let kernel32 = required_file(
        &root.join("Lib").join(&version).join("um/x64/kernel32.lib"),
        "Windows SDK x64 kernel32.lib",
    )?;
    Ok(WindowsSdk {
        root,
        version,
        kernel32,
    })
}

fn required_file(path: &Path, name: &str) -> Result<PathBuf, DriverDiagnostic> {
    let canonical = path.canonicalize().map_err(|error| {
        tool_error(format!(
            "required {name} is unavailable at `{}`: {error}",
            path.display()
        ))
    })?;
    if !canonical.is_file() {
        return Err(tool_error(format!("required {name} is not a file")));
    }
    Ok(canonical)
}

fn verify_version(
    executable: &Path,
    argument: &str,
    expected: &str,
) -> Result<(), DriverDiagnostic> {
    let args = [OsString::from(argument)];
    let current_dir = executable.parent().unwrap_or(Path::new("."));
    let output = run_tool(
        executable,
        &args,
        current_dir,
        Duration::from_secs(5),
        "toolchain version check",
    )?;
    if output.timed_out || output.status != Some(0) {
        return Err(tool_error(format!(
            "version query failed or timed out for `{}` with status {:?}",
            executable.display(),
            output.status
        )));
    }
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if !text.contains(expected) {
        return Err(tool_error(format!(
            "tool `{}` does not report the required LLVM version {expected}",
            executable.display()
        )));
    }
    Ok(())
}

fn tool_error(message: impl Into<String>) -> DriverDiagnostic {
    DriverDiagnostic::error("SAEN-DRV-003", "toolchain preflight", message, None)
}

#[cfg(test)]
mod tests {
    #[test]
    fn windows_sdk_version_rejects_path_separators() {
        assert!(
            "10.0.26100.0"
                .bytes()
                .all(|byte| byte.is_ascii_digit() || byte == b'.')
        );
        assert!(
            !"10.0.26100.0/../x"
                .bytes()
                .all(|byte| byte.is_ascii_digit() || byte == b'.')
        );
    }
}
