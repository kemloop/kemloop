; Installer of the Kemloop app for Windows (Inno Setup 6). It installs for the
; current user, so it needs no administrator. Uninstalling keeps the account
; (%APPDATA%\Kemloop), because deleting it cannot be undone.
;   iscc /DAppVersion=0.2.0 /DBundle=<built app folder> installer.iss
[Setup]
; Fixed forever: it is how Windows recognizes an update.
AppId={{6F0C4C53-52D2-4C39-9C2B-7E0C3C9E0B41}
AppName=Kemloop
AppVersion={#AppVersion}
AppPublisher=Kemloop
AppPublisherURL=https://github.com/kemloop/kemloop
DefaultDirName={autopf}\Kemloop
DisableProgramGroupPage=yes
DisableDirPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=runner\resources\app_icon.ico
UninstallDisplayIcon={app}\kemloop.exe
; kemloopd.exe, the test chain, has no window that could be asked to close.
CloseApplications=force
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
OutputBaseFilename=kemloop-{#AppVersion}-windows

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[Files]
Source: "{#Bundle}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{autoprograms}\Kemloop"; Filename: "{app}\kemloop.exe"
Name: "{autodesktop}\Kemloop"; Filename: "{app}\kemloop.exe"

; The app writes these when the user asks it to open with Windows
; (runner/always_on.cpp).
[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Kemloop"; Flags: dontcreatekey uninsdeletevalue
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"; ValueType: none; ValueName: "Kemloop"; Flags: dontcreatekey uninsdeletevalue

[Run]
Filename: "{app}\kemloop.exe"; Description: "{cm:LaunchProgram,Kemloop}"; Flags: nowait postinstall skipifsilent
; The app updates itself by running this installer with /SILENT /RELAUNCH=1.
Filename: "{app}\kemloop.exe"; Flags: nowait; Check: UpdatedByApp

[Code]
function UpdatedByApp: Boolean;
begin
  Result := WizardSilent and (ExpandConstant('{param:RELAUNCH|0}') = '1');
end;
