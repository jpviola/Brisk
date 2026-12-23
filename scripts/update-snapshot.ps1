# Refreshes the built-in blocklist snapshot from the HaGeZi NSFW list (GPL-3.0).
# The snapshot ships as a separate file next to brisk.exe, never compiled into it.
$ErrorActionPreference = 'Stop'
$url = 'https://raw.githubusercontent.com/hagezi/dns-blocklists/main/wildcard/nsfw-onlydomains.txt'
$out = Join-Path $PSScriptRoot '..\crates\brisk\assets\blocklist-snapshot.txt'
$tmp = "$out.download"
Invoke-WebRequest -Uri $url -OutFile $tmp -TimeoutSec 60 -UseBasicParsing
$domains = (Get-Content $tmp | Where-Object { $_ -and -not $_.StartsWith('#') }).Count
if ($domains -lt 1000) {
    Remove-Item $tmp
    throw "Refusing to save: only $domains domains"
}
Move-Item -Force $tmp $out
Write-Output "Saved $domains domains to $out"
