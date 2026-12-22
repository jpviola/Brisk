# Loads the Visual Studio x64 build environment (MSVC, Windows SDK, CMake, Ninja)
# and the CEF location into the current PowerShell session.
# Usage: . .\scripts\dev-env.ps1
$ErrorActionPreference = 'Stop'
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vs = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $vs) { throw 'Visual Studio with the C++ workload was not found.' }
Import-Module (Join-Path $vs 'Common7\Tools\Microsoft.VisualStudio.DevShell.dll')
Enter-VsDevShell -VsInstallPath $vs -SkipAutomaticLocation -DevCmdArguments '-arch=x64 -host_arch=x64' | Out-Null
$env:CEF_PATH = "$env:USERPROFILE/.local/share/cef"
if (-not ($env:PATH -split ';' -contains $env:CEF_PATH)) { $env:PATH = "$env:PATH;$env:CEF_PATH" }
