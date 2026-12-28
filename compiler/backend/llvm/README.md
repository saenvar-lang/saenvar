# saenvar-backend-llvm

Optional LLVM 22.1.8 backend for verified Saenvar Core IR. Enable the `llvm` feature with the project-local `LLVM_SYS_221_PREFIX` pointing to the pinned distribution. The backend targets only `x86_64-pc-windows-msvc` COFF. Its call/status convention is private and has no compatibility guarantee.
