; Windows setup of D2R Save Manager (Rust backend): installs d2r-save-manager.exe (the backend without a console),
; the compiled front end and the licences for the current user only (no administrator rights), and starts
; the backend when the user's session opens (Run key of HKCU). Built by installer/windows/build.sh, which prepares installer/build/stage.
;
; Command-line parameters (silent installation: /VERYSILENT), all optional:
;   /SAVESDIR=  /PORT=  /LANGUAGE=  /ITEMLANGUAGE=  /SCANINTERVAL=  /LIVESCAN=  /MULEREGEX=
; (/LANGUAGE and /ITEMLANGUAGE: a code of FillLangs, en or fr; any other value gives en)

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef StageDir
  #define StageDir "..\build\stage"
#endif
#ifndef OutputDir
  #define OutputDir "..\dist"
#endif

#define AppName "D2R Save Manager"
#define AppExe "d2r-save-manager.exe"
; name of the value of the Run key
#define RunValue "D2RSaveManager"

[Setup]
; not the AppId of the Java setup (administrator, Windows service): both are separate applications for Windows
AppId={{B12FCB64-6C26-48E7-B8B8-E4FC6ACA4894}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=D2R Save Manager
; per user: {autopf} is %LOCALAPPDATA%\Programs without administrator rights
DefaultDirName={autopf}\{#AppName}
; the folder page is shown on every installation, updates included (Inno's default "auto" hides it when a
; previous installation exists)
DisableDirPage=no
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#OutputDir}
OutputBaseFilename=D2RSaveManager-setup-{#AppVersion}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
WizardSizePercent=110
; icon of the setup; the executable embeds the same one (backend/crates/d2r-server/icons/)
SetupIconFile=d2r-save-manager.ico
UninstallDisplayName={#AppName}
UninstallDisplayIcon={app}\{#AppExe}
; the running backend is stopped by the [Code] (StopRunning), not by the Restart Manager
CloseApplications=no

[Languages]
; the first one is used when Windows is in a language that is not listed
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[CustomMessages]
french.AppPageTitle=Application
french.AppPageDesc=Dossier des sauvegardes du jeu et port de l'application.
french.SavesDir=Dossier des sauvegardes de Diablo II: Resurrected :
french.Port=Port (l'application n'écoute que sur cette machine) :
french.Browse=Parcourir…
french.LangPageTitle=Langues
french.LangPageDesc=Langue de l'interface et langue des objets (noms, propriétés).
french.Language=Langue de l'interface :
french.ItemLanguage=Langue des objets :
french.ScanPageTitle=Scans et mules
french.ScanPageDesc=Fréquence de lecture des sauvegardes et reconnaissance des mules.
french.ScanInterval=Intervalle entre deux scans, en minutes (0 = désactivé, 1440 au plus) :
french.LiveScan=Scan en continu pendant que le jeu tourne, en secondes (0 = désactivé) :
french.MuleRegex=Motif des mules (expression régulière sur le nom, insensible à la casse) :
french.BadPort=Le port doit être un nombre entre 1 et 65535.
french.BadInterval=L'intervalle doit être un nombre entre 0 et 1440.
french.BadLive=Le scan en continu doit être un nombre de secondes entre 0 et 3600.
french.MissingSaves=Ce dossier n'existe pas :%n%1%n%nContinuer quand même ?
french.StoppingApp=Arrêt de D2R Save Manager…
french.UninstallingPrevious=Désinstallation de l'installation précédente…
french.UninstallFailed=L'installation précédente dans %1 n'a pas pu être désinstallée (code %2). Désinstallez-la depuis les paramètres de Windows, puis relancez cette installation.
french.PreviousSame=La version %1 de D2R Save Manager est installée dans :%n%2%n%nElle sera désinstallée, puis la version %3 sera installée dans ce même dossier.%n%nVos données et vos préférences (réglages, historiques, journaux) sont conservées.%n%nOK pour continuer, Annuler pour annuler l'installation.
french.PreviousSameNoVersion=Une version précédente de D2R Save Manager est installée dans :%n%1%n%nElle sera désinstallée, puis la version %2 sera installée dans ce même dossier.%n%nVos données et vos préférences (réglages, historiques, journaux) sont conservées.%n%nOK pour continuer, Annuler pour annuler l'installation.
french.PreviousElsewhere=La version %1 de D2R Save Manager est installée dans un autre dossier :%n%2%n%nElle sera désinstallée et ce dossier supprimé, puis la version %3 sera installée dans :%n%4%n%nVos données et vos préférences (réglages, historiques, journaux) sont conservées.%n%nOK pour continuer, Annuler pour annuler l'installation.
french.PreviousElsewhereNoVersion=Une version précédente de D2R Save Manager est installée dans un autre dossier :%n%1%n%nElle sera désinstallée et ce dossier supprimé, puis la version %2 sera installée dans :%n%3%n%nVos données et vos préférences (réglages, historiques, journaux) sont conservées.%n%nOK pour continuer, Annuler pour annuler l'installation.
french.LaunchNow=Lancer D2R Save Manager maintenant (il se lance aussi à chaque ouverture de session)
french.ShortcutComment=Ouvre l'interface de D2R Save Manager (et le lance s'il ne tourne pas)
french.DeleteData=Supprimer aussi les données de l'application (réglages, historiques, journaux, listes de favoris et personnages mis de côté par une restauration) ?%n%1
french.GitPageTitle=Git
french.GitPageDesc=Facultatif, pour versionner les sauvegardes avec git.
french.GitPageMsg=Le commit et le push du dossier des sauvegardes vers un dépôt git après chaque sauvegarde nécessitent Git for Windows installé sur cet ordinateur (git dans le PATH) : https://git-scm.com/download/win%n%nL'installation ne l'inclut plus. Toutes les autres fonctionnalités de D2R Save Manager fonctionnent sans Git ; si Git manque alors que cette option est activée, l'application le signale dans son onglet Sauvegardes.
english.AppPageTitle=Application
english.AppPageDesc=Game save folder and application port.
english.SavesDir=Diablo II: Resurrected save folder:
english.Port=Port (the application only listens on this computer):
english.Browse=Browse…
english.LangPageTitle=Languages
english.LangPageDesc=Interface language and item language (names, properties).
english.Language=Interface language:
english.ItemLanguage=Item language:
english.ScanPageTitle=Scans and mules
english.ScanPageDesc=How often saves are read, and how mules are recognized.
english.ScanInterval=Interval between two scans, in minutes (0 = disabled, at most 1440):
english.LiveScan=Continuous scan while the game is running, in seconds (0 = disabled):
english.MuleRegex=Mule pattern (regular expression on the name, case-insensitive):
english.BadPort=The port must be a number between 1 and 65535.
english.BadInterval=The interval must be a number between 0 and 1440.
english.BadLive=The continuous scan must be a number of seconds between 0 and 3600.
english.MissingSaves=This folder does not exist:%n%1%n%nContinue anyway?
english.StoppingApp=Stopping D2R Save Manager…
english.UninstallingPrevious=Uninstalling the previous installation…
english.UninstallFailed=The previous installation in %1 could not be uninstalled (code %2). Uninstall it from Windows settings, then run this setup again.
english.PreviousSame=Version %1 of D2R Save Manager is installed in:%n%2%n%nIt will be uninstalled, then version %3 will be installed in the same folder.%n%nYour data and preferences (settings, histories, logs) are kept.%n%nOK to continue, Cancel to cancel the installation.
english.PreviousSameNoVersion=A previous version of D2R Save Manager is installed in:%n%1%n%nIt will be uninstalled, then version %2 will be installed in the same folder.%n%nYour data and preferences (settings, histories, logs) are kept.%n%nOK to continue, Cancel to cancel the installation.
english.PreviousElsewhere=Version %1 of D2R Save Manager is installed in another folder:%n%2%n%nIt will be uninstalled and that folder deleted, then version %3 will be installed in:%n%4%n%nYour data and preferences (settings, histories, logs) are kept.%n%nOK to continue, Cancel to cancel the installation.
english.PreviousElsewhereNoVersion=A previous version of D2R Save Manager is installed in another folder:%n%1%n%nIt will be uninstalled and that folder deleted, then version %2 will be installed in:%n%3%n%nYour data and preferences (settings, histories, logs) are kept.%n%nOK to continue, Cancel to cancel the installation.
english.LaunchNow=Start D2R Save Manager now (it also starts each time the session opens)
english.ShortcutComment=Opens the interface of D2R Save Manager (and starts it if it is not running)
english.DeleteData=Also delete the application data (settings, histories, logs, favourite lists and characters set aside by a restore)?%n%1
english.GitPageTitle=Git
english.GitPageDesc=Optional, for backing up the saves with git.
english.GitPageMsg=Committing and pushing the save folder to a git repository after each backup needs Git for Windows installed on this computer (git on the PATH): https://git-scm.com/download/win%n%nThe setup no longer includes it. Every other feature of D2R Save Manager works without Git; if Git is missing when this option is enabled, the application says so in its Backups tab.

[Files]
Source: "{#StageDir}\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\web\*"; DestDir: "{app}\web"; Flags: ignoreversion recursesubdirs createallsubdirs
; licences: the project (Apache-2.0), the game data, the crates embedded in the executable (cargo about)
Source: "{#StageDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\LICENSE-*.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\THIRD-PARTY-LICENSES.html"; DestDir: "{app}"; Flags: ignoreversion

[InstallDelete]
; old files of the front end (their names change with each version)
Type: filesandordirs; Name: "{app}\web"
; MinGit of a previous installation (setups up to 1.2 embedded it; git is now taken from the PATH)
Type: filesandordirs; Name: "{app}\git"
; files of the first test setups (console executable, separate icon), replaced by d2r-save-manager.exe
Type: files; Name: "{app}\d2r-server.exe"
Type: files; Name: "{app}\d2r-save-manager.ico"

[Registry]
; launch at logon, silent (without --open), with the arguments of the shortcut; removed by the uninstallation
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "{#RunValue}"; \
  ValueData: """{app}\{#AppExe}"" {code:ServerArgs}"; Flags: uninsdeletevalue

[Icons]
; --open: the interface opens in the browser once the server listens, or that of the backend already running
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"; Parameters: "{code:ServerArgs} --open"; WorkingDir: "{app}"; \
  Comment: "{cm:ShortcutComment}"
; uninstallation from the Start menu (also possible from the "Installed apps" of Windows)
Name: "{group}\{cm:UninstallProgram,{#AppName}}"; Filename: "{uninstallexe}"

[Run]
Filename: "{app}\{#AppExe}"; Parameters: "{code:ServerArgs} --open"; WorkingDir: "{app}"; Description: "{cm:LaunchNow}"; \
  Flags: postinstall nowait skipifsilent

[Code]
const
  // uninstall key written by the setups of this AppId (per user: HKCU only, PrivilegesRequired=lowest)
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{B12FCB64-6C26-48E7-B8B8-E4FC6ACA4894}_is1';

var
  AppPage, LangPage, ScanPage: TWizardPage;
  GitPage: TOutputMsgWizardPage;
  SavesEdit, PortEdit, IntervalEdit, LiveEdit, MuleEdit: TNewEdit;
  LangCombo, ItemLangCombo: TNewComboBox;
  // languages of the application, in the order of the lists: code written in settings.json, and name shown
  LangCodes, LangNames: TArrayOfString;
  NextTop: Integer;
  // set when the user cancels the installation from the previous-installation box: the wizard closes without
  // Inno's "Exit Setup?" confirmation (see CancelButtonClick)
  CancelledByUser: Boolean;

// ------------------------------------------------------------------ values

// data folder of the backend: settings, histories, logs; the default of d2r-server.exe (home folder of the
// user), so that a launch without arguments uses the same one
function DataDir(): String;
begin
  Result := ExpandConstant('{%USERPROFILE}\.d2r-save-manager');
end;

// command-line parameter /NAME=value (name case-insensitive); read by hand, because Inno's "param" constant
// accepts neither a vertical bar nor a brace in the value (the mule pattern contains some)
function CmdParam(Name: String; var Value: String): Boolean;
var
  I: Integer;
  Prefix: String;
begin
  Result := False;
  Prefix := '/' + Lowercase(Name) + '=';
  for I := 1 to ParamCount do
    if Pos(Prefix, Lowercase(ParamStr(I))) = 1 then
    begin
      Value := Copy(ParamStr(I), Length(Prefix) + 1, MaxInt);
      Result := True;
    end;
end;

// initial value: command-line parameter, else the value of the previous installation, else the default
function Initial(Param, Default: String): String;
begin
  if not CmdParam(Param, Result) then
    Result := GetPreviousData(Param, Default);
end;

procedure AddLang(Code, Name: String);
var
  N: Integer;
begin
  N := GetArrayLength(LangCodes);
  SetArrayLength(LangCodes, N + 1);
  SetArrayLength(LangNames, N + 1);
  LangCodes[N] := Code;
  LangNames[N] := Name;
end;

// the languages of the application (Language::ALL of d2r-core); the first one is the default
procedure FillLangs();
begin
  AddLang('en', 'English');
  AddLang('fr', 'Français');
end;

// position of a language in the lists, the default one for an unknown code
function LangIndex(Code: String): Integer;
var
  I: Integer;
begin
  Result := 0;
  for I := 0 to GetArrayLength(LangCodes) - 1 do
    if LangCodes[I] = Code then
      Result := I;
end;

function LangKey(Combo: TNewComboBox): String;
begin
  Result := LangCodes[Combo.ItemIndex];
end;

// arguments of d2r-server.exe (Run key, shortcut, launch at the end of the setup): its port and the compiled
// front end (git is the one of the PATH, the default of d2r.git). The front-end folder is written with "/" and
// its trailing "/" so that no backslash precedes a closing quote (\" would escape it when Windows splits the
// command line).
function ServerArgs(Param: String): String;
var
  Web: String;
begin
  Web := ExpandConstant('{app}\web\');
  StringChangeEx(Web, '\', '/', True);
  Result := '--d2r.port=' + Trim(PortEdit.Text)
    + ' "--d2r.web-dir=' + Web + '"';
end;

// ------------------------------------------------------------------ pages

function AddLabel(Page: TWizardPage; Caption: String; Left, Width: Integer): TNewStaticText;
begin
  Result := TNewStaticText.Create(Page);
  Result.Parent := Page.Surface;
  Result.Caption := Caption;
  Result.Left := Left;
  Result.Top := NextTop;
  Result.Width := Width;
  Result.AutoSize := False;
end;

function AddEdit(Page: TWizardPage; Value: String; Left, Width: Integer): TNewEdit;
begin
  Result := TNewEdit.Create(Page);
  Result.Parent := Page.Surface;
  Result.Left := Left;
  Result.Top := NextTop + ScaleY(16);
  Result.Width := Width;
  Result.Text := Value;
end;

function AddCombo(Page: TWizardPage; Items: array of String; Index: Integer): TNewComboBox;
var
  I: Integer;
begin
  Result := TNewComboBox.Create(Page);
  Result.Parent := Page.Surface;
  Result.Style := csDropDownList;
  Result.Left := 0;
  Result.Top := NextTop + ScaleY(16);
  Result.Width := Page.SurfaceWidth;
  for I := 0 to GetArrayLength(Items) - 1 do
    Result.Items.Add(Items[I]);
  Result.ItemIndex := Index;
end;

// height of a "label + field" row
function RowHeight(): Integer;
begin
  Result := ScaleY(16) + ScaleY(23) + ScaleY(10);
end;

procedure SavesBrowseClick(Sender: TObject);
var
  Dir: String;
begin
  Dir := SavesEdit.Text;
  if BrowseForFolder(CustomMessage('SavesDir'), Dir, False) then
    SavesEdit.Text := Dir;
end;

procedure CreateAppPage();
var
  W, BtnW: Integer;
  Btn: TNewButton;
begin
  AppPage := CreateCustomPage(wpSelectDir, CustomMessage('AppPageTitle'), CustomMessage('AppPageDesc'));
  W := AppPage.SurfaceWidth;
  BtnW := ScaleX(90);
  NextTop := 0;
  AddLabel(AppPage, CustomMessage('SavesDir'), 0, W);
  SavesEdit := AddEdit(AppPage, Initial('SavesDir', ExpandConstant('{%USERPROFILE}\Saved Games\Diablo II Resurrected')), 0, W - BtnW - ScaleX(8));
  Btn := TNewButton.Create(AppPage);
  Btn.Parent := AppPage.Surface;
  Btn.Caption := CustomMessage('Browse');
  Btn.Left := W - BtnW;
  Btn.Top := SavesEdit.Top - ScaleY(1);
  Btn.Width := BtnW;
  Btn.Height := SavesEdit.Height + ScaleY(2);
  Btn.OnClick := @SavesBrowseClick;
  NextTop := NextTop + RowHeight();
  AddLabel(AppPage, CustomMessage('Port'), 0, W);
  PortEdit := AddEdit(AppPage, Initial('Port', '8080'), 0, ScaleX(100));
end;

procedure CreateLangPage();
begin
  FillLangs();
  LangPage := CreateCustomPage(AppPage.ID, CustomMessage('LangPageTitle'), CustomMessage('LangPageDesc'));
  NextTop := 0;
  AddLabel(LangPage, CustomMessage('Language'), 0, LangPage.SurfaceWidth);
  LangCombo := AddCombo(LangPage, LangNames, LangIndex(Initial('Language', LangCodes[0])));
  NextTop := NextTop + RowHeight();
  AddLabel(LangPage, CustomMessage('ItemLanguage'), 0, LangPage.SurfaceWidth);
  ItemLangCombo := AddCombo(LangPage, LangNames, LangIndex(Initial('ItemLanguage', LangCodes[0])));
end;

procedure CreateScanPage();
var
  W: Integer;
begin
  ScanPage := CreateCustomPage(LangPage.ID, CustomMessage('ScanPageTitle'), CustomMessage('ScanPageDesc'));
  W := ScanPage.SurfaceWidth;
  NextTop := 0;
  AddLabel(ScanPage, CustomMessage('ScanInterval'), 0, W);
  IntervalEdit := AddEdit(ScanPage, Initial('ScanInterval', '10'), 0, ScaleX(100));
  NextTop := NextTop + RowHeight();
  AddLabel(ScanPage, CustomMessage('LiveScan'), 0, W);
  LiveEdit := AddEdit(ScanPage, Initial('LiveScan', '2'), 0, ScaleX(100));
  NextTop := NextTop + RowHeight();
  AddLabel(ScanPage, CustomMessage('MuleRegex'), 0, W);
  MuleEdit := AddEdit(ScanPage, Initial('MuleRegex', '^(Mule|Toto)'), 0, W);
end;

// information only: the commit / push of the saves needs Git for Windows, no longer embedded in the setup
procedure CreateGitPage();
begin
  GitPage := CreateOutputMsgPage(ScanPage.ID, CustomMessage('GitPageTitle'), CustomMessage('GitPageDesc'),
    CustomMessage('GitPageMsg'));
end;

procedure InitializeWizard();
begin
  CreateAppPage();
  CreateLangPage();
  CreateScanPage();
  CreateGitPage();
end;

procedure RegisterPreviousData(PreviousDataKey: Integer);
begin
  SetPreviousData(PreviousDataKey, 'SavesDir', SavesEdit.Text);
  SetPreviousData(PreviousDataKey, 'Port', Trim(PortEdit.Text));
  SetPreviousData(PreviousDataKey, 'Language', LangKey(LangCombo));
  SetPreviousData(PreviousDataKey, 'ItemLanguage', LangKey(ItemLangCombo));
  SetPreviousData(PreviousDataKey, 'ScanInterval', Trim(IntervalEdit.Text));
  SetPreviousData(PreviousDataKey, 'LiveScan', Trim(LiveEdit.Text));
  SetPreviousData(PreviousDataKey, 'MuleRegex', MuleEdit.Text);
end;

// ------------------------------------------------------------------ validation

function InRange(S: String; Min, Max: Integer): Boolean;
var
  N: Integer;
begin
  N := StrToIntDef(Trim(S), -1);
  Result := (Trim(S) <> '') and (N >= Min) and (N <= Max);
end;

// folder and uninstaller of the previous installation, read from its uninstall key; False when there is none
// or when its uninstaller no longer exists
function PreviousDir(var Dir, Uninstaller: String): Boolean;
begin
  Result := RegQueryStringValue(HKCU, UninstallKey, 'InstallLocation', Dir)
    and RegQueryStringValue(HKCU, UninstallKey, 'UninstallString', Uninstaller);
  if Result then
  begin
    Dir := RemoveBackslashUnlessRoot(Dir);
    Uninstaller := RemoveQuotes(Uninstaller);
    Result := (Dir <> '') and FileExists(Uninstaller);
  end;
end;

// folder chosen on the folder page, without its trailing backslash
function ChosenDir(): String;
begin
  Result := RemoveBackslashUnlessRoot(WizardDirValue);
end;

// confirmation asked on Next of the folder page when a previous installation exists, in the chosen folder or in
// another one: it is uninstalled (and, in another folder, that folder deleted) by PrepareToInstall. The installed
// version is DisplayVersion of the uninstall key; without it, the message does not name a version. There is no
// going back: OK goes on, Cancel ends the setup at once, before anything is touched (False is returned so that
// the wizard does not move on while it closes).
function ConfirmPrevious(Dir: String): Boolean;
var
  Version, Msg: String;
  Known: Boolean;
begin
  Known := RegQueryStringValue(HKCU, UninstallKey, 'DisplayVersion', Version) and (Trim(Version) <> '');
  if CompareText(Dir, ChosenDir()) = 0 then
  begin
    if Known then
      Msg := FmtMessage(CustomMessage('PreviousSame'), [Version, Dir, '{#AppVersion}'])
    else
      Msg := FmtMessage(CustomMessage('PreviousSameNoVersion'), [Dir, '{#AppVersion}']);
  end
  else if Known then
    Msg := FmtMessage(CustomMessage('PreviousElsewhere'), [Version, Dir, '{#AppVersion}', ChosenDir()])
  else
    Msg := FmtMessage(CustomMessage('PreviousElsewhereNoVersion'), [Dir, '{#AppVersion}', ChosenDir()]);
  Result := MsgBox(Msg, mbConfirmation, MB_OKCANCEL) = IDOK;
  if not Result then
  begin
    CancelledByUser := True;
    WizardForm.Close;
  end;
end;

// Cancel button or window close: after a Cancel in the previous-installation box, the setup ends without asking
// again; otherwise Inno's usual "Exit Setup?" confirmation
procedure CancelButtonClick(CurPageID: Integer; var Cancel, Confirm: Boolean);
begin
  if CancelledByUser then
    Confirm := False;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
var
  Dir, Uninstaller: String;
begin
  Result := True;
  // a previous installation, in the chosen folder or elsewhere: the user confirms before anything is touched
  // (OK goes on, Cancel ends the setup); a silent installation goes on without asking
  if (CurPageID = wpSelectDir) and not WizardSilent and PreviousDir(Dir, Uninstaller) then
    Result := ConfirmPrevious(Dir)
  else if CurPageID = AppPage.ID then
  begin
    if not InRange(PortEdit.Text, 1, 65535) then
    begin
      SuppressibleMsgBox(CustomMessage('BadPort'), mbError, MB_OK, IDOK);
      Result := False;
    end
    else if not DirExists(SavesEdit.Text) then
      Result := WizardSilent or
        (MsgBox(FmtMessage(CustomMessage('MissingSaves'), [SavesEdit.Text]), mbConfirmation, MB_YESNO) = IDYES);
  end
  else if CurPageID = ScanPage.ID then
  begin
    if not InRange(IntervalEdit.Text, 0, 1440) then
    begin
      SuppressibleMsgBox(CustomMessage('BadInterval'), mbError, MB_OK, IDOK);
      Result := False;
    end
    else if not InRange(LiveEdit.Text, 0, 3600) then
    begin
      SuppressibleMsgBox(CustomMessage('BadLive'), mbError, MB_OK, IDOK);
      Result := False;
    end;
  end;
end;

// ------------------------------------------------------------------ settings.json

function JsonEscape(S: String): String;
begin
  Result := S;
  StringChangeEx(Result, '\', '\\', True);
  StringChangeEx(Result, '"', '\"', True);
end;

// settings that can be changed later in the interface: the setup rewrites those it sets, and keeps the others
// (backups, copy folder, git…) from the existing file. The application writes this file in ASCII (non-ASCII
// escaped) with one key per line: it is re-read line by line without loss.
function IsSetupKey(Line: String): Boolean;
begin
  Result := (Pos('"savesDir"', Line) = 1) or (Pos('"language"', Line) = 1) or (Pos('"itemLanguage"', Line) = 1)
    or (Pos('"scanIntervalMinutes"', Line) = 1) or (Pos('"liveScanSeconds"', Line) = 1)
    or (Pos('"muleRegex"', Line) = 1);
end;

procedure WriteSettings();
var
  L, Old: TArrayOfString;
  I, N: Integer;
  S, F: String;
begin
  ForceDirectories(DataDir());
  F := DataDir() + '\settings.json';
  SetArrayLength(L, 7);
  L[0] := '{';
  L[1] := '  "savesDir" : "' + JsonEscape(SavesEdit.Text) + '",';
  L[2] := '  "language" : "' + LangKey(LangCombo) + '",';
  L[3] := '  "itemLanguage" : "' + LangKey(ItemLangCombo) + '",';
  L[4] := '  "scanIntervalMinutes" : ' + IntToStr(StrToIntDef(Trim(IntervalEdit.Text), 10)) + ',';
  L[5] := '  "liveScanSeconds" : ' + IntToStr(StrToIntDef(Trim(LiveEdit.Text), 2)) + ',';
  L[6] := '  "muleRegex" : "' + JsonEscape(MuleEdit.Text) + '"';
  N := 7;
  if LoadStringsFromFile(F, Old) then
    for I := 0 to GetArrayLength(Old) - 1 do
    begin
      S := Trim(Old[I]);
      if (Length(S) > 2) and (S[1] = '"') and not IsSetupKey(S) then
      begin
        if S[Length(S)] = ',' then
          S := Copy(S, 1, Length(S) - 1);
        // comma after the previous line, none after the last one
        L[N - 1] := L[N - 1] + ',';
        SetArrayLength(L, N + 1);
        L[N] := '  ' + S;
        N := N + 1;
      end;
    end;
  SetArrayLength(L, N + 1);
  L[N] := '}';
  SaveStringsToUTF8FileWithoutBOM(F, L, False);
end;

// ------------------------------------------------------------------ running backend

function RunHidden(FileName, Params: String): Integer;
begin
  if not Exec(FileName, Params, '', SW_HIDE, ewWaitUntilTerminated, Result) then
    Result := -1;
end;

// stops the backend of this installation before its files are replaced or removed. First "--quit": it asks the
// instance running on the same data folder (the default one: no argument changes it) to stop cleanly, and waits
// up to 10 s for its lock. Then, if an executable of {app} still runs (a version without --quit, or a stop that
// did not finish), its forced end; never another copy (a development build, for example).
procedure StopRunning();
var
  Exe, Dir: String;
begin
  Exe := ExpandConstant('{app}\{#AppExe}');
  if FileExists(Exe) then
    RunHidden(Exe, '--quit');
  Dir := ExpandConstant('{app}\');
  StringChangeEx(Dir, '''', '''''', True);
  RunHidden(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -ExecutionPolicy Bypass -Command "'
    + 'Get-Process -Name d2r-save-manager, d2r-server -ErrorAction SilentlyContinue '
    + '| Where-Object { $_.Path -and $_.Path.StartsWith(''' + Dir + ''', [StringComparison]::OrdinalIgnoreCase) } '
    + '| Stop-Process -Force -ErrorAction SilentlyContinue; exit 0"');
end;

// silent uninstallation of the previous installation: its uninstaller stops its own backend, removes its Run
// value and shortcuts (written again by this setup) and keeps the data folder (its question is skipped when
// silent). Returns an error message for PrepareToInstall when it fails, else ''.
function UninstallPrevious(Dir, Uninstaller: String): String;
var
  Code: Integer;
begin
  Result := '';
  if not Exec(Uninstaller, '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART', '', SW_HIDE, ewWaitUntilTerminated, Code)
    or (Code <> 0) then
    Result := FmtMessage(CustomMessage('UninstallFailed'), [Dir, IntToStr(Code)]);
end;

// True when Child is Parent or a folder inside it (paths without trailing backslash, case-insensitive)
function IsSameOrInside(Child, Parent: String): Boolean;
begin
  Result := (CompareText(Child, Parent) = 0)
    or (Pos(Lowercase(AddBackslash(Parent)), Lowercase(AddBackslash(Child))) = 1);
end;

// whether the folder of a previous installation in another folder may be deleted after its uninstallation,
// checked BEFORE it (its executable is removed by it). The folder comes from InstallLocation of the registry:
// a wrong value must never make the setup delete a folder that is not an installation of this application.
// So it must hold the executable of the application, not be a drive root, and contain neither the user profile
// (the data folder is in it), nor the data folder, nor the folder chosen for this installation.
function OldDirDeletable(Dir: String): Boolean;
begin
  Result := FileExists(AddBackslash(Dir) + '{#AppExe}')
    and (Length(Dir) > 3)
    and (CompareText(Dir, RemoveBackslashUnlessRoot(ExtractFileDrive(Dir))) <> 0)
    and not IsSameOrInside(ExpandConstant('{%USERPROFILE}'), Dir)
    and not IsSameOrInside(DataDir(), Dir)
    and not IsSameOrInside(ChosenDir(), Dir);
end;

// deletes what the uninstaller left in the old folder. The uninstaller removes its own executable once its
// process has ended, possibly just after Exec returns: a few attempts, half a second apart. A failure is not
// an error of the setup (the new installation does not need this folder).
procedure DeleteOldDir(Dir: String);
var
  I: Integer;
begin
  for I := 1 to 10 do
  begin
    if not DirExists(Dir) then
      Exit;
    DelTree(Dir, True, True, True);
    if DirExists(Dir) then
      Sleep(500);
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Dir, Uninstaller: String;
  Deletable: Boolean;
begin
  Result := '';
  // a previous installation, in the chosen folder or in another one (confirmed on the folder page): uninstalled
  // first with its own uninstaller, the setup stops if that fails; in another folder, that folder is then deleted
  if PreviousDir(Dir, Uninstaller) then
  begin
    // checked before the uninstallation, which removes the executable that the guard looks for
    Deletable := (CompareText(Dir, ChosenDir()) <> 0) and OldDirDeletable(Dir);
    WizardForm.PreparingLabel.Caption := CustomMessage('UninstallingPrevious');
    Result := UninstallPrevious(Dir, Uninstaller);
    if Result <> '' then
      Exit;
    if Deletable then
      DeleteOldDir(Dir);
  end;
  // a folder still holding files of an installation without uninstall key (or left by its uninstaller): its
  // backend is stopped before the files are replaced. After the uninstallation of the same folder, the folder
  // may no longer exist: nothing to stop, and [InstallDelete] ignores missing entries.
  if DirExists(ExpandConstant('{app}')) then
  begin
    WizardForm.PreparingLabel.Caption := CustomMessage('StoppingApp');
    StopRunning();
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    WriteSettings();
end;

// at uninstallation: the backend is stopped before its files are removed; the data are kept, unless the user
// asks to delete them
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    StopRunning()
  else if (CurUninstallStep = usPostUninstall) and DirExists(DataDir()) and not UninstallSilent then
    if MsgBox(FmtMessage(CustomMessage('DeleteData'), [DataDir()]), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
      DelTree(DataDir(), True, True, True);
end;
