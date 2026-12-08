; Setup Windows de D2R Save Manager : installe l'application (Java embarqué, backend, front compilé) et la fait tourner
; comme service Windows (WinSW), sous le compte système. Construit par installer/build.sh, qui prépare installer/build/stage.
;
; Paramètres de ligne de commande (installation silencieuse : /VERYSILENT), tous facultatifs :
;   /SAVESDIR=  /PORT=  /LANGUAGE=en|fr  /ITEMLANGUAGE=en|fr  /SCANINTERVAL=  /LIVESCAN=  /MULEREGEX=
;   /DBTYPE=h2|postgresql|mariadb|sqlserver  /H2PATH=  /DBHOST=  /DBPORT=  /DBNAME=  /DBUSER=  /DBPASSWORD=  /H2CONSOLE=0|1

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef StageDir
  #define StageDir "build\stage"
#endif
#ifndef OutputDir
  #define OutputDir "dist"
#endif

#define AppName "D2R Save Manager"
#define ServiceId "D2RSaveManager"
#define ServiceExe "D2RSaveManagerService"

[Setup]
AppId={{B0DFF296-C4B0-49EC-AC96-CC69D2AAD0EC}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=D2R Save Manager
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#OutputDir}
OutputBaseFilename=D2RSaveManager-setup-{#AppVersion}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
WizardSizePercent=110
UninstallDisplayName={#AppName}
UninstallDisplayIcon={app}\{#ServiceExe}.exe
CloseApplications=no

[Languages]
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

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
french.DbPageTitle=Base de données
french.DbPageDesc=Où l'application enregistre ce qu'elle lit dans les sauvegardes.
french.DbType=Type de base :
french.DbH2=H2 embarquée (fichier local, aucune installation)
french.H2Path=Fichier de la base H2 (sans extension) :
french.DbHost=Serveur :
french.DbPort=Port :
french.DbName=Nom de la base :
french.DbUser=Utilisateur :
french.DbPassword=Mot de passe :
french.H2Console=Activer la console H2 (/h2-console)
french.BadPort=Le port doit être un nombre entre 1 et 65535.
french.BadInterval=L'intervalle doit être un nombre entre 0 et 1440.
french.BadLive=Le scan en continu doit être un nombre de secondes entre 0 et 3600.
french.MissingSaves=Ce dossier n'existe pas :%n%1%n%nContinuer quand même ?
french.MissingDb=Indiquez le serveur, le port, le nom de la base et l'utilisateur.
french.StoppingService=Arrêt du service…
french.StartingService=Démarrage du service…
french.ServiceFailed=Le service n'a pas répondu à temps. Consultez les journaux :%n%1
french.OpenApp=Ouvrir D2R Save Manager
french.DeleteData=Supprimer aussi les données de l'application (base H2, réglages, cache, journaux) ?%n%1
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
english.DbPageTitle=Database
english.DbPageDesc=Where the application stores what it reads from the saves.
english.DbType=Database type:
english.DbH2=Embedded H2 (local file, nothing to install)
english.H2Path=H2 database file (without extension):
english.DbHost=Server:
english.DbPort=Port:
english.DbName=Database name:
english.DbUser=User:
english.DbPassword=Password:
english.H2Console=Enable the H2 console (/h2-console)
english.BadPort=The port must be a number between 1 and 65535.
english.BadInterval=The interval must be a number between 0 and 1440.
english.BadLive=The continuous scan must be a number of seconds between 0 and 3600.
english.MissingSaves=This folder does not exist:%n%1%n%nContinue anyway?
english.MissingDb=Enter the server, port, database name and user.
english.StoppingService=Stopping the service…
english.StartingService=Starting the service…
english.ServiceFailed=The service did not answer in time. See the logs:%n%1
english.OpenApp=Open D2R Save Manager
english.DeleteData=Also delete the application data (H2 database, settings, cache, logs)?%n%1

[Files]
Source: "{#StageDir}\runtime\*"; DestDir: "{app}\runtime"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#StageDir}\app\*"; DestDir: "{app}\app"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#StageDir}\web\*"; DestDir: "{app}\web"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#StageDir}\{#ServiceExe}.exe"; DestDir: "{app}"; Flags: ignoreversion
; Project license (Apache-2.0)
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
; MinGit (Git for Windows portable) : commit / push du dossier des sauvegardes (D2R_GIT)
Source: "{#StageDir}\git\*"; DestDir: "{app}\git"; Flags: ignoreversion recursesubdirs createallsubdirs

[InstallDelete]
; anciens fichiers du front (leurs noms changent à chaque version) et de MinGit
Type: filesandordirs; Name: "{app}\web"
Type: filesandordirs; Name: "{app}\git"

[INI]
Filename: "{group}\{#AppName}.url"; Section: "InternetShortcut"; Key: "URL"; String: "{code:AppUrl}"

[Icons]
; désinstallation depuis le menu Démarrer (aussi possible par « Applications installées » de Windows)
Name: "{group}\{cm:UninstallProgram,{#AppName}}"; Filename: "{uninstallexe}"

[UninstallDelete]
Type: files; Name: "{group}\{#AppName}.url"
Type: files; Name: "{app}\{#ServiceExe}.xml"
Type: filesandordirs; Name: "{app}\web"
Type: filesandordirs; Name: "{app}\git"

[Run]
Filename: "{code:AppUrl}"; Description: "{cm:OpenApp}"; Flags: postinstall shellexec nowait skipifsilent

[UninstallRun]
Filename: "{app}\{#ServiceExe}.exe"; Parameters: "stop"; Flags: runhidden waituntilterminated; RunOnceId: "StopService"
Filename: "{app}\{#ServiceExe}.exe"; Parameters: "uninstall"; Flags: runhidden waituntilterminated; RunOnceId: "RemoveService"

[Code]
const
  DbTypes = 'h2,postgresql,mariadb,sqlserver';

var
  AppPage, LangPage, ScanPage, DbPage: TWizardPage;
  SavesEdit, PortEdit, IntervalEdit, LiveEdit, MuleEdit: TNewEdit;
  LangCombo, ItemLangCombo, DbTypeCombo: TNewComboBox;
  H2PathEdit, DbHostEdit, DbPortEdit, DbNameEdit, DbUserEdit: TNewEdit;
  DbPasswordEdit: TPasswordEdit;
  H2PathLabel, DbHostLabel, DbPortLabel, DbNameLabel, DbUserLabel, DbPasswordLabel: TNewStaticText;
  H2PathButton: TNewButton;
  H2ConsoleCheck: TNewCheckBox;
  NextTop: Integer;

{ ------------------------------------------------------------------ valeurs }

{ dossier des données : réglages, cache, base H2 par défaut, journaux }
function DataDir(): String;
begin
  Result := ExpandConstant('{commonappdata}\D2RSaveManager');
end;

// paramètre /NOM=valeur de la ligne de commande (nom insensible à la casse) ; lu à la main, car la constante
// « param » d'Inno ne tolère ni barre verticale ni accolade dans la valeur (le motif des mules en contient)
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

{ valeur initiale : paramètre de ligne de commande, sinon valeur de l'installation précédente, sinon défaut }
function Initial(Param, Default: String): String;
begin
  if not CmdParam(Param, Result) then
    Result := GetPreviousData(Param, Default);
end;

function DbTypeKey(): String;
var
  Keys: TStringList;
begin
  Keys := TStringList.Create;
  try
    Keys.CommaText := DbTypes;
    Result := Keys[DbTypeCombo.ItemIndex];
  finally
    Keys.Free;
  end;
end;

function AppUrl(Param: String): String;
begin
  Result := 'http://127.0.0.1:' + Trim(PortEdit.Text) + '/';
end;

function LangKey(Combo: TNewComboBox): String;
begin
  if Combo.ItemIndex = 1 then Result := 'fr' else Result := 'en';
end;

{ ------------------------------------------------------------------ construction des pages }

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

{ hauteur d'une ligne « libellé + champ » }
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

procedure H2BrowseClick(Sender: TObject);
var
  Dir: String;
begin
  Dir := ExtractFileDir(H2PathEdit.Text);
  if BrowseForFolder(CustomMessage('H2Path'), Dir, True) then
    H2PathEdit.Text := AddBackslash(Dir) + 'd2r';
end;

procedure DbTypeChange(Sender: TObject);
var
  H2, Remote: Boolean;
  Key: String;
begin
  Key := DbTypeKey();
  H2 := Key = 'h2';
  Remote := not H2;
  H2PathLabel.Visible := H2;
  H2PathEdit.Visible := H2;
  H2PathButton.Visible := H2;
  H2ConsoleCheck.Visible := H2;
  DbHostLabel.Visible := Remote;
  DbHostEdit.Visible := Remote;
  DbPortLabel.Visible := Remote;
  DbPortEdit.Visible := Remote;
  DbNameLabel.Visible := Remote;
  DbNameEdit.Visible := Remote;
  DbUserLabel.Visible := Remote;
  DbUserEdit.Visible := Remote;
  DbPasswordLabel.Visible := Remote;
  DbPasswordEdit.Visible := Remote;
  { port par défaut du type choisi, si l'utilisateur n'en a pas saisi d'autre }
  if (Sender <> nil) and Remote then
  begin
    if Key = 'postgresql' then DbPortEdit.Text := '5432'
    else if Key = 'mariadb' then DbPortEdit.Text := '3306'
    else DbPortEdit.Text := '1433';
  end;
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
var
  Langs: array of String;
  I: Integer;
begin
  LangPage := CreateCustomPage(AppPage.ID, CustomMessage('LangPageTitle'), CustomMessage('LangPageDesc'));
  SetArrayLength(Langs, 2);
  Langs[0] := 'English';
  Langs[1] := 'Français';
  NextTop := 0;
  AddLabel(LangPage, CustomMessage('Language'), 0, LangPage.SurfaceWidth);
  if Initial('Language', 'fr') = 'fr' then I := 1 else I := 0;
  LangCombo := AddCombo(LangPage, Langs, I);
  NextTop := NextTop + RowHeight();
  AddLabel(LangPage, CustomMessage('ItemLanguage'), 0, LangPage.SurfaceWidth);
  if Initial('ItemLanguage', 'en') = 'fr' then I := 1 else I := 0;
  ItemLangCombo := AddCombo(LangPage, Langs, I);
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

procedure CreateDbPage();
var
  W, Half, Gap, BtnW, I, RowTop: Integer;
  Types: array of String;
  Keys: TStringList;
  Password: String;
begin
  DbPage := CreateCustomPage(ScanPage.ID, CustomMessage('DbPageTitle'), CustomMessage('DbPageDesc'));
  W := DbPage.SurfaceWidth;
  Gap := ScaleX(10);
  Half := (W - Gap) div 2;
  BtnW := ScaleX(90);
  SetArrayLength(Types, 4);
  Types[0] := CustomMessage('DbH2');
  Types[1] := 'PostgreSQL';
  Types[2] := 'MySQL / MariaDB';
  Types[3] := 'SQL Server';
  Keys := TStringList.Create;
  try
    Keys.CommaText := DbTypes;
    I := Keys.IndexOf(Initial('DbType', 'h2'));
  finally
    Keys.Free;
  end;
  if I < 0 then I := 0;
  NextTop := 0;
  AddLabel(DbPage, CustomMessage('DbType'), 0, W);
  DbTypeCombo := AddCombo(DbPage, Types, I);
  DbTypeCombo.OnChange := @DbTypeChange;
  NextTop := NextTop + RowHeight();
  RowTop := NextTop;

  { H2 : chemin du fichier et console }
  H2PathLabel := AddLabel(DbPage, CustomMessage('H2Path'), 0, W);
  H2PathEdit := AddEdit(DbPage, Initial('H2Path', DataDir() + '\db\d2r'), 0, W - BtnW - ScaleX(8));
  H2PathButton := TNewButton.Create(DbPage);
  H2PathButton.Parent := DbPage.Surface;
  H2PathButton.Caption := CustomMessage('Browse');
  H2PathButton.Left := W - BtnW;
  H2PathButton.Top := H2PathEdit.Top - ScaleY(1);
  H2PathButton.Width := BtnW;
  H2PathButton.Height := H2PathEdit.Height + ScaleY(2);
  H2PathButton.OnClick := @H2BrowseClick;
  H2ConsoleCheck := TNewCheckBox.Create(DbPage);
  H2ConsoleCheck.Parent := DbPage.Surface;
  H2ConsoleCheck.Caption := CustomMessage('H2Console');
  H2ConsoleCheck.Left := 0;
  H2ConsoleCheck.Top := NextTop + RowHeight();
  H2ConsoleCheck.Width := W;
  H2ConsoleCheck.Checked := Initial('H2Console', '0') = '1';

  { autre base : serveur et port, nom, utilisateur et mot de passe (même zone que les champs H2) }
  NextTop := RowTop;
  DbHostLabel := AddLabel(DbPage, CustomMessage('DbHost'), 0, W - ScaleX(100) - Gap);
  DbHostEdit := AddEdit(DbPage, Initial('DbHost', 'localhost'), 0, W - ScaleX(100) - Gap);
  DbPortLabel := AddLabel(DbPage, CustomMessage('DbPort'), W - ScaleX(100), ScaleX(100));
  DbPortEdit := AddEdit(DbPage, Initial('DbPort', '5432'), W - ScaleX(100), ScaleX(100));
  NextTop := NextTop + RowHeight();
  DbNameLabel := AddLabel(DbPage, CustomMessage('DbName'), 0, W);
  DbNameEdit := AddEdit(DbPage, Initial('DbName', 'd2r'), 0, W);
  NextTop := NextTop + RowHeight();
  DbUserLabel := AddLabel(DbPage, CustomMessage('DbUser'), 0, Half);
  DbUserEdit := AddEdit(DbPage, Initial('DbUser', 'd2r'), 0, Half);
  DbPasswordLabel := AddLabel(DbPage, CustomMessage('DbPassword'), Half + Gap, Half);
  DbPasswordEdit := TPasswordEdit.Create(DbPage);
  DbPasswordEdit.Parent := DbPage.Surface;
  DbPasswordEdit.Left := Half + Gap;
  DbPasswordEdit.Top := NextTop + ScaleY(16);
  DbPasswordEdit.Width := Half;
  { le mot de passe n'est jamais mémorisé (registre lisible par tous) : seulement en ligne de commande }
  if not CmdParam('DbPassword', Password) then Password := '';
  DbPasswordEdit.Text := Password;
  DbTypeChange(nil);
end;

procedure InitializeWizard();
begin
  CreateAppPage();
  CreateLangPage();
  CreateScanPage();
  CreateDbPage();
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
  SetPreviousData(PreviousDataKey, 'DbType', DbTypeKey());
  SetPreviousData(PreviousDataKey, 'H2Path', H2PathEdit.Text);
  SetPreviousData(PreviousDataKey, 'DbHost', Trim(DbHostEdit.Text));
  SetPreviousData(PreviousDataKey, 'DbPort', Trim(DbPortEdit.Text));
  SetPreviousData(PreviousDataKey, 'DbName', Trim(DbNameEdit.Text));
  SetPreviousData(PreviousDataKey, 'DbUser', Trim(DbUserEdit.Text));
  if H2ConsoleCheck.Checked then
    SetPreviousData(PreviousDataKey, 'H2Console', '1')
  else
    SetPreviousData(PreviousDataKey, 'H2Console', '0');
end;

{ ------------------------------------------------------------------ validation }

function InRange(S: String; Min, Max: Integer): Boolean;
var
  N: Integer;
begin
  N := StrToIntDef(Trim(S), -1);
  Result := (Trim(S) <> '') and (N >= Min) and (N <= Max);
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if CurPageID = AppPage.ID then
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
  end
  else if CurPageID = DbPage.ID then
  begin
    if (DbTypeKey() <> 'h2') and ((Trim(DbHostEdit.Text) = '') or not InRange(DbPortEdit.Text, 1, 65535)
        or (Trim(DbNameEdit.Text) = '') or (Trim(DbUserEdit.Text) = '')) then
    begin
      SuppressibleMsgBox(CustomMessage('MissingDb'), mbError, MB_OK, IDOK);
      Result := False;
    end;
  end;
end;

{ ------------------------------------------------------------------ fichiers de configuration }

function XmlEscape(S: String): String;
begin
  Result := S;
  StringChangeEx(Result, '&', '&amp;', True);
  StringChangeEx(Result, '<', '&lt;', True);
  StringChangeEx(Result, '>', '&gt;', True);
  StringChangeEx(Result, '"', '&quot;', True);
end;

function JsonEscape(S: String): String;
begin
  Result := S;
  StringChangeEx(Result, '\', '\\', True);
  StringChangeEx(Result, '"', '\"', True);
end;

{ URL JDBC de la base choisie }
function JdbcUrl(): String;
var
  Key, HostPort, Path: String;
begin
  Key := DbTypeKey();
  HostPort := Trim(DbHostEdit.Text) + ':' + Trim(DbPortEdit.Text);
  if Key = 'h2' then
  begin
    Path := Trim(H2PathEdit.Text);
    StringChangeEx(Path, '\', '/', True);
    Result := 'jdbc:h2:file:' + Path;
  end
  else if Key = 'postgresql' then
    Result := 'jdbc:postgresql://' + HostPort + '/' + Trim(DbNameEdit.Text)
  else if Key = 'mariadb' then
    Result := 'jdbc:mariadb://' + HostPort + '/' + Trim(DbNameEdit.Text)
  else
    Result := 'jdbc:sqlserver://' + HostPort + ';databaseName=' + Trim(DbNameEdit.Text)
      + ';encrypt=true;trustServerCertificate=true';
end;

function EnvLine(Name, Value: String): String;
begin
  Result := '  <env name="' + Name + '" value="' + XmlEscape(Value) + '"/>';
end;

{ configuration WinSW du service : Java embarqué, variables d'environnement de l'application, journaux }
procedure WriteServiceXml();
var
  L: TArrayOfString;
  Web, User, Password, Console: String;
begin
  Web := ExpandConstant('{app}\web\');
  StringChangeEx(Web, '\', '/', True);
  if DbTypeKey() = 'h2' then
  begin
    User := 'sa';
    Password := '';
  end
  else
  begin
    User := Trim(DbUserEdit.Text);
    Password := DbPasswordEdit.Text;
  end;
  if (DbTypeKey() = 'h2') and H2ConsoleCheck.Checked then Console := 'true' else Console := 'false';
  SetArrayLength(L, 22);
  L[0] := '<service>';
  L[1] := '  <id>{#ServiceId}</id>';
  L[2] := '  <name>{#AppName}</name>';
  L[3] := '  <description>Gestionnaire local des sauvegardes de Diablo II: Resurrected (http://127.0.0.1:' + Trim(PortEdit.Text) + '/)</description>';
  L[4] := '  <executable>%BASE%\runtime\bin\java.exe</executable>';
  L[5] := '  <arguments>-Xmx1g -Dfile.encoding=UTF-8 -Dd2r.settings-file="' + XmlEscape(DataDir()) + '\settings.json" -jar "%BASE%\app\d2r-save-manager.jar"</arguments>';
  L[6] := '  <workingdirectory>' + XmlEscape(DataDir()) + '</workingdirectory>';
  L[7] := '  <startmode>Automatic</startmode>';
  L[8] := '  <delayedAutoStart>true</delayedAutoStart>';
  L[9] := '  <stoptimeout>30 sec</stoptimeout>';
  L[10] := '  <onfailure action="restart" delay="10 sec"/>';
  L[11] := '  <logpath>' + XmlEscape(DataDir()) + '\logs</logpath>';
  L[12] := '  <log mode="roll-by-size"><sizeThreshold>10240</sizeThreshold><keepFiles>5</keepFiles></log>';
  L[13] := EnvLine('PORT', Trim(PortEdit.Text));
  L[14] := EnvLine('SPRING_WEB_RESOURCES_STATIC_LOCATIONS', 'file:' + Web);
  L[15] := EnvLine('D2R_LIVE_SCAN_SECONDS', Trim(LiveEdit.Text));
  L[16] := EnvLine('D2R_DB_URL', JdbcUrl());
  L[17] := EnvLine('D2R_DB_USER', User);
  L[18] := EnvLine('D2R_DB_PASSWORD', Password);
  L[19] := EnvLine('D2R_H2_CONSOLE', Console);
  L[20] := EnvLine('D2R_GIT', ExpandConstant('{app}') + '\git\cmd\git.exe');
  L[21] := '</service>';
  SaveStringsToUTF8FileWithoutBOM(ExpandConstant('{app}\{#ServiceExe}.xml'), L, False);
end;

// réglages modifiables ensuite dans l'interface : le setup réécrit ceux qu'il pose, et reprend les autres
// (copie des sauvegardes…) du fichier existant. L'application écrit ce fichier en ASCII (accents échappés)
// et une clé par ligne : il se relit sans perte ligne à ligne.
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
        // virgule après la ligne précédente, aucune après la dernière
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

{ ------------------------------------------------------------------ service }

function ServiceExists(): Boolean;
var
  Code: Integer;
begin
  Result := Exec(ExpandConstant('{sys}\sc.exe'), 'query {#ServiceId}', '', SW_HIDE, ewWaitUntilTerminated, Code)
    and (Code = 0);
end;

function RunHidden(FileName, Params: String): Integer;
begin
  if not Exec(FileName, Params, '', SW_HIDE, ewWaitUntilTerminated, Result) then
    Result := -1;
end;

{ arrête le service avant de remplacer ses fichiers (mise à jour) }
function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  if ServiceExists() then
  begin
    WizardForm.PreparingLabel.Caption := CustomMessage('StoppingService');
    RunHidden(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
      '-NoProfile -ExecutionPolicy Bypass -Command "Stop-Service -Name {#ServiceId} -ErrorAction SilentlyContinue"');
  end;
end;

{ attend que l'application réponde (au plus 2 minutes) }
function WaitForApp(): Boolean;
begin
  Result := RunHidden(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -ExecutionPolicy Bypass -Command "for ($i = 0; $i -lt 120; $i++) { try { $r = Invoke-WebRequest -UseBasicParsing -TimeoutSec 2 ''' + AppUrl('') + 'api/status''; if ($r.StatusCode -eq 200) { exit 0 } } catch { }; Start-Sleep -Seconds 1 }; exit 1"') = 0;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Svc, Xml: String;
begin
  if CurStep <> ssPostInstall then Exit;
  Svc := ExpandConstant('{app}\{#ServiceExe}.exe');
  Xml := ExpandConstant('{app}\{#ServiceExe}.xml');
  WriteServiceXml();
  { le mot de passe de la base est dans ce fichier : lisible seulement par le système et les administrateurs }
  RunHidden(ExpandConstant('{sys}\icacls.exe'), '"' + Xml + '" /inheritance:r /grant:r *S-1-5-18:F *S-1-5-32-544:F');
  WriteSettings();
  WizardForm.StatusLabel.Caption := CustomMessage('StartingService');
  if ServiceExists() then
    RunHidden(Svc, 'refresh')
  else
    RunHidden(Svc, 'install');
  RunHidden(Svc, 'start');
  if not WaitForApp() and not WizardSilent then
    MsgBox(FmtMessage(CustomMessage('ServiceFailed'), [DataDir() + '\logs']), mbError, MB_OK);
end;

{ à la désinstallation : les données sont gardées, sauf si l'utilisateur demande à les supprimer }
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if (CurUninstallStep = usPostUninstall) and DirExists(DataDir()) and not UninstallSilent then
    if MsgBox(FmtMessage(CustomMessage('DeleteData'), [DataDir()]), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
      DelTree(DataDir(), True, True, True);
end;
