# Linker Integration

## Selected tools

The driver resolves LLVM 22.1.8 `clang-cl.exe`, `lld-link.exe`, `llvm-readobj.exe`, `llvm-objdump.exe`, `llvm-nm.exe`, `llvm-config.exe`, and `LLVM-C.dll` under the canonical directory provided by `LLVM_SYS_221_PREFIX`. It verifies the LLVM version reported by `llvm-config`, `clang-cl`, `lld-link`, `llvm-readobj`, `llvm-objdump`, and `llvm-nm`. The backend capability record must identify the expected loaded DLL path; another ambient LLVM installation is rejected.

The linker is LLVM `lld-link.exe`, not Microsoft's `link.exe`. It consumes COFF objects and the explicitly resolved SDK x64 `kernel32.lib`; it does not search for or add libraries implicitly. Arguments are passed as an `OsString` array without shell parsing.

## Link contract

The command selects `/machine:x64`, `/subsystem:console`, `/entry:saenvar_startup`, `/nodefaultlib`, `/dynamicbase`, `/nxcompat`, `/highentropyva`, and `/timestamp:0`. It links the generated Saenvar object, startup object, and selected import library. A missing tool, nonzero tool status, timeout, or incomplete output blocks publication.

The completed PE is read with the selected `llvm-readobj`. The driver checks AMD64, console subsystem, `kernel32.dll`, and rejects LLVM, CRT, and harness markers. Additional report evidence records `llvm-readobj`, `llvm-objdump`, and `llvm-nm` output for the reference program. PE import inspection is not a general proof that every behavior on every Windows version is supported.

## Time and output limits

Each tool process has a 30-second timeout and bounded capture of 1 MiB per stream. Timeout kills the direct child. The final output is not published until object generation, startup compilation, linking, and PE checks succeed. Existing destinations are rejected. The driver does not silently retry with another linker, SDK, or library.
