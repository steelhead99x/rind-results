# Per-user build environment for rind benchmarks on Windows ARM64 (no VS Build Tools; MSVC CRT + Windows SDK libs via xwin, linker rust-lld, C compiler clang-cl)
$t = '<home>\code\rind-bench-tools'
$x = "$t\msvc-sdk-arm64"
$tc = '<home>\.rustup\toolchains\1.98.1-aarch64-pc-windows-msvc'
$env:Path = '<home>\AppData\Local\Programs\Git\cmd;<home>\.cargo\bin;' + "$tc\bin;$t\cmake\cmake-4.5.1-windows-arm64\bin;$t\llvm\clang+llvm-23.1.6-aarch64-pc-windows-msvc\bin;" + $env:Path
$env:RUSTUP_TOOLCHAIN = '1.98.1-aarch64-pc-windows-msvc'
$env:INCLUDE = "$x\crt\include;$x\sdk\include\ucrt;$x\sdk\include\um;$x\sdk\include\shared;$x\sdk\include\winrt"
$env:LIB = "$x\crt\lib\aarch64;$x\sdk\lib\um\aarch64;$x\sdk\lib\ucrt\aarch64"
$env:CARGO_TARGET_AARCH64_PC_WINDOWS_MSVC_LINKER = "$t\llvm\clang+llvm-23.1.6-aarch64-pc-windows-msvc\bin\lld-link.exe"
$env:CC_aarch64_pc_windows_msvc = 'clang-cl'
$env:CXX_aarch64_pc_windows_msvc = 'clang-cl'
$env:AR_aarch64_pc_windows_msvc = 'llvm-lib'
$env:Path = "$t\rt;" + $env:Path
$env:CARGO_TERM_COLOR = "never"


