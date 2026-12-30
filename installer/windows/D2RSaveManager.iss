; Windows setup of D2R Save Manager (Rust backend): installs d2r-save-manager.exe (the backend without a console),
; d2r-overlay.exe (the overlay above the game, started by the backend), the compiled front end and the licences for the current user only (no administrator rights), and starts
; the backend when the user's session opens (Run key of HKCU). Built by installer/windows/build.sh, which prepares installer/build/stage.
;
; Command-line parameters (silent installation: /VERYSILENT), all optional:
;   /SAVESDIR=  /PORT=  /DATADIR=  /LANGUAGE=  /ITEMLANGUAGE=  /GAMEKIND=  /HARDCORE=  /SCANINTERVAL=  /LIVESCAN=
;   /MULEREGEX=  /WEBVIEW2=
; (/LANGUAGE and /ITEMLANGUAGE: a code of FillLangs, en or fr; any other value gives en)
; (/GAMEKIND: rotw or expansion, any other value gives rotw; /HARDCORE: true or false, any other value gives
; false; each is ignored when settings.json already holds its key, see ModeKeyHeld)
; (/WEBVIEW2: true downloads and installs WebView2 when it is missing; without it, a silent installation never
; does, see OfferWebView2)
; (/DATADIR: the data folder; without it, the data folder already in use, else the default one)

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
; the overlay: the application looks for this program beside itself, under this name
#define OverlayExe "d2r-overlay.exe"
; name of the value of the Run key
#define RunValue "D2RSaveManager"
; user environment variable read by the application: the path of settings.json, whose folder is the data folder
#define SettingsVar "D2R_SETTINGS_FILE"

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
; the setup writes the user variable {#SettingsVar} and the uninstaller may remove it: both tell the running
; programs (the Explorer, which starts the shortcuts) to read their environment again
ChangesEnvironment=yes
; the box of WebView2 is ticked each time it is offered, whatever was answered in a previous installation
UsePreviousTasks=no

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
french.ModePageTitle=Mode de jeu
french.ModePageDesc=Mode de jeu affiché au premier lancement de l'application. Vous pouvez en changer à tout moment dans l'en-tête de l'application.
french.GameKind=Type de partie :
french.GameKindRotw=Reign of the Warlock
french.GameKindExpansion=Expansion
french.Hardcore=Softcore ou hardcore :
french.HardcoreFalse=Softcore
french.HardcoreTrue=Hardcore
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
french.DataPageTitle=Dossier de données
french.DataPageDesc=Où l'application range ses réglages, ses historiques et ses journaux.
french.DataPageMsg=L'application range dans ce dossier ses réglages, ses historiques, ses journaux, ses listes de favoris et les personnages mis de côté par une restauration. Il doit être hors du dossier des sauvegardes du jeu et hors du dossier d'installation.
french.DataDirRelative=Le dossier de données doit être un chemin complet, avec sa lettre de lecteur (par exemple C:\Dossier) :%n%1
french.DataDirRoot=Le dossier de données ne peut pas être la racine d'un lecteur ou d'un partage réseau. Choisissez un sous-dossier :%n%1
french.DataDirInSaves=Le dossier de données ne peut pas être dans le dossier des sauvegardes du jeu :%n%1
french.DataDirInApp=Le dossier de données ne peut pas être dans le dossier d'installation :%n%1
french.DataDirNotWritable=Impossible d'écrire dans ce dossier :%n%1
french.DataDirNotData=Ce dossier contient des fichiers mais pas de settings.json : ce n'est pas un dossier de données de D2R Save Manager.%n%1%n%nChoisissez un dossier vide, un nouveau dossier ou un dossier de données existant.
french.MoveData=Les données de l'application sont dans :%n%1%n%nLes déplacer, avec les réglages, vers le nouveau dossier ?%n%2%n%nOui : les données sont déplacées et l'ancien dossier est supprimé.%nNon : l'ancien dossier reste tel quel et l'application démarre dans le nouveau dossier.%nAnnuler : revenir au choix du dossier.
french.MoveConflicts=Ces fichiers existent déjà dans le nouveau dossier :%n%n%1%n%nOui : les remplacer par ceux de l'ancien dossier.%nNon : garder ceux du nouveau dossier.%nAnnuler : revenir au choix du dossier.
french.MoveConflictsMore=… et %1 autres
french.MovingData=Déplacement des données de l'application…
french.MoveFailed=Les données de l'application n'ont pas pu être déplacées vers :%n%1%n%nFichier en cause :%n%2%n%nL'ancien dossier est resté tel qu'il était et l'application continue de l'utiliser :%n%3
french.MoveOldNotDeleted=Les données ont été déplacées, mais l'ancien dossier n'a pas pu être supprimé entièrement :%n%1
french.OverlayGroup=Overlay au-dessus du jeu :
french.WebView2Task=Télécharger et installer Microsoft Edge WebView2. Il manque sur cet ordinateur. L'overlay en a besoin. Le reste de l'application fonctionne sans lui.
french.WebView2PageTitle=Téléchargement de WebView2
french.WebView2PageDesc=L'overlay a besoin de ce composant de Microsoft.
french.WebView2Installing=Installation de Microsoft Edge WebView2… Cela peut prendre quelques minutes.
french.WebView2Failed=Microsoft Edge WebView2 n'a pas pu être installé.%n%nD2R Save Manager fonctionne sans lui. L'overlay ne peut pas démarrer. Pour réessayer, relancez cette installation. Vous pouvez aussi installer WebView2 depuis :%n%1
english.AppPageTitle=Application
english.AppPageDesc=Game save folder and application port.
english.SavesDir=Diablo II: Resurrected save folder:
english.Port=Port (the application only listens on this computer):
english.Browse=Browse…
english.LangPageTitle=Languages
english.LangPageDesc=Interface language and item language (names, properties).
english.Language=Interface language:
english.ItemLanguage=Item language:
english.ModePageTitle=Game mode
english.ModePageDesc=The game mode the application shows at its first start. You can switch it at any time in the header of the application.
english.GameKind=Kind of game:
english.GameKindRotw=Reign of the Warlock
english.GameKindExpansion=Expansion
english.Hardcore=Softcore or hardcore:
english.HardcoreFalse=Softcore
english.HardcoreTrue=Hardcore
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
english.DataPageTitle=Data folder
english.DataPageDesc=Where the application keeps its settings, histories and logs.
english.DataPageMsg=The application keeps its settings, histories, logs, favourite lists and the characters set aside by a restore in this folder. It must be outside the game save folder and outside the installation folder.
english.DataDirRelative=The data folder must be a full path, with its drive letter (for example C:\Folder):%n%1
english.DataDirRoot=The data folder cannot be the root of a drive or of a network share. Choose a sub-folder:%n%1
english.DataDirInSaves=The data folder cannot be in the game save folder:%n%1
english.DataDirInApp=The data folder cannot be in the installation folder:%n%1
english.DataDirNotWritable=This folder cannot be written to:%n%1
english.DataDirNotData=This folder holds files but no settings.json: it is not a data folder of D2R Save Manager.%n%1%n%nChoose an empty folder, a new folder or an existing data folder.
english.MoveData=The application data are in:%n%1%n%nMove them, with the settings, to the new folder?%n%2%n%nYes: the data are moved and the old folder is deleted.%nNo: the old folder is left as it is and the application starts in the new folder.%nCancel: go back to the choice of the folder.
english.MoveConflicts=These files already exist in the new folder:%n%n%1%n%nYes: replace them with those of the old folder.%nNo: keep those of the new folder.%nCancel: go back to the choice of the folder.
english.MoveConflictsMore=… and %1 more
english.MovingData=Moving the application data…
english.MoveFailed=The application data could not be moved to:%n%1%n%nFile involved:%n%2%n%nThe old folder was left as it was and the application keeps using it:%n%3
english.MoveOldNotDeleted=The data were moved, but the old folder could not be deleted entirely:%n%1
english.OverlayGroup=Overlay above the game:
english.WebView2Task=Download and install Microsoft Edge WebView2. It is missing from this computer. The overlay needs it. The rest of the application works without it.
english.WebView2PageTitle=Downloading WebView2
english.WebView2PageDesc=The overlay needs this Microsoft component.
english.WebView2Installing=Installing Microsoft Edge WebView2… This can take a few minutes.
english.WebView2Failed=Microsoft Edge WebView2 could not be installed.%n%nD2R Save Manager works without it. The overlay cannot start. To try again, run this setup again. You can also install WebView2 from:%n%1

[Tasks]
; offered only when WebView2 is missing: without this entry, the setup shows no page of tasks
Name: "webview2"; Description: "{cm:WebView2Task}"; GroupDescription: "{cm:OverlayGroup}"; Check: OfferWebView2

[Files]
Source: "{#StageDir}\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\{#OverlayExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\web\*"; DestDir: "{app}\web"; Flags: ignoreversion recursesubdirs createallsubdirs
; licences: the project (Apache-2.0), the game data, the fonts of the interface, the loader of
; WebView2 linked in the overlay (LICENSE-*.txt), the crates embedded in the executables (cargo about)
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
; the data folder chosen in the setup, found by the application through this user variable (also read back by
; the next setup and by the uninstaller). No uninsdeletevalue: the uninstaller keeps it with the data folder
; and removes it in its [Code] only when no data folder is left (see CurUninstallStepChanged)
Root: HKCU; Subkey: "Environment"; ValueType: string; ValueName: "{#SettingsVar}"; \
  ValueData: "{code:SettingsFile}"

[Icons]
; --open: the interface opens in the browser once the server listens, or that of the backend already running
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"; Parameters: "{code:ServerArgs} --open"; WorkingDir: "{app}"; \
  Comment: "{cm:ShortcutComment}"
; uninstallation from the Start menu (also possible from the "Installed apps" of Windows)
Name: "{group}\{cm:UninstallProgram,{#AppName}}"; Filename: "{uninstallexe}"

[Run]
; the setup itself does not see the variable it has just written: this launch names the settings file
Filename: "{app}\{#AppExe}"; Parameters: "{code:LaunchArgs} --open"; WorkingDir: "{app}"; Description: "{cm:LaunchNow}"; \
  Flags: postinstall nowait skipifsilent

[Code]
const
  // uninstall key written by the setups of this AppId (per user: HKCU only, PrivilegesRequired=lowest)
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{B12FCB64-6C26-48E7-B8B8-E4FC6ACA4894}_is1';
  // files of the data folder: the settings, and what is never moved: the locks of the running application and of
  // the running overlay, and the folder where WebView2 keeps its files for the overlay (it creates it again)
  SettingsName = 'settings.json';
  LockName = 'd2r-save-manager.lock';
  OverlayLockName = 'd2r-overlay.lock';
  WebViewDirName = 'webview2';
  // suffix of a file copied by the data move until every copy is checked
  MoveSuffix = '.d2r-move';
  // file written then deleted to check that a folder can be written to
  ProbeName = 'd2r-save-manager-write-test.tmp';
  // conflicting files named in the question of the data move, the others being counted
  MaxConflictsShown = 15;
  // keys of the game mode in settings.json, with their quotes, as LineKey returns them: the kind of game
  // ("rotw" or "expansion") and hardcore (true or false). The setup writes each one only when the file does
  // not hold it, so they are not keys of IsSetupKey.
  KindKey = '"gameKind"';
  HardcoreKey = '"hardcore"';
  // values of the kind of game (GameKind::key of d2r-game-data), in the order of the list; the first is the default
  KindRotw = 'rotw';
  KindExpansion = 'expansion';
  // key where the updater of Microsoft Edge writes the version of the WebView2 runtime (value pv), documented by
  // Microsoft: https://learn.microsoft.com/microsoft-edge/webview2/concepts/distribution
  WebView2Key = 'SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';
  // Evergreen bootstrapper of WebView2: the official link of Microsoft, and its name in the temporary folder
  WebView2Url = 'https://go.microsoft.com/fwlink/p/?LinkId=2124703';
  WebView2Setup = 'MicrosoftEdgeWebview2Setup.exe';
  // page where the user finds WebView2 by hand
  WebView2Site = 'https://developer.microsoft.com/microsoft-edge/webview2/';

var
  AppPage, LangPage, ModePage, ScanPage: TWizardPage;
  DataPage: TInputDirWizardPage;
  // data folder in use before this setup (or this uninstallation) changes anything: the folder of the user
  // variable, else the default one; read once at start-up, before anything is changed (the uninstallation of
  // the previous installation removes the variable when its data folder does not exist)
  OldDataDir: String;
  // answers of the data page: move the data of OldDataDir to the chosen folder, and replace the files that the
  // chosen folder already holds with those of OldDataDir
  MoveData, ReplaceConflicts: Boolean;
  // set when the data move failed: the installation goes on with OldDataDir
  MoveFailed: Boolean;
  // uninstaller: the user asked to delete the data folder
  DeleteData: Boolean;
  GitPage: TOutputMsgWizardPage;
  WebView2Page: TDownloadWizardPage;
  SavesEdit, PortEdit, IntervalEdit, LiveEdit, MuleEdit: TNewEdit;
  LangCombo, ItemLangCombo: TNewComboBox;
  // game mode: the kind of game (Reign of the Warlock, Expansion) and softcore (first) or hardcore
  KindCombo, HardcoreCombo: TNewComboBox;
  // languages of the application, in the order of the lists: code written in settings.json, and name shown
  LangCodes, LangNames: TArrayOfString;
  NextTop: Integer;
  // set when the user cancels the installation from the previous-installation box: the wizard closes without
  // Inno's "Exit Setup?" confirmation (see CancelButtonClick)
  CancelledByUser: Boolean;

// ------------------------------------------------------------------ values

// True for a path with a drive letter ("C:\folder") or a network path ("\\server\share\folder")
function IsAbsolutePath(P: String): Boolean;
var
  Drive: String;
begin
  Drive := ExtractFileDrive(P);
  if Copy(P, 1, 2) = '\\' then
    Result := (Length(Drive) > 2) and (Pos('\', Copy(Drive, 3, MaxInt)) > 1) and (Drive[Length(Drive)] <> '\')
  else
    Result := (Length(Drive) = 2) and (Drive[2] = ':') and (Copy(P, 3, 1) = '\');
end;

// a path as typed, made comparable: trimmed, "/" read as "\", "." and ".." resolved, no trailing backslash;
// a path that is not absolute is only trimmed (DataDirError refuses it)
function NormalDir(S: String): String;
begin
  Result := Trim(S);
  StringChangeEx(Result, '/', '\', True);
  if IsAbsolutePath(Result) then
    Result := RemoveBackslashUnlessRoot(ExpandFileName(Result));
end;

// True when Child is Parent or a folder inside it (paths without trailing backslash, case-insensitive)
function IsSameOrInside(Child, Parent: String): Boolean;
begin
  Result := (CompareText(Child, Parent) = 0)
    or (Pos(Lowercase(AddBackslash(Parent)), Lowercase(AddBackslash(Child))) = 1);
end;

// folder of the game saves that the setup proposes
function DefaultSavesDir(): String;
begin
  Result := ExpandConstant('{%USERPROFILE}\Saved Games\Diablo II Resurrected');
end;

// default data folder of the backend (home folder of the user): the one of a launch without the variable
function DefaultDataDir(): String;
begin
  Result := ExpandConstant('{%USERPROFILE}\.d2r-save-manager');
end;

// data folder in use: the folder of the settings file named by the user variable (HKCU\Environment), else the
// default one; a value that is not an absolute path of a file is ignored
function ExistingDataDir(): String;
var
  F: String;
begin
  Result := DefaultDataDir();
  if RegQueryStringValue(HKCU, 'Environment', '{#SettingsVar}', F) then
  begin
    F := NormalDir(F);
    if IsAbsolutePath(F) and (ExtractFileDir(F) <> F) then
      Result := RemoveBackslashUnlessRoot(ExtractFileDir(F));
  end;
end;

// data folder typed on the data page
function ChosenDataDir(): String;
begin
  Result := NormalDir(DataPage.Values[0]);
end;

// data folder of this installation (settings written, variable, launch): the chosen one, or the one in use
// before when the data move failed. Setup only: the uninstaller uses OldDataDir.
function DataDir(): String;
begin
  if MoveFailed then
    Result := OldDataDir
  else
    Result := ChosenDataDir();
end;

// path of the settings file of a data folder
function SettingsPath(Dir: String): String;
begin
  Result := AddBackslash(Dir) + SettingsName;
end;

// argument that names the settings file, and so the data folder, of a launch or of a --quit. No backslash
// precedes its closing quote: it ends with the file name.
function SettingsArg(Dir: String): String;
begin
  Result := '"--d2r.settings-file=' + SettingsPath(Dir) + '"';
end;

// value of the user variable written by [Registry]
function SettingsFile(Param: String): String;
begin
  Result := SettingsPath(DataDir());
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

// the languages of the application (Language::ALL of d2r-game-data); the first one is the default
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
// front end (git is the one of the PATH, the default of d2r.git; the data folder is the one of the user
// variable). The front-end folder is written with "/" and its trailing "/" so that no backslash precedes a
// closing quote (\" would escape it when Windows splits the command line).
function ServerArgs(Param: String): String;
var
  Web: String;
begin
  Web := ExpandConstant('{app}\web\');
  StringChangeEx(Web, '\', '/', True);
  Result := '--d2r.port=' + Trim(PortEdit.Text)
    + ' "--d2r.web-dir=' + Web + '"';
end;

// arguments of the launch at the end of the setup: the same, and the settings file, because the setup started
// before the variable was written and passes its own environment on
function LaunchArgs(Param: String): String;
begin
  Result := ServerArgs(Param) + ' ' + SettingsArg(DataDir());
end;

// folder chosen on the installation folder page, without its trailing backslash
function ChosenDir(): String;
begin
  Result := RemoveBackslashUnlessRoot(WizardDirValue);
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
  SavesEdit := AddEdit(AppPage, Initial('SavesDir', DefaultSavesDir()), 0, W - BtnW - ScaleX(8));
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

// data folder: shown on every installation, with the folder given by /DATADIR, else the one in use
procedure CreateDataPage();
var
  Dir: String;
begin
  OldDataDir := ExistingDataDir();
  DataPage := CreateInputDirPage(AppPage.ID, CustomMessage('DataPageTitle'), CustomMessage('DataPageDesc'),
    CustomMessage('DataPageMsg'), False, '');
  DataPage.Add('');
  if not CmdParam('DataDir', Dir) then
    Dir := OldDataDir;
  DataPage.Values[0] := Dir;
end;

procedure CreateLangPage();
begin
  FillLangs();
  LangPage := CreateCustomPage(DataPage.ID, CustomMessage('LangPageTitle'), CustomMessage('LangPageDesc'));
  NextTop := 0;
  AddLabel(LangPage, CustomMessage('Language'), 0, LangPage.SurfaceWidth);
  LangCombo := AddCombo(LangPage, LangNames, LangIndex(Initial('Language', LangCodes[0])));
  NextTop := NextTop + RowHeight();
  AddLabel(LangPage, CustomMessage('ItemLanguage'), 0, LangPage.SurfaceWidth);
  ItemLangCombo := AddCombo(LangPage, LangNames, LangIndex(Initial('ItemLanguage', LangCodes[0])));
end;

// position in the list of the kinds of game of the kind given by /GAMEKIND: the Expansion for "expansion",
// Reign of the Warlock (the default) without the parameter or for any other value
function InitialKindIndex(): Integer;
var
  V: String;
begin
  Result := 0;
  if CmdParam('GameKind', V) and (V = KindExpansion) then
    Result := 1;
end;

// position in the list "softcore, hardcore" of the value given by /HARDCORE: hardcore for "true", softcore (the
// default) without the parameter or for any other value
function InitialHardcoreIndex(): Integer;
var
  V: String;
begin
  Result := 0;
  if CmdParam('Hardcore', V) and (V = 'true') then
    Result := 1;
end;

// game mode the application shows at its first start: shown only while settings.json does not hold both keys of
// the mode (see ShouldSkipPage). The lists never start from a previous installation nor from the file: the mode
// is switched in the application, and the setup never changes a mode the file holds.
procedure CreateModePage();
var
  Kinds, Cores: TArrayOfString;
begin
  ModePage := CreateCustomPage(LangPage.ID, CustomMessage('ModePageTitle'), CustomMessage('ModePageDesc'));
  SetArrayLength(Kinds, 2);
  Kinds[0] := CustomMessage('GameKindRotw');
  Kinds[1] := CustomMessage('GameKindExpansion');
  SetArrayLength(Cores, 2);
  Cores[0] := CustomMessage('HardcoreFalse');
  Cores[1] := CustomMessage('HardcoreTrue');
  NextTop := 0;
  AddLabel(ModePage, CustomMessage('GameKind'), 0, ModePage.SurfaceWidth);
  KindCombo := AddCombo(ModePage, Kinds, InitialKindIndex());
  NextTop := NextTop + RowHeight();
  AddLabel(ModePage, CustomMessage('Hardcore'), 0, ModePage.SurfaceWidth);
  HardcoreCombo := AddCombo(ModePage, Cores, InitialHardcoreIndex());
end;

procedure CreateScanPage();
var
  W: Integer;
begin
  ScanPage := CreateCustomPage(ModePage.ID, CustomMessage('ScanPageTitle'), CustomMessage('ScanPageDesc'));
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
  CreateDataPage();
  CreateLangPage();
  CreateModePage();
  CreateScanPage();
  CreateGitPage();
  WebView2Page := CreateDownloadPage(CustomMessage('WebView2PageTitle'), CustomMessage('WebView2PageDesc'), nil);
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

// ------------------------------------------------------------------ data folder

// True when Dir is Parent or inside it; an empty Parent (a field left blank) holds nothing
function InFolder(Dir, Parent: String): Boolean;
begin
  Result := (Parent <> '') and IsSameOrInside(Dir, Parent);
end;

// True when a folder holds at least one file or sub-folder
function HasEntries(Dir: String): Boolean;
var
  R: TFindRec;
begin
  Result := False;
  if FindFirst(AddBackslash(Dir) + '*', R) then
  try
    repeat
      if (R.Name <> '.') and (R.Name <> '..') then
        Result := True;
    until Result or not FindNext(R);
  finally
    FindClose(R);
  end;
end;

// Dir if it exists, else its nearest parent that does; '' when none does (a drive that is missing)
function NearestExisting(Dir: String): String;
var
  Parent: String;
begin
  Result := Dir;
  while not DirExists(Result) do
  begin
    Parent := ExtractFileDir(Result);
    if (Parent = Result) or (Parent = '') then
    begin
      Result := '';
      Exit;
    end;
    Result := Parent;
  end;
end;

// True when the folder can be created (if missing) and written to: it is created, a file is written in it and
// deleted, then the folders created for the test are removed (RemoveDir only removes an empty folder)
function IsWritable(Dir: String): Boolean;
var
  Base, Probe, D: String;
begin
  Base := NearestExisting(Dir);
  Result := (Base <> '') and ForceDirectories(Dir);
  if Result then
  begin
    Probe := AddBackslash(Dir) + ProbeName;
    Result := SaveStringToFile(Probe, '', False);
    DeleteFile(Probe);
  end;
  D := Dir;
  while (Base <> '') and (Length(D) > Length(Base)) do
  begin
    RemoveDir(D);
    D := ExtractFileDir(D);
  end;
end;

// True for the root of a drive ("D:\") or of a network share ("\\server\share"), for an absolute path without
// trailing backslash (but the one of a drive root)
function IsRootDir(Dir: String): Boolean;
begin
  Result := CompareText(AddBackslash(Dir), AddBackslash(ExtractFileDrive(Dir))) = 0;
end;

// why a data folder is refused, as a message; '' when it is accepted. Refused: a path that is not absolute, the
// root of a drive or of a network share (the uninstaller may delete the data folder), a
// folder in the game saves (the folder typed in the setup and the default one: the scan would read it), a
// folder in the installation folder (removed by an update or an uninstallation), a folder that cannot be
// written to, and an existing folder that holds files but no settings file (not a data folder: the uninstaller
// may delete the data folder). The folder already in use is never refused for its content.
function DataDirError(Dir: String): String;
begin
  Result := '';
  if not IsAbsolutePath(Dir) then
    Result := 'DataDirRelative'
  else if IsRootDir(Dir) then
    Result := 'DataDirRoot'
  else if InFolder(Dir, NormalDir(SavesEdit.Text)) or InFolder(Dir, DefaultSavesDir()) then
    Result := 'DataDirInSaves'
  else if InFolder(Dir, ChosenDir()) then
    Result := 'DataDirInApp'
  else if not IsWritable(Dir) then
    Result := 'DataDirNotWritable'
  else if (CompareText(Dir, OldDataDir) <> 0) and HasEntries(Dir) and not FileExists(SettingsPath(Dir)) then
    Result := 'DataDirNotData';
  if Result <> '' then
    Result := FmtMessage(CustomMessage(Result), [Dir]);
end;

// True for a sub-folder of the old data folder that the data move leaves where it is: one that is, or holds,
// the new data folder or the installation folder
function KeptOut(Path, NewDir: String): Boolean;
begin
  Result := IsSameOrInside(NewDir, Path) or IsSameOrInside(ChosenDir(), Path);
end;

// True for an entry at the root of the data folder that the data move never copies, and deletes with the old
// folder: the two locks, and the files of WebView2, which its processes may still hold for a moment after the end
// of the overlay (a file that cannot be read would make the whole move fail). An export leaves them out too.
function NeverMoved(Name: String): Boolean;
begin
  Result := (CompareText(Name, LockName) = 0) or (CompareText(Name, OverlayLockName) = 0)
    or (CompareText(Name, WebViewDirName) = 0);
end;

// adds to Files the files of the data folder Root to move to NewDir, as paths relative to Root, sub-folders
// included (Rel is the sub-folder being read, '' or ending with a backslash). Left out: the
// entries of NeverMoved, and the sub-folders of KeptOut.
procedure AddFiles(Root, Rel, NewDir: String; var Files: TArrayOfString);
var
  R: TFindRec;
  N: Integer;
begin
  if FindFirst(AddBackslash(Root) + Rel + '*', R) then
  try
    repeat
      if (R.Name <> '.') and (R.Name <> '..') and ((Rel <> '') or not NeverMoved(R.Name)) then
      begin
        if (R.Attributes and FILE_ATTRIBUTE_DIRECTORY) <> 0 then
        begin
          if not KeptOut(AddBackslash(Root) + Rel + R.Name, NewDir) then
            AddFiles(Root, Rel + R.Name + '\', NewDir, Files);
        end
        else
        begin
          N := GetArrayLength(Files);
          SetArrayLength(Files, N + 1);
          Files[N] := Rel + R.Name;
        end;
      end;
    until not FindNext(R);
  finally
    FindClose(R);
  end;
end;

// True for the settings file of a data folder (merged by the move, never a conflict)
function IsSettings(Rel: String): Boolean;
begin
  Result := CompareText(Rel, SettingsName) = 0;
end;

// the files of Files that NewDir already holds, the settings file excepted, one per line; at most
// MaxConflictsShown are named, the others counted. '' when there is none.
function ConflictList(Files: TArrayOfString; NewDir: String): String;
var
  I, N: Integer;
begin
  Result := '';
  N := 0;
  for I := 0 to GetArrayLength(Files) - 1 do
    if not IsSettings(Files[I]) and FileExists(AddBackslash(NewDir) + Files[I]) then
    begin
      N := N + 1;
      if N <= MaxConflictsShown then
        Result := Result + Files[I] + #13#10;
    end;
  if N > MaxConflictsShown then
    Result := Result + FmtMessage(CustomMessage('MoveConflictsMore'), [IntToStr(N - MaxConflictsShown)]);
  Result := Trim(Result);
end;

// questions asked on Next of the data page when the chosen folder is not the one in use and the one in use holds
// files: move the data (MoveData), then, if the chosen folder already holds files of the same names, which ones
// to keep, asked once for all (ReplaceConflicts). The move itself is made by PrepareToInstall, once the
// application is stopped. A silent installation asks nothing and moves nothing. False when the user cancels:
// the wizard stays on the page.
function AskMove(NewDir: String): Boolean;
var
  Files: TArrayOfString;
  Clash: String;
  Answer: Integer;
begin
  Result := True;
  MoveData := False;
  ReplaceConflicts := False;
  if WizardSilent or (CompareText(NewDir, OldDataDir) = 0) then
    Exit;
  AddFiles(OldDataDir, '', NewDir, Files);
  if GetArrayLength(Files) = 0 then
    Exit;
  Answer := MsgBox(FmtMessage(CustomMessage('MoveData'), [OldDataDir, NewDir]), mbConfirmation, MB_YESNOCANCEL);
  Result := Answer <> IDCANCEL;
  MoveData := Answer = IDYES;
  Clash := ConflictList(Files, NewDir);
  if MoveData and (Clash <> '') then
  begin
    Answer := MsgBox(FmtMessage(CustomMessage('MoveConflicts'), [Clash]), mbConfirmation, MB_YESNOCANCEL);
    Result := Answer <> IDCANCEL;
    ReplaceConflicts := Answer = IDYES;
  end;
end;

// Next of the data page: the folder is checked, then the move is proposed
function DataPageNext(): Boolean;
var
  Msg: String;
begin
  Msg := DataDirError(ChosenDataDir());
  Result := Msg = '';
  if Result then
    Result := AskMove(ChosenDataDir())
  else
    SuppressibleMsgBox(Msg, mbError, MB_OK, IDOK);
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

// ------------------------------------------------------------------ WebView2

// True when the updater of Microsoft Edge names a version of WebView2 under a root key
function WebView2In(RootKey: Integer): Boolean;
var
  Version: String;
begin
  Result := RegQueryStringValue(RootKey, WebView2Key, 'pv', Version);
  Version := Trim(Version);
  Result := Result and (Version <> '') and (Version <> '0.0.0.0');
end;

// True when WebView2, which shows the pages of the overlay, is installed neither for the computer (32-bit view of
// the registry on a 64-bit Windows, then the 64-bit one) nor for the user
function WebView2Missing(): Boolean;
begin
  Result := not (WebView2In(HKLM32) or WebView2In(HKLM64) or WebView2In(HKCU));
end;

// whether the task of WebView2 exists: only when it is missing. A silent installation asks nothing: it downloads
// a program of Microsoft only when /WEBVIEW2=true asks for it.
function OfferWebView2(): Boolean;
var
  V: String;
begin
  Result := WebView2Missing() and (not WizardSilent or (CmdParam('WebView2', V) and (V = 'true')));
end;

// what is said when WebView2 could not be installed: never an error of the setup, the application works without it.
// A silent installation shows nothing. The failure is only in the log of the setup, which exists only with /LOG.
procedure WebView2FailedBox();
begin
  if not WizardSilent then
    SuppressibleMsgBox(FmtMessage(CustomMessage('WebView2Failed'), [WebView2Site]), mbInformation, MB_OK, IDOK);
end;

// on Next of the ready page, before anything is touched: downloads the bootstrapper of WebView2, when its task is
// chosen, into the temporary folder of the setup. Without it (failure, or download stopped by the user), the
// installation goes on.
procedure DownloadWebView2();
begin
  if not WizardIsTaskSelected('webview2') then
    Exit;
  WebView2Page.Clear;
  // no hash: Microsoft replaces this file with each version, only HTTPS vouches for it
  WebView2Page.Add(WebView2Url, WebView2Setup, '');
  WebView2Page.Show;
  try
    try
      WebView2Page.Download;
    except
      if WebView2Page.AbortedByUser then
        Log('Download of WebView2 stopped by the user')
      else
      begin
        Log('Download of WebView2 failed: ' + GetExceptionMessage);
        WebView2FailedBox();
      end;
    end;
  finally
    WebView2Page.Hide;
  end;
end;

// once the application is installed: runs the bootstrapper downloaded before, if there is one. It installs
// WebView2 for the user only, as the setup has no administrator rights.
procedure InstallWebView2();
var
  Setup: String;
  Code: Integer;
begin
  Setup := ExpandConstant('{tmp}\') + WebView2Setup;
  if not WizardIsTaskSelected('webview2') or not FileExists(Setup) then
    Exit;
  WizardForm.StatusLabel.Caption := CustomMessage('WebView2Installing');
  WizardForm.FilenameLabel.Caption := '';
  if not Exec(Setup, '/silent /install', '', SW_HIDE, ewWaitUntilTerminated, Code) then
    Log('WebView2 cannot be installed: ' + SysErrorMessage(Code))
  else
    Log('Setup of WebView2 ended with the code ' + IntToStr(Code));
  if WebView2Missing() then
    WebView2FailedBox();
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
  else if CurPageID = DataPage.ID then
    Result := DataPageNext()
  else if CurPageID = wpReady then
    DownloadWebView2()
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
// escaped) with one key per line: it is re-read line by line without loss. The keys of the game mode (KindKey,
// HardcoreKey) are not listed here: the setup only adds them when they are missing (see WriteSettings).
function IsSetupKey(Line: String): Boolean;
begin
  Result := (Pos('"savesDir"', Line) = 1) or (Pos('"language"', Line) = 1) or (Pos('"itemLanguage"', Line) = 1)
    or (Pos('"scanIntervalMinutes"', Line) = 1) or (Pos('"liveScanSeconds"', Line) = 1)
    or (Pos('"muleRegex"', Line) = 1);
end;

// the "key : value" lines of a settings file, trimmed and without their trailing comma; none for a missing file
procedure KeyLines(FileName: String; var Lines: TArrayOfString);
var
  Raw: TArrayOfString;
  I, N: Integer;
  S: String;
begin
  N := 0;
  SetArrayLength(Lines, 0);
  if LoadStringsFromFile(FileName, Raw) then
    for I := 0 to GetArrayLength(Raw) - 1 do
    begin
      S := Trim(Raw[I]);
      if (Length(S) > 2) and (S[1] = '"') then
      begin
        if S[Length(S)] = ',' then
          S := Copy(S, 1, Length(S) - 1);
        SetArrayLength(Lines, N + 1);
        Lines[N] := S;
        N := N + 1;
      end;
    end;
end;

// the key of such a line, with its quotes: "savesDir"
function LineKey(Line: String): String;
begin
  Result := Copy(Line, 1, Pos('"', Copy(Line, 2, MaxInt)) + 1);
end;

// True when one of such lines has the key Key (with its quotes), whatever its value
function HasKey(Lines: TArrayOfString; Key: String): Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 0 to GetArrayLength(Lines) - 1 do
    if LineKey(Lines[I]) = Key then
      Result := True;
end;

// True when a settings file holds the key Key; False for a missing file
function FileHasKey(FileName, Key: String): Boolean;
var
  Lines: TArrayOfString;
begin
  KeyLines(FileName, Lines);
  Result := HasKey(Lines, Key);
end;

// True when the settings file this installation will end with already holds a key of the game mode: the file
// of the data folder of the installation, or, when the data are about to be moved, the file of the old data
// folder, whose keys win in the merge (MergedSettings). Such a key is never written by the setup, whatever its
// value (the old value "warlock" of the kind included) and whatever /GAMEKIND or /HARDCORE give.
function ModeKeyHeld(Key: String): Boolean;
begin
  Result := FileHasKey(SettingsPath(DataDir()), Key)
    or (MoveData and FileHasKey(SettingsPath(OldDataDir), Key));
end;

// the page of the game mode is skipped when the settings already hold both keys of the mode: the mode chosen in
// the application is never asked again. Read each time the page is reached, the data folder being chosen on an
// earlier page.
function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := (PageID = ModePage.ID) and ModeKeyHeld(KindKey) and ModeKeyHeld(HardcoreKey);
end;

// the value of the list of the kinds of game, as written in settings.json
function ChosenKind(): String;
begin
  if KindCombo.ItemIndex = 1 then
    Result := KindExpansion
  else
    Result := KindRotw;
end;

// the value of the list "softcore, hardcore", as written in settings.json
function ChosenHardcore(): String;
begin
  if HardcoreCombo.ItemIndex = 1 then
    Result := 'true'
  else
    Result := 'false';
end;

// adds a line to such lines
procedure AddLine(var Lines: TArrayOfString; Line: String);
var
  N: Integer;
begin
  N := GetArrayLength(Lines);
  SetArrayLength(Lines, N + 1);
  Lines[N] := Line;
end;

// writes a settings file from such lines, in the format of the application: one key per line, a comma after
// each line but the last
function SaveKeyLines(FileName: String; Lines: TArrayOfString): Boolean;
var
  L: TArrayOfString;
  I, N: Integer;
begin
  N := GetArrayLength(Lines);
  SetArrayLength(L, N + 2);
  L[0] := '{';
  for I := 0 to N - 1 do
  begin
    L[I + 1] := '  ' + Lines[I];
    if I < N - 1 then
      L[I + 1] := L[I + 1] + ',';
  end;
  L[N + 1] := '}';
  Result := SaveStringsToUTF8FileWithoutBOM(FileName, L, False);
end;

// writes the settings file of the data folder of the installation (after the data move, when there is one):
// the keys of IsSetupKey with the values of the wizard, then the other lines of the existing file as they are,
// then each key of the game mode that the existing file does not hold, with the value of the page of the game
// mode. A key of the game mode that the file holds is one of its kept lines: never written twice, never changed.
procedure WriteSettings();
var
  L, Old: TArrayOfString;
  I: Integer;
  F: String;
begin
  ForceDirectories(DataDir());
  F := SettingsPath(DataDir());
  AddLine(L, '"savesDir" : "' + JsonEscape(SavesEdit.Text) + '"');
  AddLine(L, '"language" : "' + LangKey(LangCombo) + '"');
  AddLine(L, '"itemLanguage" : "' + LangKey(ItemLangCombo) + '"');
  AddLine(L, '"scanIntervalMinutes" : ' + IntToStr(StrToIntDef(Trim(IntervalEdit.Text), 10)));
  AddLine(L, '"liveScanSeconds" : ' + IntToStr(StrToIntDef(Trim(LiveEdit.Text), 2)));
  AddLine(L, '"muleRegex" : "' + JsonEscape(MuleEdit.Text) + '"');
  KeyLines(F, Old);
  for I := 0 to GetArrayLength(Old) - 1 do
    if not IsSetupKey(Old[I]) then
      AddLine(L, Old[I]);
  if not HasKey(Old, KindKey) then
    AddLine(L, KindKey + ' : "' + ChosenKind() + '"');
  if not HasKey(Old, HardcoreKey) then
    AddLine(L, HardcoreKey + ' : ' + ChosenHardcore());
  SaveKeyLines(F, L);
end;

// settings of a data move: every key of the old folder with its value, then the keys that only the new folder
// has
procedure MergedSettings(OldFile, NewFile: String; var Lines: TArrayOfString);
var
  Extra: TArrayOfString;
  I, J, N: Integer;
  Known: Boolean;
begin
  KeyLines(OldFile, Lines);
  KeyLines(NewFile, Extra);
  N := GetArrayLength(Lines);
  for I := 0 to GetArrayLength(Extra) - 1 do
  begin
    Known := False;
    for J := 0 to N - 1 do
      if LineKey(Lines[J]) = LineKey(Extra[I]) then
        Known := True;
    if not Known then
    begin
      SetArrayLength(Lines, N + 1);
      Lines[N] := Extra[I];
      N := N + 1;
    end;
  end;
end;

// ------------------------------------------------------------------ running application

function RunHidden(FileName, Params: String): Integer;
begin
  if not Exec(FileName, Params, '', SW_HIDE, ewWaitUntilTerminated, Result) then
    Result := -1;
end;

// stops the application and the overlay of this installation before their files are replaced or removed.
// First "--quit": it asks the instance running on the data folder Data (named by its settings file: the variable of
// this process may be out of date) to stop cleanly, and waits up to 10 s for its lock. Then, if an executable of {app} still runs
// (a version without --quit, or a stop that did not finish), its forced end; never another copy (a development
// build, for example).
// Then the overlay: the one the application started has ended with it, but one started by hand would hold its
// executable for about 20 s more. Last, because only a running application starts it. Its windows are asked to close (taskkill without /F),
// then it is ended by force after 5 s. The wait for its end matters: until then, its executable cannot be replaced.
procedure StopRunning(Data: String);
var
  Exe, Dir: String;
begin
  Exe := ExpandConstant('{app}\{#AppExe}');
  if FileExists(Exe) then
    RunHidden(Exe, '--quit ' + SettingsArg(Data));
  Dir := ExpandConstant('{app}\');
  StringChangeEx(Dir, '''', '''''', True);
  RunHidden(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -ExecutionPolicy Bypass -Command "'
    + '$ErrorActionPreference = ''SilentlyContinue''; '
    + '$here = { $_.Path -and $_.Path.StartsWith(''' + Dir + ''', [StringComparison]::OrdinalIgnoreCase) }; '
    + 'Get-Process -Name d2r-save-manager, d2r-server | Where-Object $here | Stop-Process -Force; '
    + '$overlay = @(Get-Process -Name d2r-overlay | Where-Object $here); '
    + 'if ($overlay) { '
    + '$overlay | ForEach-Object { taskkill.exe /PID $_.Id 2>&1 | Out-Null }; '
    + '$overlay | Wait-Process -Timeout 5; '
    + '$overlay | Stop-Process -Force; '
    + '$overlay | Wait-Process -Timeout 5 '
    + '}; exit 0"');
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

// whether the folder of a previous installation in another folder may be deleted after its uninstallation,
// checked BEFORE it (its executable is removed by it). The folder comes from InstallLocation of the registry:
// a wrong value must never make the setup delete a folder that is not an installation of this application.
// So it must hold the executable of the application, not be a drive root, and contain neither the user profile
// (the default data folder is in it), nor the data folder in use, nor the one chosen, nor the folder chosen for
// this installation.
function OldDirDeletable(Dir: String): Boolean;
begin
  Result := FileExists(AddBackslash(Dir) + '{#AppExe}')
    and (Length(Dir) > 3)
    and (CompareText(Dir, RemoveBackslashUnlessRoot(ExtractFileDrive(Dir))) <> 0)
    and not IsSameOrInside(ExpandConstant('{%USERPROFILE}'), Dir)
    and not IsSameOrInside(OldDataDir, Dir)
    and not IsSameOrInside(ChosenDataDir(), Dir)
    and not IsSameOrInside(ChosenDir(), Dir);
end;

// deletes a folder of which some files may still be held for a moment: a few attempts, half a second apart.
// Those of the old installation folder: its uninstaller removes its own executable once its process has ended,
// possibly just after Exec returns. Those of WebView2 in the data folder: its processes end just after the overlay.
// A failure is not an error of the setup.
procedure DeleteFolder(Dir: String);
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

// ------------------------------------------------------------------ data move

// True when two files have the same content
function SameContent(A, B: String): Boolean;
begin
  try
    Result := GetSHA1OfFile(A) = GetSHA1OfFile(B);
  except
    Result := False;
  end;
end;

// first step of the move, for one file: it is written next to its place in NewDir under a temporary name
// (MoveSuffix) and checked, so that nothing of NewDir is replaced yet. The settings file is merged with the one
// of NewDir when there is one; any other file is copied, then compared with its source.
function StageFile(OldDir, NewDir, Rel: String): Boolean;
var
  Source, Target: String;
  Lines: TArrayOfString;
begin
  Source := AddBackslash(OldDir) + Rel;
  Target := AddBackslash(NewDir) + Rel;
  Result := ForceDirectories(ExtractFileDir(Target));
  if Result and IsSettings(Rel) and FileExists(Target) then
  begin
    MergedSettings(Source, Target, Lines);
    Result := SaveKeyLines(Target + MoveSuffix, Lines);
  end
  else if Result then
    Result := CopyFile(Source, Target + MoveSuffix, False) and SameContent(Source, Target + MoveSuffix);
end;

// deletes the temporary files of the move that are left (after a failure)
procedure DiscardStaged(NewDir: String; Staged: TArrayOfString);
var
  I: Integer;
begin
  for I := 0 to GetArrayLength(Staged) - 1 do
    DeleteFile(AddBackslash(NewDir) + Staged[I] + MoveSuffix);
end;

// second step of the move, once every file is staged: each temporary file takes its final name, replacing the
// file NewDir held. Returns the file that failed, else ''.
function CommitStaged(NewDir: String; Staged: TArrayOfString): String;
var
  I: Integer;
  Target: String;
begin
  Result := '';
  for I := 0 to GetArrayLength(Staged) - 1 do
  begin
    Target := AddBackslash(NewDir) + Staged[I];
    if (FileExists(Target) and not DeleteFile(Target)) or not RenameFile(Target + MoveSuffix, Target) then
    begin
      Result := Target;
      Exit;
    end;
  end;
end;

// copies the data of OldDir into NewDir, the application being stopped: every file of AddFiles, the settings
// merged; a file that NewDir already holds is replaced only when Replace is set, else kept. OldDir is never
// modified. Returns the file that failed, else ''. A failure while staging leaves the files of NewDir as they
// were; a failure while committing (a file of NewDir that cannot be replaced) leaves those already replaced.
function CopyData(OldDir, NewDir: String; Replace: Boolean): String;
var
  Files, Staged: TArrayOfString;
  I, N: Integer;
begin
  Result := '';
  N := 0;
  AddFiles(OldDir, '', NewDir, Files);
  for I := 0 to GetArrayLength(Files) - 1 do
    if (Result = '') and (Replace or IsSettings(Files[I]) or not FileExists(AddBackslash(NewDir) + Files[I])) then
    begin
      SetArrayLength(Staged, N + 1);
      Staged[N] := Files[I];
      N := N + 1;
      if not StageFile(OldDir, NewDir, Files[I]) then
        Result := AddBackslash(OldDir) + Files[I];
    end;
  if Result = '' then
    Result := CommitStaged(NewDir, Staged);
  if Result <> '' then
    DiscardStaged(NewDir, Staged);
end;

// last step of the move, after a successful copy: the old data folder is deleted, with the entries
// of NeverMoved; the sub-folders of KeptOut, which were not copied, stay, and the old folder with them. False when
// something else is left.
function DeleteOldData(OldDir, NewDir: String): Boolean;
var
  R: TFindRec;
  Path: String;
begin
  if FindFirst(AddBackslash(OldDir) + '*', R) then
  try
    repeat
      Path := AddBackslash(OldDir) + R.Name;
      if (R.Name <> '.') and (R.Name <> '..') then
      begin
        if (R.Attributes and FILE_ATTRIBUTE_DIRECTORY) = 0 then
          DeleteFile(Path)
        else if not KeptOut(Path, NewDir) then
          DeleteFolder(Path);
      end;
    until not FindNext(R);
  finally
    FindClose(R);
  end;
  RemoveDir(OldDir);
  Result := not DirExists(OldDir) or KeptOut(OldDir, NewDir);
end;

// the data move accepted on the data page, made by PrepareToInstall once the application is stopped. When the
// copy fails, a message names the file, the old folder is as it was and the installation goes on with it
// (MoveFailed: settings, variable and launch use OldDataDir). When it succeeds, the old folder is deleted.
procedure MoveDataDir();
var
  NewDir, Failed: String;
begin
  NewDir := ChosenDataDir();
  WizardForm.PreparingLabel.Caption := CustomMessage('MovingData');
  Failed := CopyData(OldDataDir, NewDir, ReplaceConflicts);
  if Failed <> '' then
  begin
    MoveFailed := True;
    Log('Data move from ' + OldDataDir + ' to ' + NewDir + ' failed on ' + Failed);
    SuppressibleMsgBox(FmtMessage(CustomMessage('MoveFailed'), [NewDir, Failed, OldDataDir]), mbError, MB_OK, IDOK);
  end
  else if not DeleteOldData(OldDataDir, NewDir) then
    SuppressibleMsgBox(FmtMessage(CustomMessage('MoveOldNotDeleted'), [OldDataDir]), mbInformation, MB_OK, IDOK);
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
      DeleteFolder(Dir);
  end;
  // a folder still holding files of an installation without uninstall key (or left by its uninstaller): its
  // backend is stopped before the files are replaced. After the uninstallation of the same folder, the folder
  // may no longer exist: nothing to stop, and [InstallDelete] ignores missing entries.
  if DirExists(ExpandConstant('{app}')) then
  begin
    WizardForm.PreparingLabel.Caption := CustomMessage('StoppingApp');
    StopRunning(OldDataDir);
  end;
  // the application is stopped: the data move accepted on the data page
  if MoveData then
    MoveDataDir();
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    WriteSettings();
    InstallWebView2();
  end;
end;

// at uninstallation: the data folder is read from the user variable
function InitializeUninstall(): Boolean;
begin
  OldDataDir := ExistingDataDir();
  Result := True;
end;

// at uninstallation, before the files are removed: the application and its overlay are stopped, then the
// user is asked whether to delete the data folder ("No" by default; a silent uninstallation does not ask and
// keeps it). The user variable is kept with the data folder, so that a later installation finds it again; it is
// removed here, before the uninstaller tells the running programs that the environment changed, when the data
// folder is to be deleted or does not exist. The data folder itself is deleted once the files are removed.
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
  begin
    StopRunning(OldDataDir);
    DeleteData := DirExists(OldDataDir) and not UninstallSilent
      and (MsgBox(FmtMessage(CustomMessage('DeleteData'), [OldDataDir]), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES);
    if DeleteData or not DirExists(OldDataDir) then
      RegDeleteValue(HKCU, 'Environment', '{#SettingsVar}');
  end
  else if (CurUninstallStep = usPostUninstall) and DeleteData then
    DeleteFolder(OldDataDir);
end;
