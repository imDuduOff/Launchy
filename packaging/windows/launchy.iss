[Setup]
AppName=Launchy
AppVersion=0.1.0
DefaultDirName={autopf}\Launchy
DefaultGroupName=Launchy
OutputBaseFilename=Launchy-Setup

[Files]
Source: "target\release\launchy.exe"; DestDir: "{app}"
Source: "target\release\gamecheck.exe"; DestDir: "{app}"

[Icons]
Name: "{group}\Launchy"; Filename: "{app}\launchy.exe"
