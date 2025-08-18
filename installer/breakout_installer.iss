; Inno Setup Script for Breakout Game
; Creates a professional Windows installer

#define MyAppName "Breakout"
#define MyAppVersion "1.0.0"
#define MyAppPublisher "The Mindful Pug"
#define MyAppURL "https://github.com/yourusername/breakout"
#define MyAppExeName "breakout.exe"
#define MyAppIcon "..\assets\icon\icon.ico"

[Setup]
; NOTE: The value of AppId uniquely identifies this application
AppId={{E8F7D3B4-9A2C-4F6E-8D1B-5C3A7E9F2D8B}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
LicenseFile=..\LICENSE
InfoBeforeFile=InstallInfo.txt
OutputDir=..\dist
OutputBaseFilename=Breakout-Setup-{#MyAppVersion}
SetupIconFile={#MyAppIcon}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=admin
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}
VersionInfoVersion={#MyAppVersion}
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription={#MyAppName} Installer
VersionInfoCopyright=Copyright (C) 2025 {#MyAppPublisher}
DisableProgramGroupPage=yes
DisableReadyPage=no
DisableWelcomePage=no
ShowLanguageDialog=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "quicklaunchicon"; Description: "{cm:CreateQuickLaunchIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked; OnlyBelowVersion: 6.1; Check: not IsAdminInstallMode

[Files]
; Main executable
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion

; Game assets
Source: "..\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs createallsubdirs

; Visual C++ Redistributables (if needed)
; Source: "vcredist_x64.exe"; DestDir: "{tmp}"; Flags: deleteafterinstall

; Additional files
Source: "..\README.md"; DestDir: "{app}"; DestName: "README.txt"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon; IconFilename: "{app}\{#MyAppExeName}"
Name: "{userappdata}\Microsoft\Internet Explorer\Quick Launch\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: quicklaunchicon; IconFilename: "{app}\{#MyAppExeName}"

[Run]
; Install Visual C++ Redistributables if needed
; Filename: "{tmp}\vcredist_x64.exe"; Parameters: "/quiet /norestart"; StatusMsg: "Installing Visual C++ Redistributables..."; Flags: waituntilterminated

; Launch game after installation
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[Registry]
; Add to Windows Games Explorer (optional)
Root: HKLM; Subkey: "Software\{#MyAppPublisher}\{#MyAppName}"; ValueType: string; ValueName: "InstallPath"; ValueData: "{app}"
Root: HKLM; Subkey: "Software\{#MyAppPublisher}\{#MyAppName}"; ValueType: string; ValueName: "Version"; ValueData: "{#MyAppVersion}"

; File associations (if needed)
; Root: HKCR; Subkey: ".save"; ValueType: string; ValueName: ""; ValueData: "BreakoutSaveFile"; Flags: uninsdeletevalue
; Root: HKCR; Subkey: "BreakoutSaveFile"; ValueType: string; ValueName: ""; ValueData: "Breakout Save File"; Flags: uninsdeletekey
; Root: HKCR; Subkey: "BreakoutSaveFile\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\{#MyAppExeName},0"
; Root: HKCR; Subkey: "BreakoutSaveFile\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""

[UninstallDelete]
Type: filesandordirs; Name: "{app}\logs"
Type: filesandordirs; Name: "{app}\saves"
Type: filesandordirs; Name: "{localappdata}\{#MyAppName}"

[Code]
// Check for DirectX 12 support
function IsDX12Supported(): Boolean;
var
  Version: String;
begin
  Result := True; // Assume true for now
  // Add actual DirectX detection if needed
end;

function InitializeSetup(): Boolean;
begin
  Result := True;
  
  // Check system requirements
  if not IsDX12Supported() then
  begin
    if MsgBox('DirectX 12 does not appear to be installed. The game may not run properly.' + #13#10 + 
              'Do you want to continue anyway?', mbConfirmation, MB_YESNO) = IDNO then
    begin
      Result := False;
    end;
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    // Add firewall exception for multiplayer (if needed)
    // Exec('netsh', 'advfirewall firewall add rule name="Breakout Game" dir=in action=allow program="' + 
    //      ExpandConstant('{app}\{#MyAppExeName}') + '" enable=yes', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  end;
end;

// Clean up on uninstall
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
  begin
    // Remove firewall rule if added
    // Exec('netsh', 'advfirewall firewall delete rule name="Breakout Game"', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    
    // Ask to remove saved games
    if DirExists(ExpandConstant('{localappdata}\{#MyAppName}')) then
    begin
      if MsgBox('Do you want to remove saved games and settings?', mbConfirmation, MB_YESNO) = IDYES then
      begin
        DelTree(ExpandConstant('{localappdata}\{#MyAppName}'), True, True, True);
      end;
    end;
  end;
end;