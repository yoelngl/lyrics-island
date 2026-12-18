; Per-user Windows installer: Start menu entry, Settings > Apps uninstall entry, no admin rights.
; Built by .github/workflows/desktop.yml: ISCC /DAppVersion=<version> /O<dir> packaging\lyrics-island.iss (from desktop\).
; The app's updater runs this silently with /relaunch=1 (see app/src/update.rs).

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

[Setup]
; Never change AppId: upgrades and the uninstaller find the existing install by it.
AppId={{049F4F5A-5307-47CE-9364-3EF05CF09B7C}
AppName=Lyrics Island
AppVersion={#AppVersion}
AppPublisher=yoelngl
AppPublisherURL=https://github.com/yoelngl/lyrics-island
AppSupportURL=https://github.com/yoelngl/lyrics-island/issues
AppUpdatesURL=https://github.com/yoelngl/lyrics-island/releases
DefaultDirName={localappdata}\Programs\Lyrics Island
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputBaseFilename=lyrics-island-{#AppVersion}-windows-x86_64-setup
SetupIconFile=lyrics-island.ico
UninstallDisplayIcon={app}\lyrics-island.ico
UninstallDisplayName=Lyrics Island
WizardStyle=modern
; The running app holds its exe; Setup closes it, and /relaunch=1 starts the new one.
CloseApplications=force
RestartApplications=no

[Tasks]
Name: desktopicon; Description: "Create a &desktop shortcut"; Flags: unchecked

[Files]
Source: "..\target\release\lyrics-island.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "lyrics-island.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
; AppUserModelID matches notify::APP_ID: Windows shows the app's toasts only for an id a Start menu shortcut carries.
Name: "{userprograms}\Lyrics Island"; Filename: "{app}\lyrics-island.exe"; IconFilename: "{app}\lyrics-island.ico"; AppUserModelID: "yoelngl.LyricsIsland"
Name: "{userdesktop}\Lyrics Island"; Filename: "{app}\lyrics-island.exe"; IconFilename: "{app}\lyrics-island.ico"; Tasks: desktopicon; AppUserModelID: "yoelngl.LyricsIsland"

[Run]
Filename: "{app}\lyrics-island.exe"; Description: "Start Lyrics Island"; Flags: nowait postinstall skipifsilent
Filename: "{app}\lyrics-island.exe"; Flags: nowait; Check: Relaunch

[Code]
function Relaunch: Boolean;
begin
  Result := ExpandConstant('{param:relaunch|0}') = '1';
end;

{ Launch at login is the app's own Run value (app/src/autostart.rs); don't leave it pointing at a deleted exe. }
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'LyricsIsland');
end;
