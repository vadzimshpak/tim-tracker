[Setup]
AppId=TiM
AppName=TiM
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\TiM
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=dist
OutputBaseFilename=TiM-{#AppVersion}-Setup-x64
UninstallDisplayIcon={app}\tim.exe
SolidCompression=yes

[Files]
Source: "target\release\tim.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Icons]
Name: "{autoprograms}\TiM"; Filename: "{app}\tim.exe"
Name: "{autodesktop}\TiM"; Filename: "{app}\tim.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\tim.exe"; Description: "{cm:LaunchProgram,TiM}"; Flags: nowait postinstall skipifsilent
