[Setup]
AppId=Svara.Native.Windows
AppName=Svara
AppVersion=0.7.0
AppPublisher=maheshwarkibehan-hub
AppPublisherURL=https://github.com/maheshwarkibehan-hub/Svara
AppUpdatesURL=https://github.com/maheshwarkibehan-hub/Svara/releases
DefaultDirName={localappdata}\Programs\Svara
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern
DisableProgramGroupPage=yes
SetupIconFile=icons\icon.ico
UninstallDisplayIcon={app}\Svara.exe
OutputDir=target\installer
OutputBaseFilename=Svara-Setup-x64
Compression=lzma2
SolidCompression=yes
VersionInfoVersion=0.7.0.0
[Tasks]
Name: desktopicon; Description: "Create a desktop shortcut"; Flags: unchecked
[Files]
Source: "target\release\svara.exe"; DestDir: "{app}"; DestName: "Svara.exe"; Flags: ignoreversion
Source: "assets\VAD.txt"; DestDir: "{app}"
[Icons]
Name: "{userprograms}\Svara"; Filename: "{app}\Svara.exe"
Name: "{userdesktop}\Svara"; Filename: "{app}\Svara.exe"; Tasks: desktopicon
[Run]
Filename: "{app}\Svara.exe"; Description: "Launch Svara"; Flags: postinstall nowait skipifsilent
