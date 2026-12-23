; Built by scripts/release.py from the very same stage as the portable ZIP.
; /DAppVersion=... /DSourceDir=... /DOutputDir=... /DOutputBase=...
[Setup]
; The doubled opening brace escapes a literal "{" in Inno Setup.
AppId={{8F6C2B54-3D71-4A1E-9E28-7B5D1C904A3F}
AppName=桌面猪猪
AppVersion={#AppVersion}
AppVerName=桌面猪猪 {#AppVersion}
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Piggy\app
UsePreviousAppDir=yes
; The in-app updater replaces the entire app directory.
UninstallFilesDir={localappdata}\Piggy\uninstall
UninstallDisplayIcon={app}\piggy.exe
OutputDir={#OutputDir}
OutputBaseFilename={#OutputBase}
#if VER >= 0x06030000
ArchitecturesAllowed=x64compatible
#else
ArchitecturesAllowed=x64
#endif
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
DisableWelcomePage=yes
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
CloseApplications=no
RestartApplications=no
SetupMutex=PiggySetup-8F6C2B54-3D71-4A1E-9E28-7B5D1C904A3F

; Keep the built-in Default.isl as the fallback for uncommon system errors.
[LangOptions]
LanguageName=简体中文
LanguageID=$0804

[Messages]
SetupAppTitle=安装或更新桌面猪猪
SetupWindowTitle=%1 安装与更新
UninstallAppTitle=卸载桌面猪猪
UninstallAppFullTitle=卸载 %1
InformationTitle=提示
ConfirmTitle=请确认
ErrorTitle=出错了
SetupAlreadyRunning=安装向导已打开，请先完成上一次安装。
ErrorCreatingDir=无法创建文件夹“%1”
ExitSetupTitle=退出安装
ExitSetupMessage=安装尚未完成。确定要退出吗？
ButtonBack=上一步(&B)
ButtonNext=立即安装或更新(&N)
ButtonInstall=立即安装或更新(&I)
ButtonOK=确定
ButtonCancel=取消
ButtonYes=是(&Y)
ButtonNo=否(&N)
ButtonFinish=完成(&F)
WizardSelectTasks=安装或更新桌面猪猪
SelectTasksDesc=将为你安装桌面猪猪 {#AppVersion}
SelectTasksLabel2=安装时会自动关闭旧版，备份已有存档，并尝试导入旧版或便携版存档。
WizardPreparing=准备安装
PreparingDesc=正在关闭旧版并保护你的存档，请稍候。
CannotContinue=暂时无法继续，请解决以上问题后重新安装。
WizardInstalling=正在安装桌面猪猪
InstallingLabel=正在更新程序和全部素材，请稍候。
FinishedHeadingLabel=桌面猪猪已安装完成
FinishedLabelNoIcons=点击“完成”，就可以和小猪见面了。
FinishedLabel=你也可以从开始菜单打开桌面猪猪。
ClickFinish=点击“完成”退出安装向导。
SetupAborted=安装没有完成。请解决问题后重新运行安装程序。
AbortRetryIgnoreSelectAction=请选择接下来的操作。
AbortRetryIgnoreRetry=重试
AbortRetryIgnoreIgnore=跳过（不推荐）
AbortRetryIgnoreCancel=取消安装
RetryCancelSelectAction=请选择接下来的操作。
RetryCancelRetry=重试
RetryCancelCancel=取消
StatusCreateDirs=正在创建文件夹…
StatusExtractFiles=正在安装程序和素材…
StatusCreateIcons=正在创建快捷方式…
StatusCreateRegistryEntries=正在更新启动设置…
StatusSavingUninstall=正在保存卸载信息…
StatusRunProgram=正在启动桌面猪猪…
StatusRollback=正在撤销更改…
ErrorCopying=复制文件时出错：
ErrorReplacingExistingFile=替换现有文件时出错：
ErrorExecutingProgram=无法启动程序：%n%1
ConfirmUninstall=确定要卸载 %1 吗？存档和备份将保留。
WizardUninstalling=正在卸载桌面猪猪
StatusUninstalling=正在卸载 %1…
UninstallStatusLabel=正在移除 %1，请稍候。
UninstalledAll=%1 已卸载，存档和备份已保留。
UninstalledMost=%1 已卸载，部分文件需要手动清理。存档和备份已保留。

[Tasks]
Name: "desktopicon"; Description: "在桌面创建快捷方式"

[Icons]
Name: "{userprograms}\桌面猪猪"; Filename: "{app}\piggy.exe"; WorkingDir: "{app}"
Name: "{userdesktop}\桌面猪猪"; Filename: "{app}\piggy.exe"; WorkingDir: "{app}"; Tasks: desktopicon

; Only remove trees owned by the distribution. Never sweep the data root.
[InstallDelete]
Type: filesandordirs; Name: "{app}\assets\pigs\skins"
Type: filesandordirs; Name: "{app}\assets\wardrobe"
Type: filesandordirs; Name: "{app}\assets\extensions"
Type: filesandordirs; Name: "{app}\libexec\assets"
Type: filesandordirs; Name: "{app}\docs\screenshots"
Type: files; Name: "{app}\piggy-gpui.exe"
Type: files; Name: "{app}\piggy-scene.exe"

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[INI]
Filename: "{app}\piggy.install.ini"; Section: "Piggy"; Key: "Installed"; String: "1"

[UninstallDelete]
Type: files; Name: "{app}\piggy.install.ini"
Type: filesandordirs; Name: "{app}\assets\pigs\skins"
Type: filesandordirs; Name: "{app}\assets\wardrobe"
Type: filesandordirs; Name: "{app}\assets\extensions"
Type: filesandordirs; Name: "{app}\libexec\assets"
Type: filesandordirs; Name: "{app}\docs\screenshots"

[Run]
Filename: "{app}\piggy.exe"; WorkingDir: "{app}"; Description: "立即启动桌面猪猪"; Flags: postinstall nowait skipifsilent

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  NativeSave = 'piggy.save.json';
  Layout = 'room_layout.json';
  LegacySave = 'state.json';

function MoveFileEx(Existing, Dest: String; Flags: Cardinal): Boolean;
  external 'MoveFileExW@kernel32.dll stdcall';

function DataRoot: String;
begin
  Result := ExpandConstant('{localappdata}\Piggy\');
end;

function StopProcess(const ImageName: String; Force: Boolean): Boolean;
var
  Args: String;
  ExitCode: Integer;
begin
  Args := '/IM ' + ImageName + ' /T';
  if Force then Args := Args + ' /F';
  if not Exec(ExpandConstant('{sys}\taskkill.exe'), Args, '', SW_HIDE,
              ewWaitUntilTerminated, ExitCode) then
    RaiseException('无法关闭旧版，请先手动退出桌面猪猪。');
  { taskkill returns 128 when there is no matching process. }
  Result := ExitCode <> 128;
  if Force and Result and (ExitCode <> 0) then
    RaiseException('无法关闭 ' + ImageName + '，请退出旧版后重试。');
end;

procedure ClosePiggy;
var
  Names: array[0..3] of String;
  Running: array[0..3] of Boolean;
  I: Integer;
  WaitForExit: Boolean;
begin
  Names[0] := 'piggy.exe';
  Names[1] := 'piggy-gpui.exe';
  Names[2] := 'piggy-scene.exe';
  Names[3] := 'piggy-room.exe';
  WaitForExit := False;
  for I := 0 to 3 do begin
    Running[I] := StopProcess(Names[I], False);
    if Running[I] then WaitForExit := True;
  end;
  if WaitForExit then Sleep(1500);
  for I := 0 to 3 do
    if Running[I] then StopProcess(Names[I], True);
end;

function LastWrite(const Path: String): TFileTime;
var
  Rec: TFindRec;
begin
  if not FindFirst(Path, Rec) then
    RaiseException('无法读取存档时间：' + Path);
  Result := Rec.LastWriteTime;
  FindClose(Rec);
end;

function IsNewer(const Source, Target: String): Boolean;
var
  A, B: TFileTime;
begin
  A := LastWrite(Source);
  B := LastWrite(Target);
  Result := (A.dwHighDateTime > B.dwHighDateTime) or
    ((A.dwHighDateTime = B.dwHighDateTime) and
     (A.dwLowDateTime > B.dwLowDateTime));
end;

procedure CopyNew(const Source, Dest: String);
begin
#if VER >= 0x06050000
  if not CopyFile(Source, Dest, True) then
#else
  if not FileCopy(Source, Dest, True) then
#endif
    RaiseException('无法复制存档，请检查磁盘空间和文件权限：' + Dest);
end;

function BackupSave(const Name: String): String;
var
  Folder, Base: String;
  N: Integer;
begin
  Result := '';
  if not FileExists(DataRoot + Name) then Exit;
  Folder := DataRoot + 'backups\';
  if not ForceDirectories(Folder) then
    RaiseException('无法创建存档备份文件夹：' + Folder);
  Base := Folder + ChangeFileExt(Name, '') + '.pre-{#AppVersion}';
  Result := Base + '.json';
  N := 0;
  while FileExists(Result) do begin
    N := N + 1;
    Result := Base + '-' + IntToStr(N) + '.json';
  end;
  CopyNew(DataRoot + Name, Result);
end;

{ Stage beside the destination before replacing it in one filesystem operation. }
procedure ImportFile(const Source, Dest: String);
var
  Temp: String;
  N: Integer;
begin
  N := 0;
  repeat
    N := N + 1;
    Temp := Dest + '.import-' + IntToStr(N);
  until not FileExists(Temp);
  CopyNew(Source, Temp);
  { MOVEFILE_REPLACE_EXISTING or MOVEFILE_WRITE_THROUGH }
  if not MoveFileEx(Temp, Dest, 9) then begin
    DeleteFile(Temp);
    RaiseException('无法导入存档，原存档已保留：' + Dest);
  end;
end;

procedure ImportNative(const Folder: String);
var
  LayoutBackup: String;
  HasLayout: Boolean;
begin
  HasLayout := FileExists(Folder + Layout);
  if HasLayout then begin
    LayoutBackup := BackupSave(Layout);
    ImportFile(Folder + Layout, DataRoot + Layout);
  end;
  try
    ImportFile(Folder + NativeSave, DataRoot + NativeSave);
  except
    if HasLayout then begin
      if LayoutBackup <> '' then
        ImportFile(LayoutBackup, DataRoot + Layout)
      else
        DeleteFile(DataRoot + Layout);
    end;
    RaiseException(GetExceptionMessage);
  end;
end;

procedure ImportLegacySave;
var
  Sources: array[0..4] of String;
  I: Integer;
  Target, Candidate: String;
begin
  Sources[0] := AddBackslash(ExpandConstant('{src}'));
  Sources[1] := Sources[0] + 'save-data\';
  Sources[2] := AddBackslash(ExpandConstant('{app}'));
  Sources[3] := Sources[2] + 'save-data\';
  Sources[4] := ExpandConstant('{userappdata}\Piggy\');
  Target := DataRoot + NativeSave;
  { Only a newer portable save beside Setup can replace an existing save. }
  if FileExists(Target) then begin
    Candidate := '';
    for I := 0 to 1 do
      if FileExists(Sources[I] + NativeSave) then
        if IsNewer(Sources[I] + NativeSave, Target) then begin
          if Candidate = '' then
            Candidate := Sources[I]
          else if IsNewer(Sources[I] + NativeSave, Candidate + NativeSave) then
            Candidate := Sources[I];
        end;
    if Candidate <> '' then ImportNative(Candidate);
    Exit;
  end;
  for I := 0 to 4 do
    if FileExists(Sources[I] + NativeSave) then begin
      ImportNative(Sources[I]);
      Exit;
    end;
  { The app upgrades state.json on first launch. Preserve a pending import. }
  if FileExists(DataRoot + LegacySave) then Exit;
  for I := 0 to 4 do
    if FileExists(Sources[I] + LegacySave) then begin
      ImportFile(Sources[I] + LegacySave, DataRoot + LegacySave);
      Exit;
    end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  try
    ClosePiggy;
    if not ForceDirectories(DataRoot) then
      RaiseException('无法创建存档文件夹：' + DataRoot);
    BackupSave(NativeSave);
    ImportLegacySave;
  except
    Result := GetExceptionMessage;
  end;
end;

procedure RefreshAutostart;
begin
  if RegValueExists(HKCU, RunKey, 'Piggy') then
    if not RegWriteStringValue(HKCU, RunKey, 'Piggy', ExpandConstant('"{app}\piggy.exe"')) then
      SuppressibleMsgBox('未能更新开机自启，请在桌面猪猪设置中重新开启。',
                         mbInformation, MB_OK, IDOK);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then RefreshAutostart;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Command: String;
begin
  if CurUninstallStep = usUninstall then begin
    ClosePiggy;
    if RegQueryStringValue(HKCU, RunKey, 'Piggy', Command) then
      if CompareText(Command, ExpandConstant('"{app}\piggy.exe"')) = 0 then
        RegDeleteValue(HKCU, RunKey, 'Piggy');
  end;
end;
