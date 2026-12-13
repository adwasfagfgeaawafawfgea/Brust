$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not (Get-Command x86_64-w64-mingw32-clang -ErrorAction SilentlyContinue)) {
    $mingw = Get-ChildItem "$env:USERPROFILE\.cargo\tools" -Directory -Filter "llvm-mingw-*" -ErrorAction SilentlyContinue | Sort-Object Name -Descending | Select-Object -First 1
    if (-not $mingw) { throw "llvm-mingw not found. Put its bin folder on PATH (see README)." }
    $env:PATH = "$($mingw.FullName)\bin;$env:PATH"
}
Push-Location $root
try {
    $hide = "target.x86_64-pc-windows-gnullvm.rustflags=['--remap-path-prefix=$env:USERPROFILE=~']"
    cmd /c "cargo build --release --config `"$hide`" 2>&1"
    if ($LASTEXITCODE -ne 0) { throw "build failed" }
}
finally { Pop-Location }
$out = Join-Path $root "target\x86_64-pc-windows-gnullvm\release"
foreach ($name in "Brust", "Oxide", "RustBrowser") {
    Get-Process $name -ErrorAction SilentlyContinue | ForEach-Object { $_.CloseMainWindow() | Out-Null }
    $t = 0
    while ((Get-Process $name -ErrorAction SilentlyContinue) -and $t -lt 40) { Start-Sleep -Milliseconds 250; $t++ }
}
Get-CimInstance Win32_Process -Filter "Name='tor.exe'" | Where-Object { $_.CommandLine -match '\\(Oxide|Brust)\\tor\\' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
Start-Sleep -Milliseconds 500
& (Join-Path $out "Brust.exe") --install
"installed to $env:LOCALAPPDATA\Programs\Brust"
