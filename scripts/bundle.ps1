# Builds a portable release bundle of Brisk in C:/brisk-build/bundle/Brisk/.
# Usage (from the repo root): pwsh -NoProfile -File scripts/bundle.ps1
$ErrorActionPreference = 'Stop'
$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$out = 'C:/brisk-build/bundle/Brisk'

function Invoke-Step([string]$name, [scriptblock]$cmd) {
    Write-Output "== $name"
    & $cmd
    if ($LASTEXITCODE) { throw "$name failed (exit $LASTEXITCODE)" }
}

. (Join-Path $PSScriptRoot 'dev-env.ps1') 2>$null
Push-Location (Join-Path $root 'ui')
try {
    Invoke-Step 'npm ci' { npm ci --no-audit --no-fund }
    Invoke-Step 'npm run build' { npm run build }
} finally { Pop-Location }

Push-Location $root
try {
    Invoke-Step 'cargo build --release' { cargo build --release -p brisk }
    Invoke-Step 'bundle' { & 'C:/brisk-build/tools/bin/bundle-cef-app.exe' brisk --release -o $out }
} finally { Pop-Location }

# The blocklist snapshot (GPL-3.0) ships as a separate data file next to brisk.exe.
foreach ($f in 'blocklist-snapshot.txt', 'blocklist-NOTICE.txt') {
    Copy-Item -Force (Join-Path $root "crates/brisk/assets/$f") $out
}
# The category lists (social sites, chat with strangers, dating) go in lists/.
$lists = Join-Path $out 'lists'
New-Item -ItemType Directory -Force $lists | Out-Null
Copy-Item -Force (Join-Path $root 'crates/brisk/assets/lists/*.txt') $lists
# PDFium (the PDF tools' engine, BSD-3-Clause) loads from next to brisk.exe.
Copy-Item -Force $env:PDFIUM_DYNAMIC_LIB_PATH $out
# The licences of every bundled part (bundle-cef-app already copies Chromium's CREDITS.html).
Copy-Item -Force (Join-Path $root 'THIRD-PARTY-NOTICES.txt') $out
Write-Output "Bundle ready: $out/brisk.exe"
