; The happyTelex installer (Inno Setup 6). For the current user only, so no
; administrator prompt. Built by .github/workflows/build-windows.yml:
;   iscc /DAppVersion=0.1.0 /DExe=<path to happyTelex.exe> happyTelex.iss
; Keep the UTF-8 byte order mark: without it the Vietnamese text is garbled.

[Setup]
AppId={{5B7C1F0E-6D0B-4C39-9D0C-6C1D2A7E4F11}
AppName=happyTelex
AppVersion={#AppVersion}
AppVerName=happyTelex {#AppVersion}
AppPublisher=Happy Solutions
AppPublisherURL=https://github.com/hy-ngo/happy-telex
VersionInfoVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\happyTelex
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
MinVersion=10.0.17763
DisableWelcomePage=yes
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
CloseApplications=no
UninstallDisplayIcon={app}\happyTelex.exe
UninstallDisplayName=happyTelex
SetupIconFile=..\resources\app.ico
WizardStyle=modern
OutputDir=output
OutputBaseFilename=happyTelex-Setup-{#AppVersion}
Compression=lzma2
SolidCompression=yes

[Messages]
SetupAppTitle=Cài đặt happyTelex
SetupWindowTitle=Cài đặt %1
UninstallAppFullTitle=Gỡ cài đặt %1
ButtonNext=&Tiếp tục
ButtonInstall=&Cài đặt
ButtonBack=&Quay lại
ButtonCancel=Hủy
ButtonFinish=&Hoàn tất
ButtonYes=&Có
ButtonNo=&Không
WizardSelectTasks=Tùy chọn
SelectTasksDesc=Bạn muốn cài đặt thêm gì?
SelectTasksLabel2=Chọn rồi bấm Cài đặt.
WizardInstalling=Đang cài đặt
InstallingLabel=Đang cài [name] vào máy của bạn.
FinishedHeadingLabel=Đã cài xong [name]
FinishedLabel=Biểu tượng happyTelex nằm ở góc phải thanh tác vụ. Nếu không thấy, bấm mũi tên ^.
FinishedLabelNoIcons=Biểu tượng happyTelex nằm ở góc phải thanh tác vụ. Nếu không thấy, bấm mũi tên ^.
ClickFinish=
ExitSetupTitle=Thoát cài đặt
ExitSetupMessage=happyTelex chưa được cài. Bạn muốn thoát?
ConfirmUninstall=Gỡ %1 khỏi máy này?
UninstalledAll=Đã gỡ %1 khỏi máy này.

[Tasks]
Name: autostart; Description: "Mở happyTelex khi đăng nhập Windows"

[Files]
Source: "{#Exe}"; DestDir: "{app}"; DestName: "happyTelex.exe"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\..\NOTICE"; DestDir: "{app}"; DestName: "NOTICE.txt"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\happyTelex"; Filename: "{app}\happyTelex.exe"

[Registry]
; Same value as the menu item "Mở khi đăng nhập" (autostart.rs).
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "happyTelex"; ValueData: """{app}\happyTelex.exe"""; Tasks: autostart
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "happyTelex"; Flags: uninsdeletevalue dontcreatekey

[Run]
Filename: "{app}\happyTelex.exe"; Parameters: "--first-run"; Flags: nowait

[UninstallRun]
Filename: "{app}\happyTelex.exe"; Parameters: "--quit"; RunOnceId: "Quit"

[Code]
// An update replaces a running program: ask it to stop first.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
  Exe: String;
begin
  Exe := ExpandConstant('{app}\happyTelex.exe');
  if FileExists(Exe) then
    Exec(Exe, '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Result := '';
end;

// The learned words and excluded apps are the user's: ask before deleting.
procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Folder: String;
begin
  Folder := ExpandConstant('{localappdata}\Happy Telex');
  if (Step = usPostUninstall) and DirExists(Folder) and not UninstallSilent then
    if MsgBox('Xóa cả từ đã học và danh sách ứng dụng bỏ qua?', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
    begin
      DeleteFile(Folder + '\learned-words.json');
      DeleteFile(Folder + '\excluded-apps.json');
      RemoveDir(Folder);
    end;
end;
