#ifndef MyAppVersion
  #define MyAppVersion "0.0.0"
#endif

[Setup]
AppId={{6B0F3C52-8D1E-4A7B-9C34-5E2D71A8F096}
AppName=CapsLang
AppVersion={#MyAppVersion}
AppPublisher=NakornCode
AppPublisherURL=https://github.com/nakorncode/capslang
AppSupportURL=https://github.com/nakorncode/capslang
AppUpdatesURL=https://github.com/nakorncode/capslang/releases
AppMutex=Local\CapsLang
DefaultDirName={autopf}\CapsLang
DefaultGroupName=CapsLang
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
OutputDir=..\artifacts
OutputBaseFilename=CapsLang-Setup-{#MyAppVersion}-win-x64
UninstallDisplayIcon={app}\CapsLang.exe
SetupIconFile=..\assets\capslang.ico

[Files]
Source: "..\target\release\CapsLang.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\CapsLang"; Filename: "{app}\CapsLang.exe"

[Registry]
; Remove the Low startup entry and the saved settings when the program is uninstalled.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "CapsLang"; Flags: uninsdeletevalue dontcreatekey
Root: HKCU; Subkey: "Software\CapsLang"; Flags: uninsdeletekey dontcreatekey

[Run]
Filename: "{app}\CapsLang.exe"; Description: "Start CapsLang now"; Flags: nowait postinstall skipifsilent
