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

# The ratings list is built into Brisk: a release ships only an owner-approved list.
if (-not (Select-String -Path (Join-Path $root 'data/ratings.txt') -Pattern '^# status: approved \d{4}-\d{2}-\d{2}\s*$' -Quiet)) {
    Write-Output 'data/ratings.txt is not approved: the owner must review it and set the line "# status: approved YYYY-MM-DD" before a release bundle.'
    exit 1
}
# Likewise the Brisk blocked-sites list.
if (-not (Select-String -Path (Join-Path $root 'data/blocked-sites.txt') -Pattern '^# status: approved \d{4}-\d{2}-\d{2}\s*$' -Quiet)) {
    Write-Output 'data/blocked-sites.txt is not approved: the owner must review it and set the line "# status: approved YYYY-MM-DD" before a release bundle.'
    exit 1
}
# And only Spanish the owner has reviewed, as it stands (marks in data/l10n-reviewed.txt).
python -I (Join-Path $root 'scripts/l10n_review.py') --check
if ($LASTEXITCODE) {
    Write-Output 'A release bundle ships only Spanish the owner has reviewed.'
    exit 1
}
# The other languages ship only with a current review: the status file says which, and the
# release flag below hides the rest (they stay in the build as drafts).
Invoke-Step 'language status' { python -I (Join-Path $root 'scripts/l10n_review.py') --write-status }

. (Join-Path $PSScriptRoot 'dev-env.ps1') 2>$null
. (Join-Path $PSScriptRoot 'release-env.ps1')
$env:BRISK_RELEASE = '1'
$env:VITE_BRISK_RELEASE = '1'
try {
    Push-Location (Join-Path $root 'ui')
    try {
        Invoke-Step 'npm ci' { npm ci --no-audit --no-fund }
        Invoke-Step 'npm run build' { npm run build }
    } finally { Pop-Location }

    Push-Location $root
    try {
        Invoke-Step 'cargo build --release' { cargo build --release -p brisk }
        Invoke-Step 'bundle' { & 'C:/brisk-build/tools/bin/bundle-cef-app.exe' brisk --release -o $out }
        # bundle-cef-app copies CEF's bootstrap.exe, which carries Windows' generic icon.
        Invoke-Step 'icon' { python (Join-Path $root 'scripts/exe_icon.py') (Join-Path $out 'brisk.exe') }
    } finally { Pop-Location }
} finally {
    Remove-Item Env:BRISK_RELEASE, Env:VITE_BRISK_RELEASE -ErrorAction SilentlyContinue
}

# The blocklist snapshot (GPL-3.0) ships as a separate data file next to brisk.exe.
foreach ($f in 'blocklist-snapshot.txt', 'blocklist-NOTICE.txt') {
    Copy-Item -Force (Join-Path $root "crates/brisk/assets/$f") $out
}
# The category lists (social sites, chat with strangers, dating), the open blocklists and the
# Brisk blocked-sites list are built into brisk.dll;
# remove a lists/ folder left by an earlier bundle.
Remove-Item -Recurse -Force -ErrorAction SilentlyContinue (Join-Path $out 'lists')
# PDFium (the PDF tools' engine, BSD-3-Clause) loads from next to brisk.exe.
Copy-Item -Force $env:PDFIUM_DYNAMIC_LIB_PATH $out
# The licences of every bundled part (bundle-cef-app already copies Chromium's CREDITS.html).
Copy-Item -Force (Join-Path $root 'THIRD-PARTY-NOTICES.txt') $out
# The debug symbols: nobody running Brisk needs them, and they name this computer's folders.
Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path $out 'brisk.pdb')
Invoke-Step 'personal paths' { python -I (Join-Path $root 'scripts/check_private_paths.py') $out }
Write-Output "Bundle ready: $out/brisk.exe"
