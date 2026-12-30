// Supplemental native regression probe; this is not an official conformance fixture.
#![cfg(all(feature = "llvm", target_os = "windows", target_arch = "x86_64"))]

use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use saenvar_backend_llvm::{LlvmBackend, private_symbol_name};
use saenvar_codegen::{CodegenBackend, CodegenRequest, OptimizationLevel, Target};
use saenvar_ir::lower;
use saenvar_lexer::{Source, tokenize};
use saenvar_parser::parse;
use saenvar_sema::analyze;
use saenvar_types::{PointerWidth, TargetProperties, check_types};

#[test]
fn runtime_i8_add_receives_dynamic_harness_arguments() {
    const SOURCE: &str = "fn add_one(x: i8) -> i8 { return x + 1; }";

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let evidence_root = root.join("target/phase18_5");
    let run_stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let evidence_dir = reserve_unique_directory(
        &evidence_root,
        &format!("runtime-i8-add-{}-{run_stamp}", std::process::id()),
    )
    .expect("reserve unique isolated evidence directory");

    let source_path = evidence_dir.join("runtime_add_one.sae");
    fs::write(&source_path, SOURCE).expect("save exact Saenvar source");
    let source = Source::from_bytes("PH18-RUNTIME-I8-ADD", SOURCE.as_bytes().to_vec())
        .expect("construct source");
    let lexical = tokenize(&source);
    assert!(!lexical.has_errors(), "{:?}", lexical.diagnostics);
    let parsed = parse(&source, &lexical.tokens);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let semantic = analyze(&source, &lexical, &parsed);
    assert!(!semantic.has_errors(), "{:?}", semantic.diagnostics);
    let typed = check_types(
        &source,
        &lexical,
        &parsed,
        &semantic,
        TargetProperties::new(PointerWidth::Bits64),
    );
    assert!(typed.is_success(), "{:?}", typed.diagnostics);
    let module = lower(&source, &lexical, &parsed, &semantic, &typed)
        .expect("valid function module lowers to verified Core IR");

    let add_one = module
        .functions
        .iter()
        .find(|function| function.name == "add_one")
        .expect("add_one function is present");
    let symbol = private_symbol_name(add_one.symbol);
    let object = evidence_dir.join("runtime_add_one.obj");
    let raw_ir = evidence_dir.join("runtime_add_one.raw.ll");
    LlvmBackend::new()
        .emit(&CodegenRequest {
            source: &source,
            module: &module,
            target: Target::WindowsX86_64Msvc,
            optimization: OptimizationLevel::O0,
            object_path: object.clone(),
            unoptimized_ir_path: Some(raw_ir),
            optimized_ir_path: None,
        })
        .expect("emit O0 object from the validated module");

    let llvm_prefix = PathBuf::from(
        std::env::var_os("LLVM_SYS_221_PREFIX")
            .expect("isolated launch must provide verified LLVM prefix"),
    );
    let clang = llvm_prefix.join("bin/clang-cl.exe");
    let lld = llvm_prefix.join("bin/lld-link.exe");
    let sdk_root = PathBuf::from(
        std::env::var_os("SAENVAR_WINDOWS_SDK_ROOT")
            .expect("isolated launch must provide SDK root"),
    );
    let sdk_version = std::env::var("SAENVAR_WINDOWS_SDK_VERSION")
        .expect("isolated launch must provide SDK version");
    let kernel32 = sdk_root.join(format!("Lib/{sdk_version}/um/x64/kernel32.lib"));
    for tool in [&clang, &lld, &kernel32] {
        assert!(
            tool.is_file(),
            "required tool is absent: {}",
            tool.display()
        );
    }

    // The private backend signature puts the result pointer before typed arguments.
    // The two i8 inputs are supplied by this separately compiled caller at runtime.
    let harness_source = evidence_dir.join("runtime_add_one_harness.c");
    let c_text = r#"
__declspec(dllimport) __declspec(noreturn) void __stdcall ExitProcess(unsigned int);
__declspec(dllimport) void *__stdcall GetStdHandle(unsigned long);
__declspec(dllimport) int __stdcall WriteFile(void *, const void *, unsigned long, unsigned long *, void *);
static void write_bytes(const void *data, unsigned long size) {
    unsigned long written = 0;
    (void)WriteFile(GetStdHandle((unsigned long)-11), data, size, &written, 0);
}
extern int SAENVAR_SYMBOL(signed char *out_value, signed char argument);
void saenvar_test_entry(void) {
    signed char result = (signed char)0x55;
    int normal_status = SAENVAR_SYMBOL(&result, (signed char)126);
    if (normal_status != 0 || result != (signed char)127) ExitProcess(21u);

    result = (signed char)0x55;
    int failure_status = SAENVAR_SYMBOL(&result, (signed char)127);
    if (failure_status != 1 || result != (signed char)0x55) ExitProcess(22u);

    static const char observed[] =
        "normal: status=0 value=127; overflow: status=1 ArithmeticFailure; result sentinel unchanged\n";
    write_bytes(observed, (unsigned long)(sizeof(observed) - 1u));
    ExitProcess(0u);
}
"#
    .replace("SAENVAR_SYMBOL", &symbol);
    fs::write(&harness_source, c_text).expect("write isolated C caller");

    let harness_object = evidence_dir.join("runtime_add_one_harness.obj");
    let mut compile_command = Command::new(&clang);
    compile_command
        .args([
            "--target=x86_64-pc-windows-msvc",
            "/nologo",
            "/c",
            "/GS-",
            "/Zl",
        ])
        .arg(format!("/Fo{}", harness_object.display()))
        .arg(&harness_source);
    let compile =
        run_bounded(&mut compile_command, Duration::from_secs(30)).expect("launch clang-cl");
    assert_tool_success(&compile, "clang-cl");

    let executable = evidence_dir.join("runtime_add_one_harness.exe");
    let mut link_command = Command::new(&lld);
    link_command
        .args([
            "/nologo",
            "/subsystem:console",
            "/entry:saenvar_test_entry",
            "/nodefaultlib",
            "/machine:x64",
        ])
        .arg(format!("/out:{}", executable.display()))
        .arg(&harness_object)
        .arg(&object)
        .arg(&kernel32);
    let link = run_bounded(&mut link_command, Duration::from_secs(30)).expect("launch lld-link");
    assert_tool_success(&link, "lld-link");

    let mut run_command = Command::new(&executable);
    let run = run_bounded(&mut run_command, Duration::from_secs(5))
        .expect("launch isolated native harness");
    assert!(
        !run.timed_out,
        "native harness timed out; {}",
        diagnostic_output(&run)
    );
    assert_eq!(
        run.status.code(),
        Some(0),
        "native harness failed; {}",
        diagnostic_output(&run)
    );
    assert!(!run.stdout.truncated, "native harness stdout was truncated");
    let observed = String::from_utf8(run.stdout.bytes).expect("UTF-8 harness observation");
    assert_eq!(
        observed,
        "normal: status=0 value=127; overflow: status=1 ArithmeticFailure; result sentinel unchanged\n"
    );
    println!("evidence_dir={}", evidence_dir.display());
    println!("observed={}", observed.trim_end());
}

#[test]
fn evidence_directory_reservation_does_not_overwrite_existing_output() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join("target/phase18_5/reservation-regression");
    let run_stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let stem = format!("collision-probe-{}-{run_stamp}", std::process::id());
    let first = reserve_unique_directory(&root, &stem).expect("reserve first path");
    let marker = first.join("preserve-me.txt");
    fs::write(&marker, b"existing evidence").expect("write existing marker");

    let second = reserve_unique_directory(&root, &stem).expect("reserve second path");

    assert_ne!(
        first, second,
        "a second run must receive a distinct directory"
    );
    assert_eq!(
        fs::read(marker).expect("read original marker"),
        b"existing evidence",
        "reserving another path must preserve existing evidence"
    );
}

const BOUNDED_CHILD_MODE: &str = "SAENVAR_PHASE_18_5_BOUNDED_CHILD_MODE";
const PIPE_PROBE_BYTES: usize = 2 * 1024 * 1024;
const TIMEOUT_PROBE_BYTES: usize = 256 * 1024;

#[test]
fn bounded_child_output_is_drained_and_timeout_terminates_child() {
    let test_exe = std::env::current_exe().expect("current integration test executable");
    let mut normal_command = Command::new(&test_exe);
    normal_command
        .args(["--nocapture", "--exact", "bounded_output_test_child"])
        .env(BOUNDED_CHILD_MODE, "normal");
    let normal = run_bounded(&mut normal_command, Duration::from_secs(10))
        .expect("launch normal pipe-drain child");
    assert!(!normal.timed_out, "normal pipe-drain child timed out");
    assert!(normal.status.success(), "normal pipe-drain child failed");
    assert_eq!(normal.stdout.bytes.len(), MAX_CAPTURED_STREAM_BYTES);
    assert_eq!(normal.stderr.bytes.len(), MAX_CAPTURED_STREAM_BYTES);
    assert!(
        normal.stdout.truncated,
        "stdout capture limit was not enforced"
    );
    assert!(
        normal.stderr.truncated,
        "stderr capture limit was not enforced"
    );

    let mut failing_command = Command::new(&test_exe);
    failing_command
        .args(["--nocapture", "--exact", "bounded_output_test_child"])
        .env(BOUNDED_CHILD_MODE, "failure");
    let failing = run_bounded(&mut failing_command, Duration::from_secs(10))
        .expect("launch failing diagnostic child");
    assert!(!failing.timed_out, "diagnostic child timed out");
    assert_eq!(failing.status.code(), Some(17));
    assert!(
        diagnostic_text(&failing.stderr).contains("intentional child failure"),
        "child failure diagnostic was lost: {}",
        diagnostic_text(&failing.stderr)
    );

    let mut timeout_command = Command::new(test_exe);
    timeout_command
        .args(["--nocapture", "--exact", "bounded_output_test_child"])
        .env(BOUNDED_CHILD_MODE, "timeout");
    let timeout_started = Instant::now();
    let timed_out = run_bounded(&mut timeout_command, Duration::from_secs(3))
        .expect("launch timeout pipe-drain child");
    assert!(
        timeout_started.elapsed() < Duration::from_secs(15),
        "timeout cleanup exceeded the bounded test window"
    );
    assert!(timed_out.timed_out, "sleeping child should time out");
    assert!(
        !timed_out.status.success(),
        "killed timeout child must not report success"
    );
    assert!(
        timed_out.stdout.bytes.len() >= TIMEOUT_PROBE_BYTES,
        "timed-out child's stdout was not drained"
    );
    assert!(
        timed_out.stderr.bytes.len() >= TIMEOUT_PROBE_BYTES,
        "timed-out child's stderr was not drained"
    );
}

#[test]
fn bounded_output_test_child() {
    let Some(mode) = std::env::var_os(BOUNDED_CHILD_MODE) else {
        return;
    };
    if mode == "failure" {
        eprintln!("intentional child failure");
    }
    let size = if mode == "timeout" {
        TIMEOUT_PROBE_BYTES
    } else {
        PIPE_PROBE_BYTES
    };
    let payload = vec![b'x'; size];
    std::io::stdout()
        .lock()
        .write_all(&payload)
        .expect("write child stdout payload");
    std::io::stderr()
        .lock()
        .write_all(&payload)
        .expect("write child stderr payload");
    if mode == "failure" {
        std::process::exit(17);
    }
    if mode == "timeout" {
        thread::sleep(Duration::from_secs(30));
    }
}

fn reserve_unique_directory(root: &std::path::Path, stem: &str) -> io::Result<PathBuf> {
    fs::create_dir_all(root)?;
    for suffix in 0..128_u32 {
        let candidate = root.join(format!("{stem}-{suffix}"));
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!("could not reserve a unique evidence directory for {stem}"),
    ))
}

const MAX_CAPTURED_STREAM_BYTES: usize = 1024 * 1024;

struct CapturedStream {
    bytes: Vec<u8>,
    truncated: bool,
}

struct BoundedOutput {
    status: ExitStatus,
    stdout: CapturedStream,
    stderr: CapturedStream,
    timed_out: bool,
}

fn run_bounded(command: &mut Command, timeout: Duration) -> io::Result<BoundedOutput> {
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let started = Instant::now();
    let mut child: Child = command.spawn()?;

    let stdout = match child.stdout.take() {
        Some(stdout) => stdout,
        None => {
            terminate_direct_child(&mut child)?;
            return Err(io::Error::other("child stdout pipe was not created"));
        }
    };
    let stderr = match child.stderr.take() {
        Some(stderr) => stderr,
        None => {
            terminate_direct_child(&mut child)?;
            return Err(io::Error::other("child stderr pipe was not created"));
        }
    };
    let stdout_reader = match thread::Builder::new()
        .name("saenvar-child-stdout-drain".to_owned())
        .spawn(move || drain_capped(stdout))
    {
        Ok(reader) => reader,
        Err(error) => {
            terminate_direct_child(&mut child)?;
            return Err(error);
        }
    };
    let stderr_reader = match thread::Builder::new()
        .name("saenvar-child-stderr-drain".to_owned())
        .spawn(move || drain_capped(stderr))
    {
        Ok(reader) => reader,
        Err(error) => {
            terminate_direct_child(&mut child)?;
            let _ = stdout_reader.join();
            return Err(error);
        }
    };

    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Err(error) => {
                terminate_direct_child(&mut child)?;
                let _ = stdout_reader.join();
                let _ = stderr_reader.join();
                return Err(error);
            }
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < timeout => thread::sleep(Duration::from_millis(10)),
            Ok(None) => {
                timed_out = true;
                break terminate_direct_child(&mut child)?;
            }
        }
    };
    let stdout_result = join_capture(stdout_reader, "stdout");
    let stderr_result = join_capture(stderr_reader, "stderr");
    let stdout = stdout_result?;
    let stderr = stderr_result?;
    Ok(BoundedOutput {
        status,
        stdout,
        stderr,
        timed_out,
    })
}

fn terminate_direct_child(child: &mut Child) -> io::Result<ExitStatus> {
    match child.kill() {
        Ok(()) => child.wait(),
        Err(kill_error) => match child.try_wait()? {
            Some(status) => Ok(status),
            None => Err(io::Error::new(
                kill_error.kind(),
                format!("failed to terminate child after kill error: {kill_error}"),
            )),
        },
    }
}

fn drain_capped(mut stream: impl Read) -> io::Result<CapturedStream> {
    let mut bytes = Vec::new();
    let mut truncated = false;
    let mut buffer = [0_u8; 8192];
    loop {
        let read = stream.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        let remaining = MAX_CAPTURED_STREAM_BYTES.saturating_sub(bytes.len());
        let retained = read.min(remaining);
        bytes.extend_from_slice(&buffer[..retained]);
        truncated |= retained < read;
    }
    Ok(CapturedStream { bytes, truncated })
}

fn join_capture(
    reader: thread::JoinHandle<io::Result<CapturedStream>>,
    stream_name: &str,
) -> io::Result<CapturedStream> {
    reader
        .join()
        .map_err(|_| io::Error::other(format!("child {stream_name} reader thread panicked")))?
}

fn diagnostic_text(stream: &CapturedStream) -> String {
    let text = String::from_utf8_lossy(&stream.bytes);
    if stream.truncated {
        format!("{text}\n[diagnostic capture truncated at {MAX_CAPTURED_STREAM_BYTES} bytes]")
    } else {
        text.into_owned()
    }
}

fn assert_tool_success(output: &BoundedOutput, name: &str) {
    assert!(
        !output.timed_out,
        "{name} timed out; {}",
        diagnostic_output(output)
    );
    assert!(
        output.status.success(),
        "{name} failed with {:?}; {}",
        output.status.code(),
        diagnostic_output(output)
    );
}

fn diagnostic_output(output: &BoundedOutput) -> String {
    format!(
        "stdout:\n{}\nstderr:\n{}",
        diagnostic_text(&output.stdout),
        diagnostic_text(&output.stderr)
    )
}
