; Inno Setup script. Built by CI with: ISCC.exe /DAppVersion=<version> installer\EditOnReleaseTrainer.iss
; Expects the portable exe at dist\EditOnReleaseTrainer.exe.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

#define AppName "Edit On Release Trainer"
#define AppExe "EditOnReleaseTrainer.exe"

[Setup]
; Never change AppId: Windows uses it to recognise upgrades of an existing install.
AppId={{F3884D88-BB67-406D-8610-7C1C74729D97}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=nickkhine
AppPublisherURL=https://github.com/nickkhine/Edit-On-Release-Utility
DefaultDirName={autopf}\{#AppName}
DisableProgramGroupPage=yes
; Per-user install into %LOCALAPPDATA%\Programs: no admin prompt.
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=EditOnReleaseTrainer-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\{#AppExe}
CloseApplications=yes

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\dist\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent
