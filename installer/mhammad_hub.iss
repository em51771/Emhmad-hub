; Inno Setup 6 Script for Baytak Hub (بيتك هب)
#define MyAppName "Baytak Hub"
#define MyAppVersion "5.1.0"
#define MyAppPublisher "Baytak Hub"
#define MyAppExeName "mhammad_hub.exe"

[Setup]
AppId={{8F91D2A4-5B7C-4D2E-9F1A-7C8E2B4A6D10}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableDirPage=no
AllowNoIcons=yes
SetupIconFile=baytak_hub.ico
OutputDir=output
OutputBaseFilename=BaytakHub-Setup-v{#MyAppVersion}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
CloseApplications=yes
RestartApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a Desktop shortcut (اختصار على سطح المكتب)"; GroupDescription: "Additional tasks:"
Name: "autostart"; Description: "Start automatically with Windows (تشغيل تلقائي مع ويندوز)"; GroupDescription: "Additional tasks:"; Flags: unchecked

[Files]
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "baytak_hub.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\baytak_hub.ico"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\baytak_hub.ico"; Tasks: desktopicon
Name: "{userstartup}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\baytak_hub.ico"; Tasks: autostart

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName}"; Flags: nowait postinstall skipifsilent
