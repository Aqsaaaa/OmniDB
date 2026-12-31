#ifndef AppVersion
  #define AppVersion "1.0.0"
#endif

[Setup]
AppId={{8F9F4E2D-6D4B-4E12-9C1E-4E7A0B5C1D2A}
AppName=OmniDB
AppVersion={#AppVersion}
AppPublisher=OmniDB
DefaultDirName={autopf}\OmniDB
DefaultGroupName=OmniDB
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\..\dist\windows
OutputBaseFilename=omnidb-v{#AppVersion}-windows-x86_64-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\..\target\release\omnidb-native.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\target\release\omnidb-server.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\OmniDB (Desktop)"; Filename: "{app}\omnidb-native.exe"
Name: "{group}\OmniDB (Web Server)"; Filename: "{app}\omnidb-server.exe"
Name: "{autodesktop}\OmniDB"; Filename: "{app}\omnidb-native.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\omnidb-native.exe"; Description: "{cm:LaunchProgram,OmniDB}"; Flags: nowait postinstall skipifsilent

