; Brisk's installer (Inno Setup 6). Built by scripts/release.ps1:
;   ISCC.exe /DSourceDir=<bundle folder> /DIconFile=<brisk.ico> /DAppVersion=<x.y.z> /O<output folder> installer\brisk.iss
; Installs for the whole computer (administrator once). Uninstalling also needs an administrator,
; and removes only the program folder: each user's settings in %LOCALAPPDATA%\Brisk stay.

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#ifndef SourceDir
  #define SourceDir "C:\brisk-build\bundle\Brisk"
#endif
#ifndef Compression
  ; Test builds may pass /DCompression=zip/1 to compile faster.
  #define Compression "lzma2/max"
#endif
#ifndef IconFile
  #error Pass /DIconFile=<path to brisk.ico> (python scripts/exe_icon.py --ico <path>)
#endif

[Setup]
; Never change AppId: Windows uses it to find the installed copy on updates.
AppId={{9CF9BC56-99A2-4AF8-8D28-0B6665BDCD3B}
AppName=Brisk
AppVersion={#AppVersion}
AppVerName=Brisk {#AppVersion}
AppPublisher=Brisk
AppPublisherURL=https://github.com/jpviola/Brisk
AppSupportURL=https://github.com/jpviola/Brisk/issues
AppUpdatesURL=https://github.com/jpviola/Brisk/releases
DefaultDirName={autopf}\Brisk
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile={#IconFile}
UninstallDisplayIcon={app}\brisk.exe
UninstallDisplayName=Brisk
LicenseFile=..\LICENSE
OutputBaseFilename=Brisk-Setup-{#AppVersion}
Compression={#Compression}
SolidCompression=yes
WizardStyle=modern
; English or Spanish from Windows' display language; the language list only when neither fits.
ShowLanguageDialog=auto
; Restart Manager closes Brisk, also in other Windows accounts, before files are replaced.
; force: Brisk waits for the installer to finish, so it must be closed even if it doesn't answer.
CloseApplications=force
; [Run] starts Brisk again as the person who was using it.
RestartApplications=no

[Languages]
; Inno Setup's own words as they ship, plus Brisk's few (brisk-en.isl, brisk-es.isl).
Name: "english"; MessagesFile: "compiler:Default.isl,brisk-en.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl,brisk-es.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:DesktopIcon}"

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{autoprograms}\Brisk"; Filename: "{app}\brisk.exe"; AppUserModelID: "Brisk.Browser"
Name: "{autodesktop}\Brisk"; Filename: "{app}\brisk.exe"; AppUserModelID: "Brisk.Browser"; Tasks: desktopicon

[Run]
; runasoriginaluser: never as the administrator who approved the install.
Filename: "{app}\brisk.exe"; Description: "{cm:StartBrisk}"; Flags: nowait postinstall runasoriginaluser
