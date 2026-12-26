[Setup]
AppId=NibrasAz7.MockupCraft
AppName=MockupCraft
AppVersion={#AppVersion}
AppPublisher=NibrasAz7
AppPublisherURL=https://github.com/NibrasAz7/mockupcraft
DefaultDirName={autopf}\MockupCraft
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
WizardStyle=modern
SetupIconFile=MockupCraft.ico
UninstallDisplayIcon={app}\MockupCraft.ico
OutputDir=..\target\dist
OutputBaseFilename=MockupCraft-{#AppVersion}-Windows-x64-Setup
Compression=lzma2
SolidCompression=yes

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "..\target\windows-package\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\MockupCraft"; Filename: "{app}\mockupcraft.exe"; IconFilename: "{app}\MockupCraft.ico"
Name: "{autodesktop}\MockupCraft"; Filename: "{app}\mockupcraft.exe"; IconFilename: "{app}\MockupCraft.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\mockupcraft.exe"; Description: "Launch MockupCraft"; Flags: nowait postinstall skipifsilent
