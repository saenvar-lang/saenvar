use std::ffi::OsString;
#[cfg(feature = "llvm")]
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
#[cfg(feature = "llvm")]
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(feature = "llvm")]
use saenvar_backend_llvm::LlvmBackend;
use saenvar_codegen::OptimizationLevel;
#[cfg(feature = "llvm")]
use saenvar_codegen::{CodegenBackend, CodegenRequest, Target};

use crate::diagnostics::DriverDiagnostic;
#[cfg(feature = "llvm")]
use crate::entry_point::EntryPoint;
use crate::pipeline::PreparedProgram;
#[cfg(feature = "llvm")]
use crate::startup::startup_source;
#[cfg(feature = "llvm")]
use crate::toolchain::{LocalToolchain, local_toolchain, windows_sdk};

#[cfg(feature = "llvm")]
const PROCESS_TIMEOUT: Duration = Duration::from_secs(30);
const CAPTURE_LIMIT: usize = 1024 * 1024;
#[cfg(feature = "llvm")]
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BuildKind {
    Object,
    Executable,
}

#[derive(Debug)]
pub struct ToolResult {
    pub status: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub timed_out: bool,
    pub output_truncated: bool,
}

pub fn build_artifact(
    program: &PreparedProgram,
    output: &Path,
    kind: BuildKind,
    optimization: OptimizationLevel,
) -> Result<(), DriverDiagnostic> {
    #[cfg(not(feature = "llvm"))]
    {
        let _ = (program, output, kind, optimization);
        Err(DriverDiagnostic::error(
            "SAEN-DRV-003",
            "backend preflight",
            "native object and executable generation require a driver built with the `llvm` feature",
            None,
        ))
    }
    #[cfg(feature = "llvm")]
    {
        validate_destination(output, Path::new(program.source.name()))?;
        let toolchain = local_toolchain()?;
        let sdk = if kind == BuildKind::Executable {
            Some(windows_sdk()?)
        } else {
            None
        };
        let workspace = TemporaryBuild::create(output)?;
        let object = workspace.path.join("saenvar-module.obj");
        emit_object(program, &toolchain, &object, optimization)?;

        match kind {
            BuildKind::Object => workspace.publish(&object),
            BuildKind::Executable => {
                let entry = program
                    .entry
                    .ok_or_else(|| linker_error("executable build has no validated entry point"))?;
                let sdk = sdk.expect("SDK was resolved for executable mode");
                link_executable(
                    &toolchain,
                    &sdk.kernel32,
                    entry,
                    &workspace,
                    &object,
                    optimization,
                )?;
                workspace.publish(&workspace.path.join("saenvar-program.exe"))
            }
        }
    }
}

#[cfg(feature = "llvm")]
fn emit_object(
    program: &PreparedProgram,
    toolchain: &LocalToolchain,
    object: &Path,
    optimization: OptimizationLevel,
) -> Result<(), DriverDiagnostic> {
    let backend = LlvmBackend::new();
    let capabilities = backend.capabilities().map_err(|error| {
        linker_error(format!("LLVM backend preflight failed: {}", error.message))
    })?;
    if capabilities.target != Target::WindowsX86_64Msvc
        || !capabilities.version.contains("22.1.8")
        || !loaded_llvm_path_matches(&capabilities.version, &toolchain.llvm_dll)
    {
        return Err(linker_error(format!(
            "loaded LLVM identity `{}` does not match configured DLL `{}`",
            capabilities.version,
            toolchain.llvm_dll.display()
        )));
    }
    let request = CodegenRequest {
        source: &program.source,
        module: &program.ir,
        target: Target::WindowsX86_64Msvc,
        optimization,
        object_path: object.to_path_buf(),
        unoptimized_ir_path: None,
        optimized_ir_path: None,
    };
    backend.emit(&request).map_err(|error| {
        DriverDiagnostic::error(
            "SAEN-DRV-003",
            "LLVM object emission",
            format!("LLVM backend failed ({:?}): {}", error.kind, error.message),
            error.span,
        )
    })?;
    let metadata = fs::metadata(object).map_err(|error| {
        linker_error(format!(
            "LLVM reported success without a readable object: {error}"
        ))
    })?;
    if !metadata.is_file() || metadata.len() == 0 {
        return Err(linker_error("LLVM emitted an empty or non-file object"));
    }
    Ok(())
}

#[cfg(feature = "llvm")]
fn loaded_llvm_path_matches(identity: &str, expected_dll: &Path) -> bool {
    let Some((_, loaded)) = identity.rsplit_once('(') else {
        return false;
    };
    let loaded = loaded.trim_end_matches(')').trim();
    normalize_windows_path(loaded) == normalize_windows_path(&expected_dll.to_string_lossy())
}

#[cfg(feature = "llvm")]
fn normalize_windows_path(path: &str) -> String {
    path.trim_start_matches("\\\\?\\")
        .replace('/', "\\")
        .to_ascii_lowercase()
}

#[cfg(feature = "llvm")]
fn link_executable(
    toolchain: &LocalToolchain,
    kernel32: &Path,
    entry: EntryPoint,
    workspace: &TemporaryBuild,
    object: &Path,
    optimization: OptimizationLevel,
) -> Result<(), DriverDiagnostic> {
    let startup_c = workspace.path.join("saenvar-startup.c");
    let startup_obj = workspace.path.join("saenvar-startup.obj");
    let executable = workspace.path.join("saenvar-program.exe");
    let symbol = saenvar_backend_llvm::private_symbol_name(entry.symbol);
    fs::write(&startup_c, startup_source(entry.result, &symbol))
        .map_err(|error| linker_error(format!("cannot write startup adapter: {error}")))?;

    let mut compiler_args = vec![
        OsString::from("--target=x86_64-pc-windows-msvc"),
        OsString::from("/nologo"),
        OsString::from("/c"),
        OsString::from("/TC"),
        OsString::from("/GS"),
        OsString::from("/Zl"),
    ];
    if optimization == OptimizationLevel::O2 {
        compiler_args.push(OsString::from("/O2"));
    } else {
        compiler_args.push(OsString::from("/Od"));
    }
    compiler_args.push(OsString::from(format!("/Fo{}", startup_obj.display())));
    compiler_args.push(startup_c.as_os_str().to_owned());
    let compile = run_tool(
        &toolchain.clang,
        &compiler_args,
        &workspace.path,
        PROCESS_TIMEOUT,
        "startup compilation",
    )?;
    ensure_success(&compile, "startup compilation", "SAEN-DRV-004")?;
    if !startup_obj.is_file() {
        return Err(linker_error("startup compiler did not create its object"));
    }

    let linker_args = vec![
        OsString::from("/nologo"),
        OsString::from("/machine:x64"),
        OsString::from("/subsystem:console"),
        OsString::from("/entry:saenvar_startup"),
        OsString::from("/nodefaultlib"),
        OsString::from("/dynamicbase"),
        OsString::from("/nxcompat"),
        OsString::from("/highentropyva"),
        OsString::from("/timestamp:0"),
        OsString::from(format!("/out:{}", executable.display())),
        object.as_os_str().to_owned(),
        startup_obj.as_os_str().to_owned(),
        kernel32.as_os_str().to_owned(),
    ];
    // Keep this array in one deterministic order; no shell parsing or ambient library search.
    let linked = run_tool(
        &toolchain.linker,
        &linker_args,
        &workspace.path,
        PROCESS_TIMEOUT,
        "PE linking",
    )?;
    ensure_success(&linked, "PE linking", "SAEN-DRV-004")?;
    if !executable.is_file() || fs::metadata(&executable).map_or(true, |meta| meta.len() == 0) {
        return Err(linker_error("linker did not produce a complete executable"));
    }
    inspect_executable(toolchain, &workspace.path, &executable)?;
    Ok(())
}

#[cfg(feature = "llvm")]
fn inspect_executable(
    toolchain: &LocalToolchain,
    current_dir: &Path,
    executable: &Path,
) -> Result<(), DriverDiagnostic> {
    let args = [
        OsString::from("--file-headers"),
        OsString::from("--sections"),
        OsString::from("--coff-imports"),
        executable.as_os_str().to_owned(),
    ];
    let inspected = run_tool(
        &toolchain.readobj,
        &args,
        current_dir,
        PROCESS_TIMEOUT,
        "PE inspection",
    )?;
    ensure_success(&inspected, "PE inspection", "SAEN-DRV-004")?;
    let text = String::from_utf8_lossy(&inspected.stdout).to_ascii_lowercase();
    if !text.contains("amd64") || !text.contains("windows_cui") {
        return Err(linker_error(
            "emitted PE has an unexpected architecture or subsystem",
        ));
    }
    if !text.contains("kernel32.dll") {
        return Err(linker_error(
            "emitted PE does not import the authorized kernel32 APIs",
        ));
    }
    for forbidden in [
        "llvm-c.dll",
        "vcruntime",
        "msvcp",
        "ucrtbase",
        "saenvar_test_entry",
    ] {
        if text.contains(forbidden) {
            return Err(linker_error(format!(
                "emitted PE contains an unexpected dependency or harness marker: {forbidden}"
            )));
        }
    }
    Ok(())
}

#[cfg(feature = "llvm")]
fn ensure_success(
    result: &ToolResult,
    stage: &'static str,
    code: &'static str,
) -> Result<(), DriverDiagnostic> {
    if result.timed_out {
        return Err(DriverDiagnostic::error(
            code,
            stage,
            "tool exceeded the 30 second timeout and was terminated",
            None,
        ));
    }
    if result.status != Some(0) {
        let stdout = String::from_utf8_lossy(&result.stdout);
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(DriverDiagnostic::error(
            code,
            stage,
            format!(
                "tool exited with status {:?}; stdout: {}; stderr: {}{}",
                result.status,
                bounded_message(&stdout),
                bounded_message(&stderr),
                if result.output_truncated {
                    " (captured output truncated)"
                } else {
                    ""
                }
            ),
            None,
        ));
    }
    Ok(())
}

#[cfg(feature = "llvm")]
fn bounded_message(text: &str) -> String {
    let flattened = text.lines().collect::<Vec<_>>().join(" | ");
    let mut chars = flattened.chars();
    let prefix = chars.by_ref().take(1200).collect::<String>();
    if chars.next().is_some() {
        format!("{prefix}…")
    } else {
        prefix
    }
}

pub fn run_tool(
    executable: &Path,
    args: &[OsString],
    current_dir: &Path,
    timeout: Duration,
    stage: &'static str,
) -> Result<ToolResult, DriverDiagnostic> {
    run_tool_with_path(executable, args, current_dir, timeout, stage, None)
}

/// Executes a generated program with a system-only DLL search path, excluding compiler tools.
pub fn run_native_program(
    executable: &Path,
    current_dir: &Path,
    timeout: Duration,
) -> Result<ToolResult, DriverDiagnostic> {
    let system_root = std::env::var_os("SystemRoot")
        .ok_or_else(|| linker_error("SystemRoot is unavailable for isolated program execution"))?;
    let system_path = PathBuf::from(system_root).join("System32");
    run_tool_with_path(
        executable,
        &[],
        current_dir,
        timeout,
        "native program execution",
        Some(system_path.as_os_str()),
    )
}

fn run_tool_with_path(
    executable: &Path,
    args: &[OsString],
    current_dir: &Path,
    timeout: Duration,
    stage: &'static str,
    path_override: Option<&std::ffi::OsStr>,
) -> Result<ToolResult, DriverDiagnostic> {
    let mut command = Command::new(executable);
    command
        .args(args)
        .current_dir(current_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(path) = path_override {
        command.env("PATH", path);
    }
    let mut child = command.spawn().map_err(|error| {
        DriverDiagnostic::error(
            "SAEN-DRV-003",
            stage,
            format!("cannot start `{}`: {error}", executable.display()),
            None,
        )
    })?;
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(linker_error("cannot capture tool stdout"));
    };
    let Some(stderr) = child.stderr.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(linker_error("cannot capture tool stderr"));
    };
    let out_reader = thread::Builder::new()
        .name("saenvar-tool-stdout".to_owned())
        .spawn(move || read_bounded(stdout))
        .map_err(|error| {
            let _ = child.kill();
            let _ = child.wait();
            linker_error(format!("cannot start stdout capture: {error}"))
        })?;
    let err_reader = match thread::Builder::new()
        .name("saenvar-tool-stderr".to_owned())
        .spawn(move || read_bounded(stderr))
    {
        Ok(reader) => reader,
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            let _ = out_reader.join();
            return Err(linker_error(format!(
                "cannot start stderr capture: {error}"
            )));
        }
    };

    let start = Instant::now();
    let (status, timed_out) = loop {
        match child.try_wait() {
            Ok(Some(status)) => break (status.code(), false),
            Ok(None) if start.elapsed() < timeout => thread::sleep(Duration::from_millis(10)),
            Ok(None) => {
                let _ = child.kill();
                let status = child.wait().ok().and_then(|status| status.code());
                break (status, true);
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = out_reader.join();
                let _ = err_reader.join();
                return Err(linker_error(format!(
                    "cannot observe tool process: {error}"
                )));
            }
        }
    };
    let (stdout, stdout_truncated) = out_reader
        .join()
        .map_err(|_| linker_error("stdout capture thread failed"))?
        .map_err(|error| linker_error(format!("cannot read tool stdout: {error}")))?;
    let (stderr, stderr_truncated) = err_reader
        .join()
        .map_err(|_| linker_error("stderr capture thread failed"))?
        .map_err(|error| linker_error(format!("cannot read tool stderr: {error}")))?;
    Ok(ToolResult {
        status,
        stdout,
        stderr,
        timed_out,
        output_truncated: stdout_truncated || stderr_truncated,
    })
}

fn read_bounded(mut reader: impl Read) -> std::io::Result<(Vec<u8>, bool)> {
    let mut output = Vec::new();
    let mut buffer = [0_u8; 8192];
    let mut truncated = false;
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        let room = CAPTURE_LIMIT.saturating_sub(output.len());
        let retained = room.min(count);
        if retained > 0 {
            output.extend_from_slice(&buffer[..retained]);
        }
        truncated |= retained < count;
    }
    Ok((output, truncated))
}

#[cfg(feature = "llvm")]
fn validate_destination(output: &Path, source: &Path) -> Result<(), DriverDiagnostic> {
    let parent = output
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|error| {
        output_error(format!(
            "cannot create output directory `{}`: {error}",
            parent.display()
        ))
    })?;
    let canonical_parent = parent
        .canonicalize()
        .map_err(|error| output_error(format!("cannot resolve output directory: {error}")))?;
    let name = output
        .file_name()
        .ok_or_else(|| output_error("output path has no file name"))?;
    let destination = canonical_parent.join(name);
    if destination.exists() {
        return Err(output_error(format!(
            "output `{}` already exists; refusing to overwrite it",
            destination.display()
        )));
    }
    let canonical_source = source
        .canonicalize()
        .map_err(|error| output_error(format!("cannot resolve input source path: {error}")))?;
    if destination == canonical_source {
        return Err(output_error("output path aliases the source file"));
    }
    Ok(())
}

#[cfg(feature = "llvm")]
struct TemporaryBuild {
    path: PathBuf,
    destination: PathBuf,
}

#[cfg(feature = "llvm")]
impl TemporaryBuild {
    fn create(output: &Path) -> Result<Self, DriverDiagnostic> {
        let parent = output
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let parent = parent
            .canonicalize()
            .map_err(|error| output_error(format!("cannot resolve output directory: {error}")))?;
        let name = output
            .file_name()
            .ok_or_else(|| output_error("output path has no file name"))?;
        let destination = parent.join(name);
        for _ in 0..64 {
            let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let candidate = parent.join(format!(".saenvarc-{}-{id}", std::process::id()));
            match fs::create_dir(&candidate) {
                Ok(()) => {
                    return Ok(Self {
                        path: candidate,
                        destination,
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(output_error(format!(
                        "cannot create private build directory: {error}"
                    )));
                }
            }
        }
        Err(output_error(
            "could not allocate a unique private build directory",
        ))
    }

    fn publish(&self, artifact: &Path) -> Result<(), DriverDiagnostic> {
        if self.destination.exists() {
            return Err(output_error(format!(
                "output `{}` appeared during compilation; refusing to overwrite it",
                self.destination.display()
            )));
        }
        fs::rename(artifact, &self.destination)
            .map_err(|error| output_error(format!("cannot publish completed output: {error}")))
    }
}

#[cfg(feature = "llvm")]
impl Drop for TemporaryBuild {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[cfg(feature = "llvm")]
fn output_error(message: impl Into<String>) -> DriverDiagnostic {
    DriverDiagnostic::error("SAEN-DRV-005", "output management", message, None)
}

fn linker_error(message: impl Into<String>) -> DriverDiagnostic {
    DriverDiagnostic::error("SAEN-DRV-004", "linking", message, None)
}

#[cfg(all(test, feature = "llvm"))]
mod tests {
    use super::{TemporaryBuild, ToolResult, ensure_success, validate_destination};

    #[test]
    fn output_collision_is_rejected_without_touching_existing_file() {
        let root = std::env::temp_dir().join(format!("saenvar-driver-test-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("test temp directory");
        let source = root.join("input.sae");
        let output = root.join("existing.obj");
        std::fs::write(&source, "source").expect("source");
        std::fs::write(&output, "old").expect("existing output");
        assert!(validate_destination(&output, &source).is_err());
        assert_eq!(std::fs::read(&output).expect("still exists"), b"old");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn temporary_build_publishes_only_its_own_file() {
        let root =
            std::env::temp_dir().join(format!("saenvar-driver-publish-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("test temp directory");
        let destination = root.join("result.obj");
        let temporary = TemporaryBuild::create(&destination).expect("temporary workspace");
        let temporary_path = temporary.path.clone();
        let artifact = temporary.path.join("created.obj");
        std::fs::write(&artifact, b"object").expect("artifact");
        temporary.publish(&artifact).expect("publish");
        assert_eq!(std::fs::read(&destination).expect("published"), b"object");
        drop(temporary);
        assert!(!temporary_path.exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn failed_link_result_is_rejected_with_the_linker_diagnostic() {
        let result = ToolResult {
            status: Some(1),
            stdout: b"unresolved symbol".to_vec(),
            stderr: Vec::new(),
            timed_out: false,
            output_truncated: false,
        };
        let error = ensure_success(&result, "PE linking", "SAEN-DRV-004")
            .expect_err("failed linker must not be accepted");
        assert_eq!(error.code, "SAEN-DRV-004");
        assert!(error.message.contains("unresolved symbol"));
    }

    #[test]
    fn failed_build_cleanup_keeps_final_output_absent() {
        let root = std::env::temp_dir().join(format!(
            "saenvar-driver-failed-build-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).expect("test temp directory");
        let destination = root.join("result.exe");
        let temporary = TemporaryBuild::create(&destination).expect("temporary workspace");
        let temporary_path = temporary.path.clone();
        std::fs::write(temporary.path.join("partial.exe"), b"partial")
            .expect("write private partial file");
        drop(temporary);
        assert!(!destination.exists());
        assert!(!temporary_path.exists());
        let _ = std::fs::remove_dir_all(root);
    }
}
