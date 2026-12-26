# Builds a Brisk release: the installer, the portable zip and the signed update manifest.
# Usage (from the repo root):
#   pwsh -NoProfile -File scripts/release.ps1 -KeyPath <private key file> -Notes "One or two plain sentences."
# Output: release/v<version>/ with Brisk-Setup-<v>.exe, Brisk-Portable-<v>.zip, latest.json and
# latest.json.sig. Publishing stays the owner's step: the script prints the gh command.
param(
    [Parameter(Mandatory)] [string]$KeyPath,
    [Parameter(Mandatory)] [string]$Notes
)
$ErrorActionPreference = 'Stop'
$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$bundle = 'C:/brisk-build/bundle/Brisk'   # $out in scripts/bundle.ps1
$iscc = Join-Path $env:LOCALAPPDATA 'Programs/Inno Setup 6/ISCC.exe'
if (-not (Test-Path $iscc)) { $iscc = 'C:/Program Files (x86)/Inno Setup 6/ISCC.exe' }

function Invoke-Step([string]$name, [scriptblock]$cmd) {
    Write-Output "== $name"
    & $cmd
    if ($LASTEXITCODE) { throw "$name failed (exit $LASTEXITCODE)" }
}

# 1. The version: the workspace version in Cargo.toml.
$cargo = Get-Content -Raw (Join-Path $root 'Cargo.toml')
if ($cargo -notmatch '(?ms)^\[workspace\.package\].*?^version\s*=\s*"(\d+\.\d+\.\d+)"') { throw 'No workspace version in Cargo.toml' }
$version = $Matches[1]
$tag = "v$version"

# 2. The update key must be built in, or installed copies could never check this release.
$keyFile = Get-Content -Raw (Join-Path $root 'crates/brisk/src/update_key.rs')
if ($keyFile -notmatch 'Some\(hex32\("([0-9a-fA-F]{64})"\)\)') {
    Write-Output 'No update key in crates/brisk/src/update_key.rs. Run brisk-release keygen first and paste the key:'
    Write-Output '  cargo run -q -p brisk-release -- keygen <a path outside the repository>'
    exit 1
}
$publicKey = $Matches[1]
if (-not (Test-Path $KeyPath)) { throw "No private key at $KeyPath" }
if ($Notes.Length -gt 1000) { throw 'Keep the notes under 1000 characters (the manifest is capped at 5 KB).' }
if (-not (Test-Path $iscc)) { throw 'Inno Setup 6 not found: winget install --id JRSoftware.InnoSetup -e --scope user' }

$dist = Join-Path $root "release/$tag"
$tmp = Join-Path $root 'release/tmp'
if (Test-Path $dist) { throw "$dist exists: remove it or raise the version" }
New-Item -ItemType Directory -Force $dist, $tmp | Out-Null

# 3. The release bundle (its approval gates still apply).
Invoke-Step 'bundle' { pwsh -NoProfile -File (Join-Path $root 'scripts/bundle.ps1') }
. (Join-Path $PSScriptRoot 'dev-env.ps1') 2>$null
. (Join-Path $PSScriptRoot 'release-env.ps1')

# 4. The installer.
$ico = Join-Path $tmp 'brisk.ico'
Invoke-Step 'installer icon' { python (Join-Path $root 'scripts/exe_icon.py') --ico $ico }
# The installer's languages: English plus each language with a current review.
$langDefines = @(python -I (Join-Path $root 'scripts/l10n_review.py') --inno-defines)
if ($LASTEXITCODE) { throw "l10n_review.py --inno-defines failed (exit $LASTEXITCODE)" }
Invoke-Step 'installer' { & $iscc /Q "/DSourceDir=$bundle" "/DIconFile=$ico" "/DAppVersion=$version" @langDefines "/O$dist" (Join-Path $root 'installer/brisk.iss') }
$setup = Join-Path $dist "Brisk-Setup-$version.exe"

# 5. The portable copy: the same bundle with a brisk.dll built with the portable feature.
Push-Location $root
try {
    # Under cargo's own target folder (C:/brisk-build/rel, from release-env.ps1): inside the
    # repo the path gets too long for CEF's C++ build (C1083).
    $portableTarget = Join-Path ((cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory) 'portable'
    # A release build, like bundle.ps1's: draft languages hidden.
    $env:BRISK_RELEASE = '1'
    Invoke-Step 'portable build' { cargo build --release -p brisk --features portable --target-dir $portableTarget }
} finally {
    Remove-Item Env:BRISK_RELEASE -ErrorAction SilentlyContinue
    Pop-Location
}
$stage = Join-Path $tmp 'Brisk'
Copy-Item -Recurse $bundle $stage
Copy-Item -Force (Join-Path $portableTarget 'release/brisk.dll') (Join-Path $stage 'brisk.dll')
New-Item -ItemType File (Join-Path $stage 'portable') | Out-Null
# The English README, plus one per language with a current review.
Copy-Item (Join-Path $root 'installer/README-portable.txt') $stage
$readmes = @(python -I (Join-Path $root 'scripts/l10n_review.py') --readmes)
if ($LASTEXITCODE) { throw "l10n_review.py --readmes failed (exit $LASTEXITCODE)" }
foreach ($readme in $readmes) { Copy-Item (Join-Path $root $readme) $stage }
Invoke-Step 'personal paths (portable)' { python -I (Join-Path $root 'scripts/check_private_paths.py') $stage }
$zip = Join-Path $dist "Brisk-Portable-$version.zip"
Compress-Archive -Path $stage -DestinationPath $zip -CompressionLevel Optimal
Remove-Item -Recurse -Force $tmp

# Authenticode (when the owner has a code-signing certificate), before the hashes are taken:
# & signtool sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 /a $setup

# 6. latest.json: UTF-8 without BOM, one line, LF.
function Get-Asset([string]$path) {
    $name = Split-Path -Leaf $path
    [ordered]@{
        url    = "https://github.com/jpviola/Brisk/releases/download/$tag/$name"
        size   = (Get-Item $path).Length
        sha256 = (Get-FileHash -Algorithm SHA256 $path).Hash.ToLowerInvariant()
    }
}
$manifest = [ordered]@{
    version   = $version
    date      = (Get-Date -Format 'yyyy-MM-dd')
    notes     = $Notes
    installer = Get-Asset $setup
    portable  = Get-Asset $zip
}
$json = Join-Path $dist 'latest.json'
[IO.File]::WriteAllText($json, ($manifest | ConvertTo-Json -Compress -Depth 3) + "`n", [Text.UTF8Encoding]::new($false))

# 7. Sign it, then check the signature against the key built into Brisk.
Push-Location $root
try {
    Invoke-Step 'sign' { cargo run -q -p brisk-release -- sign $KeyPath $json }
    Invoke-Step 'verify' { cargo run -q -p brisk-release -- verify $publicKey $json }
} finally { Pop-Location }

# 8. Publishing is the owner's step.
Write-Output ''
Write-Output "Release files in $dist. To publish:"
Write-Output "  gh release create $tag `"$setup`" `"$zip`" `"$json`" `"$json.sig`" --title `"Brisk $version`" --notes `"$($Notes -replace '"', '\"')`""
