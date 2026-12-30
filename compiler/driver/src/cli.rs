use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;

use saenvar_codegen::OptimizationLevel;

use crate::diagnostics::{DriverDiagnostic, render_driver};
use crate::linker::{BuildKind, build_artifact};
use crate::pipeline::prepare_program;

const TARGET: &str = "x86_64-pc-windows-msvc";
const USAGE: &str = "Usage:\n  saenvarc --help\n  saenvarc --version\n  saenvarc check <source> [--kind module|executable] [--target x86_64-pc-windows-msvc]\n  saenvarc build <source> -o <output> [--emit exe|obj] [-O0|-O2] [--target x86_64-pc-windows-msvc]\n";
const CHECK_USAGE: &str = "Usage:\n  saenvarc check <source> [--kind module|executable] [--target x86_64-pc-windows-msvc]\n\nChecks one source file without emitting an artifact. The kind defaults to module. Executable kind also validates the executable entry point. The only accepted target is x86_64-pc-windows-msvc. This command works without LLVM.\n";
const BUILD_USAGE: &str = "Usage:\n  saenvarc build <source> -o <output> [--emit exe|obj] [-O0|-O2] [--target x86_64-pc-windows-msvc]\n\nBuilds a native object or executable. The output path is required; emit defaults to exe and optimization defaults to O0. Executable output requires a valid executable entry point; object output accepts a module. The only accepted target is x86_64-pc-windows-msvc. Native output requires an LLVM-enabled compiler and its matching LLVM-C.dll.\n";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HelpTopic {
    General,
    Check,
    Build,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ParsedCommand {
    Help(HelpTopic),
    Version,
    Check {
        input: PathBuf,
        kind: ProgramKind,
    },
    Build {
        input: PathBuf,
        output: PathBuf,
        emit: EmitKind,
        optimization: Optimization,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProgramKind {
    Module,
    Executable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EmitKind {
    Object,
    Executable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Optimization {
    O0,
    O2,
}

impl Optimization {
    const fn backend(self) -> OptimizationLevel {
        match self {
            Self::O0 => OptimizationLevel::O0,
            Self::O2 => OptimizationLevel::O2,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CliCommand {
    Help,
    Version,
    Check {
        input: PathBuf,
        kind: ProgramKind,
    },
    Build {
        input: PathBuf,
        output: PathBuf,
        emit: EmitKind,
        optimization: Optimization,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliParseError {
    pub message: String,
}

/// Parses the small, dependency-free `saenvarc` command line.
pub fn parse_args(args: impl IntoIterator<Item = OsString>) -> Result<CliCommand, CliParseError> {
    parse_command(args).map(|command| match command {
        ParsedCommand::Help(_) => CliCommand::Help,
        ParsedCommand::Version => CliCommand::Version,
        ParsedCommand::Check { input, kind } => CliCommand::Check { input, kind },
        ParsedCommand::Build {
            input,
            output,
            emit,
            optimization,
        } => CliCommand::Build {
            input,
            output,
            emit,
            optimization,
        },
    })
}

fn parse_command(args: impl IntoIterator<Item = OsString>) -> Result<ParsedCommand, CliParseError> {
    let args = args.into_iter().collect::<Vec<_>>();
    if args.len() > 256 {
        return Err(usage_error("too many command-line arguments"));
    }
    if args.is_empty() {
        return Ok(ParsedCommand::Help(HelpTopic::General));
    }
    if args[0] == "--help" || args[0] == "-h" {
        return Ok(ParsedCommand::Help(HelpTopic::General));
    }
    if args[0] == "--version" || args[0] == "-V" {
        return Ok(ParsedCommand::Version);
    }
    let command = args[0]
        .to_str()
        .ok_or_else(|| usage_error("command name is not valid Unicode"))?;
    match command {
        "check" if args.get(1).is_some_and(is_help_argument) => {
            Ok(ParsedCommand::Help(HelpTopic::Check))
        }
        "build" if args.get(1).is_some_and(is_help_argument) => {
            Ok(ParsedCommand::Help(HelpTopic::Build))
        }
        "check" => parse_check(&args[1..]).map(ParsedCommand::from),
        "build" => parse_build(&args[1..]).map(ParsedCommand::from),
        _ => Err(usage_error(format!("unknown command `{command}`"))),
    }
}

fn is_help_argument(argument: &OsString) -> bool {
    argument == "--help" || argument == "-h"
}

impl From<CliCommand> for ParsedCommand {
    fn from(command: CliCommand) -> Self {
        match command {
            CliCommand::Help => Self::Help(HelpTopic::General),
            CliCommand::Version => Self::Version,
            CliCommand::Check { input, kind } => Self::Check { input, kind },
            CliCommand::Build {
                input,
                output,
                emit,
                optimization,
            } => Self::Build {
                input,
                output,
                emit,
                optimization,
            },
        }
    }
}

fn parse_check(args: &[OsString]) -> Result<CliCommand, CliParseError> {
    let input = args
        .first()
        .filter(|arg| !arg.to_string_lossy().starts_with('-'))
        .ok_or_else(|| usage_error("check requires one source path"))?
        .clone();
    let mut kind = ProgramKind::Module;
    let mut saw_kind = false;
    let mut saw_target = false;
    let mut cursor = 1;
    while cursor < args.len() {
        match args[cursor].to_str() {
            Some("--kind") => {
                if saw_kind {
                    return Err(usage_error("--kind may be specified only once"));
                }
                saw_kind = true;
                cursor += 1;
                let value = args
                    .get(cursor)
                    .and_then(|value| value.to_str())
                    .ok_or_else(|| usage_error("--kind requires module or executable"))?;
                kind = match value {
                    "module" => ProgramKind::Module,
                    "executable" => ProgramKind::Executable,
                    _ => return Err(usage_error("--kind must be module or executable")),
                };
            }
            Some("--target") => {
                if saw_target {
                    return Err(usage_error("--target may be specified only once"));
                }
                saw_target = true;
                cursor += 1;
                let value = args
                    .get(cursor)
                    .and_then(|value| value.to_str())
                    .ok_or_else(|| usage_error("--target requires a target triple"))?;
                if value != TARGET {
                    return Err(usage_error(format!(
                        "unsupported target `{value}`; only {TARGET} is available"
                    )));
                }
            }
            Some(option) => return Err(usage_error(format!("unknown check option `{option}`"))),
            None => return Err(usage_error("check option is not valid Unicode")),
        }
        cursor += 1;
    }
    Ok(CliCommand::Check {
        input: PathBuf::from(input),
        kind,
    })
}

fn parse_build(args: &[OsString]) -> Result<CliCommand, CliParseError> {
    let input = args
        .first()
        .filter(|arg| !arg.to_string_lossy().starts_with('-'))
        .ok_or_else(|| usage_error("build requires one source path"))?
        .clone();
    let mut output = None;
    let mut emit = EmitKind::Executable;
    let mut optimization = Optimization::O0;
    let mut saw_emit = false;
    let mut saw_optimization = false;
    let mut saw_target = false;
    let mut cursor = 1;
    while cursor < args.len() {
        match args[cursor].to_str() {
            Some("-o") => {
                if output.is_some() {
                    return Err(usage_error("-o may be specified only once"));
                }
                cursor += 1;
                let path = args
                    .get(cursor)
                    .filter(|path| !path.to_string_lossy().starts_with('-'))
                    .ok_or_else(|| usage_error("-o requires an output path"))?;
                output = Some(PathBuf::from(path));
            }
            Some("--emit") => {
                if saw_emit {
                    return Err(usage_error("--emit may be specified only once"));
                }
                saw_emit = true;
                cursor += 1;
                let value = args
                    .get(cursor)
                    .and_then(|value| value.to_str())
                    .ok_or_else(|| usage_error("--emit requires exe or obj"))?;
                emit = match value {
                    "exe" => EmitKind::Executable,
                    "obj" => EmitKind::Object,
                    _ => return Err(usage_error("--emit must be exe or obj")),
                };
            }
            Some("-O0") => {
                if saw_optimization {
                    return Err(usage_error("specify only one optimization level"));
                }
                saw_optimization = true;
                optimization = Optimization::O0;
            }
            Some("-O2") => {
                if saw_optimization {
                    return Err(usage_error("specify only one optimization level"));
                }
                saw_optimization = true;
                optimization = Optimization::O2;
            }
            Some("--target") => {
                if saw_target {
                    return Err(usage_error("--target may be specified only once"));
                }
                saw_target = true;
                cursor += 1;
                let value = args
                    .get(cursor)
                    .and_then(|value| value.to_str())
                    .ok_or_else(|| usage_error("--target requires a target triple"))?;
                if value != TARGET {
                    return Err(usage_error(format!(
                        "unsupported target `{value}`; only {TARGET} is available"
                    )));
                }
            }
            Some(option) => return Err(usage_error(format!("unknown build option `{option}`"))),
            None => return Err(usage_error("build option is not valid Unicode")),
        }
        cursor += 1;
    }
    let output = output.ok_or_else(|| usage_error("build requires -o <output>"))?;
    Ok(CliCommand::Build {
        input: PathBuf::from(input),
        output,
        emit,
        optimization,
    })
}

fn usage_error(message: impl Into<String>) -> CliParseError {
    CliParseError {
        message: message.into(),
    }
}

/// Executes one CLI invocation against caller-provided streams, useful for integration tests.
pub fn run_with_io(
    args: impl IntoIterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> i32 {
    let command = match parse_command(args) {
        Ok(command) => command,
        Err(error) => {
            let diagnostic =
                DriverDiagnostic::error("SAEN-DRV-001", "command line", error.message, None);
            render_driver(None, &diagnostic, stderr);
            let _ = writeln!(stderr, "{USAGE}");
            return 2;
        }
    };
    match command {
        ParsedCommand::Help(topic) => {
            let usage = match topic {
                HelpTopic::General => USAGE,
                HelpTopic::Check => CHECK_USAGE,
                HelpTopic::Build => BUILD_USAGE,
            };
            let _ = write!(stdout, "{usage}");
            0
        }
        ParsedCommand::Version => {
            let _ = writeln!(stdout, "saenvarc {}", env!("CARGO_PKG_VERSION"));
            0
        }
        ParsedCommand::Check { input, kind } => match prepare_program(&input, kind, stderr) {
            Ok(_) => {
                let _ = writeln!(stdout, "checked {}", input.display());
                0
            }
            Err(code) => code,
        },
        ParsedCommand::Build {
            input,
            output,
            emit,
            optimization,
        } => {
            let program_kind = if emit == EmitKind::Executable {
                ProgramKind::Executable
            } else {
                ProgramKind::Module
            };
            let program = match prepare_program(&input, program_kind, stderr) {
                Ok(program) => program,
                Err(code) => return code,
            };
            let build_kind = match emit {
                EmitKind::Object => BuildKind::Object,
                EmitKind::Executable => BuildKind::Executable,
            };
            match build_artifact(&program, &output, build_kind, optimization.backend()) {
                Ok(()) => {
                    let _ = writeln!(stdout, "wrote {}", output.display());
                    0
                }
                Err(diagnostic) => {
                    render_driver(Some(&program.source), &diagnostic, stderr);
                    1
                }
            }
        }
    }
}

pub fn run(args: impl IntoIterator<Item = OsString>) -> i32 {
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();
    run_with_io(args, &mut stdout, &mut stderr)
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::{CliCommand, EmitKind, Optimization, ProgramKind, parse_args};

    fn parse(parts: &[&str]) -> Result<CliCommand, super::CliParseError> {
        parse_args(parts.iter().map(OsString::from))
    }

    #[test]
    fn parses_help_version_check_and_native_build_forms() {
        assert_eq!(parse(&["--help"]).unwrap(), CliCommand::Help);
        assert_eq!(parse(&["--version"]).unwrap(), CliCommand::Version);
        assert!(matches!(
            parse(&["check", "x.saen"]).unwrap(),
            CliCommand::Check {
                kind: ProgramKind::Module,
                ..
            }
        ));
        assert!(matches!(
            parse(&["check", "x.saen", "--kind", "executable"]).unwrap(),
            CliCommand::Check {
                kind: ProgramKind::Executable,
                ..
            }
        ));
        assert!(matches!(
            parse(&["build", "x.saen", "-o", "x.exe", "-O2"]).unwrap(),
            CliCommand::Build {
                emit: EmitKind::Executable,
                optimization: Optimization::O2,
                ..
            }
        ));
        assert!(matches!(
            parse(&["build", "x.saen", "--emit", "obj", "-o", "x.obj"]).unwrap(),
            CliCommand::Build {
                emit: EmitKind::Object,
                ..
            }
        ));
    }

    #[test]
    fn rejects_invalid_options_and_conflicting_optimization() {
        assert!(parse(&["build", "x", "-o", "y", "-O0", "-O2"]).is_err());
        assert!(parse(&["check", "x", "--target", "x86_64-unknown-linux-gnu"]).is_err());
        assert!(
            parse(&[
                "check",
                "x",
                "--target",
                "x86_64-pc-windows-msvc",
                "--target",
                "x86_64-pc-windows-msvc"
            ])
            .is_err()
        );
        assert!(parse(&["build", "x", "--emit", "obj"]).is_err());
        assert!(parse(&["compile", "x"]).is_err());
    }
}
