param([switch]$SkipBuild)
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
if (-not $SkipBuild) {
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Rust build failed' }
}
$folder = 'dist/Folio-Windows-x64'
New-Item -ItemType Directory -Force $folder | Out-Null
Copy-Item 'target/release/folio-windows.exe' "$folder/Folio.exe" -Force
Copy-Item 'README.md', 'docs/FEATURES.md' $folder -Force
Copy-Item 'assets/app.ico' "$folder/app.ico" -Force
Compress-Archive -Path "$folder/*" -DestinationPath 'dist/Folio-Windows-x64.zip' -Force
Get-FileHash 'dist/Folio-Windows-x64.zip' -Algorithm SHA256 | Format-List
