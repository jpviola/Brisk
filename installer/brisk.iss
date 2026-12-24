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
; Inno Setup's own words as they ship, plus Brisk's few (brisk-<code>.isl). English always;
; each other language only when release.ps1 passes its /DLang<Id> define, which
; scripts/l10n_review.py --inno-defines prints for the languages with a current review.
; ShowLanguageDialog stays auto: the dialog appears only when the Windows language matches none
; of the languages included. Portugal's Portuguese comes before Brazil's, so a Windows in another
; Portuguese (pt-AO, pt-MZ) gets Portugal's installer, like the app; pt-BR still matches its own.
Name: "english"; MessagesFile: "compiler:Default.isl,brisk-en.isl"
#ifdef LangEs
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl,brisk-es.isl"
#endif
#ifdef LangPtPT
Name: "portuguese"; MessagesFile: "compiler:Languages\Portuguese.isl,brisk-pt-PT.isl"
#endif
#ifdef LangPtBR
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl,brisk-pt-BR.isl"
#endif
#ifdef LangFr
Name: "french"; MessagesFile: "compiler:Languages\French.isl,brisk-fr.isl"
#endif
#ifdef LangDe
Name: "german"; MessagesFile: "compiler:Languages\German.isl,brisk-de.isl"
#endif
#ifdef LangIt
Name: "italian"; MessagesFile: "compiler:Languages\Italian.isl,brisk-it.isl"
#endif
#ifdef LangAr
Name: "arabic"; MessagesFile: "compiler:Languages\Arabic.isl,brisk-ar.isl"
#endif
#ifdef LangHe
Name: "hebrew"; MessagesFile: "compiler:Languages\Hebrew.isl,brisk-he.isl"
#endif
#ifdef LangZhHans
; Inno Setup 6 doesn't install a Simplified Chinese file: Brisk carries it (THIRD-PARTY-NOTICES, 9).
Name: "chinesesimplified"; MessagesFile: "ChineseSimplified.isl,brisk-zh-Hans.isl"
#endif
#ifdef LangJa
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl,brisk-ja.isl"
#endif
#ifdef LangKo
Name: "korean"; MessagesFile: "compiler:Languages\Korean.isl,brisk-ko.isl"
#endif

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
