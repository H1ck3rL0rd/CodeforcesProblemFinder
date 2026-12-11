#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

[Setup]
AppId={{B6A1F1E4-3C57-4C0B-9E55-6D2F4E8A7C11}
AppName=CF Topic Finder
AppVersion={#AppVersion}
DefaultDirName={autopf}\CF Topic Finder
DefaultGroupName=CF Topic Finder
OutputDir=dist
OutputBaseFilename=CF-Topic-Finder-Setup-{#AppVersion}
Compression=lzma
SolidCompression=yes
ArchitecturesInstallIn64BitMode=x64
UninstallDisplayIcon={app}\cf-topic-finder.exe

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "target\release\cf-topic-finder.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\CF Topic Finder"; Filename: "{app}\cf-topic-finder.exe"
Name: "{autodesktop}\CF Topic Finder"; Filename: "{app}\cf-topic-finder.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\cf-topic-finder.exe"; Description: "Launch CF Topic Finder"; Flags: nowait postinstall skipifsilent
