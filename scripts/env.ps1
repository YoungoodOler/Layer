# Project-local build tools take precedence when provisioned. A regular Rust/MSVC installation also works.
$tools = Join-Path $PSScriptRoot '..\.tools'
$locationFile = Join-Path $tools 'toolchain.txt'
if (Test-Path -LiteralPath $locationFile -PathType Leaf) {
    $external = (Get-Content -LiteralPath $locationFile -Encoding UTF8 -Raw).Trim()
    if ($external -and (Test-Path -LiteralPath $external -PathType Container)) {
        $tools = $external
    }
}
if (Test-Path -LiteralPath "$tools\cargo\bin\cargo.exe") {
    $env:CARGO_HOME = (Resolve-Path "$tools\cargo").Path
    $env:RUSTUP_HOME = (Resolve-Path "$tools\rustup").Path
    $env:Path = "$env:CARGO_HOME\bin;$env:Path"
}
if (Test-Path -LiteralPath "$tools\msvc") {
    $vc = (Get-Item "$tools\msvc\Contents\VC\Tools\MSVC\14.*").FullName
    $sdk = (Get-Item "$tools\microsoft.windows.sdk.buildtools.zip.d\bin\10.*").FullName
    $libs = "$tools\microsoft.windows.sdk.cpp.x64.zip.d\c"
    $inc = "$tools\microsoft.windows.sdk.cpp.zip.d\c\Include\10.0.26100.0"
    $env:Path = "$vc\bin\Hostx64\x64;$sdk\x64;$env:Path"
    $env:LIB = "$vc\lib\x64;$libs\um\x64;$libs\ucrt\x64"
    $env:INCLUDE = "$vc\include;$inc\ucrt;$inc\shared;$inc\um;$inc\winrt"
    $env:RC = "$sdk\x64\rc.exe"
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = "$vc\bin\Hostx64\x64\link.exe"
}
$env:CARGO_BUILD_JOBS = "6"
