param([ValidateSet('dev','build','test')][string]$Action='dev')
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
. "$PSScriptRoot\env.ps1"
if ($Action -eq 'test') {
    if (!(Test-Path -LiteralPath 'dist/index.html')) {
        npm.cmd run build
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
    cargo test --manifest-path src-tauri/Cargo.toml --release --features custom-protocol
} else {
    npm.cmd run tauri -- $Action
    if ($LASTEXITCODE -eq 0 -and $Action -eq 'build') {
        New-Item -ItemType Directory -Path out -Force | Out-Null
        Copy-Item -LiteralPath src-tauri/target/release/layer.exe -Destination out/Layer.exe -Force
    }
}
exit $LASTEXITCODE
