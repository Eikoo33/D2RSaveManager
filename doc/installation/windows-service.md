# Setup Windows et service

[← Index](../../llm.md)

Le setup `D2RSaveManager-setup-<version>.exe` installe l'application sur Windows et la fait tourner comme service, sans Java ni Node à installer. Il est construit sous WSL par `installer/windows/build.sh` (ou sous Git Bash sur Windows, comme le fait la release GitHub : voir [development.md](../developpement/development.md#ci-et-release-github-actions)), à partir du script Inno Setup `installer/windows/D2RSaveManager.iss`. Pour Linux, voir [linux-podman.md](linux-podman.md).

## Ce qui est installé

| Emplacement | Contenu |
|---|---|
| `{app}` (défaut `C:\Program Files\D2R Save Manager`) | `runtime\` (Java 27 réduit par jlink), `app\d2r-save-manager.jar`, `web\` (front compilé), `git\` (MinGit, voir plus bas), `D2RSaveManagerService.exe` (WinSW 2.12) et sa configuration `D2RSaveManagerService.xml` (dont `D2R_GIT={app}\git\cmd\git.exe`) |
| `C:\ProgramData\D2RSaveManager` | `settings.json`, `parse-cache.bin`, `db\` (base H2 par défaut), `logs\` (journaux du service, 10 Mo × 5) |
| menu Démarrer | raccourci `D2R Save Manager.url` vers `http://127.0.0.1:<port>/`, et « Désinstaller D2R Save Manager » (`{uninstallexe}`) |

Le service `D2RSaveManager` tourne sous le compte système (LocalSystem), en démarrage automatique différé, et redémarre après un plantage. Le backend sert lui-même le front compilé (`SPRING_WEB_RESOURCES_STATIC_LOCATIONS=file:{app}/web/`). Il n'y a donc qu'un port, et il n'écoute que sur `127.0.0.1`.

## Pages de paramètres

| Page | Paramètres | Destination |
|---|---|---|
| Dossier d'installation | `{app}` | page standard d'Inno Setup |
| Application | dossier des sauvegardes (défaut `%USERPROFILE%\Saved Games\Diablo II Resurrected`), port (8080) | `settings.json` (`savesDir`), variable `PORT` |
| Langues | interface, objets (en / fr) | `settings.json` |
| Scans et mules | intervalle (0–1440 min), scan en continu (0–3600 s), motif des mules | `settings.json` (`liveScanSeconds` compris), variable `D2R_LIVE_SCAN_SECONDS` |
| Base de données | H2 embarquée (chemin du fichier, console H2) ou PostgreSQL, MySQL / MariaDB, SQL Server (serveur, port, base, utilisateur, mot de passe) | variables `D2R_DB_URL`, `D2R_DB_USER`, `D2R_DB_PASSWORD`, `D2R_H2_CONSOLE` |

URL JDBC construites : `jdbc:h2:file:<chemin>`, `jdbc:postgresql://hôte:port/base`, `jdbc:mariadb://hôte:port/base` (MySQL aussi), `jdbc:sqlserver://hôte:port;databaseName=base;encrypt=true;trustServerCertificate=true`. Les trois pilotes sont inclus dans le jar. Les autres bases que H2 n'ont pas été testées.

Règles :
- **Compte système.** Le dossier des sauvegardes ne peut pas être détecté : le profil du service n'est pas celui du joueur. Le setup l'écrit donc dans `settings.json`.
- **Réécriture de `settings.json`.** Le setup réécrit à chaque installation les clés qu'il pose (`savesDir`, `language`, `itemLanguage`, `scanIntervalMinutes`, `liveScanSeconds`, `muleRegex`) : une valeur modifiée dans l'interface est remplacée par celle du setup. Les autres clés du fichier existant, comme les réglages de copie des sauvegardes (`backup…`), sont reprises telles quelles (`WriteSettings`, `IsSetupKey`). La relecture se fait ligne à ligne : elle compte sur le format écrit par l'application, une clé par ligne et en ASCII (accents échappés), car `LoadStringsFromFile` lit un fichier sans BOM en ANSI.
- **Copie des sauvegardes.** Le setup ne la configure pas : elle se règle dans l'onglet « Sauvegardes ». Le service tourne sous le compte système, qui ne voit pas les lecteurs réseau montés par l'utilisateur : choisissez un dossier local (ou un chemin UNC accessible au compte machine). L'option git de cet onglet utilise le MinGit installé avec l'application, sous le compte système : voir [Commit / push des sauvegardes](#commit--push-des-sauvegardes-git) (identité de secours, `safe.directory`, clé SSH à renseigner pour le push). Une erreur s'affiche dans l'historique.
- **Valeurs préremplies.** Elles viennent de l'installation précédente (`SetPreviousData`, dans la clé de désinstallation du registre), sauf le mot de passe de la base, jamais mémorisé.
- **Mot de passe de la base.** Il est en clair dans `D2RSaveManagerService.xml`. Les droits de ce fichier sont réduits au système et aux administrateurs (`icacls`).
- **Mise à jour.** L'installeur arrête le service avant de remplacer les fichiers. Ensuite, il crée le service (`install`) ou met sa configuration à jour (`refresh`), le démarre, puis attend jusqu'à 2 minutes que `/api/status` réponde.
- **Désinstallation.** Elle se lance par le raccourci du menu Démarrer ou par « Applications installées » de Windows. Le service est arrêté puis supprimé, ainsi que les fichiers de `{app}` et les raccourcis. Le setup demande s'il faut aussi supprimer `C:\ProgramData\D2RSaveManager` (non par défaut).

## Commit / push des sauvegardes (git)

Le service tourne sous le compte système (LocalSystem). Pour que le commit / push du dossier des sauvegardes fonctionne sans rien installer :
- le setup embarque **MinGit** dans `{app}\git` et la variable `D2R_GIT` du service pointe sur son `git.exe` (un git du `PATH` n'est plus nécessaire) ;
- l'application passe `-c safe.directory=*` à git (le dossier des sauvegardes appartient à l'utilisateur, pas au compte système : git le refuserait, « dubious ownership ») et `-c core.autocrlf=false` (la configuration système de MinGit active `autocrlf`) ;
- le compte système n'a pas d'identité git : sans `user.email` configuré dans le dépôt, le commit est signé « D2R Save Manager » ;
- le compte système n'a pas les clés SSH de l'utilisateur : pour pousser vers un dépôt SSH (`git@github.com:…`), renseignez la **clé SSH** dans l'onglet Sauvegardes (chemin d'une clé privée **sans phrase de passe**, par exemple `C:\Users\<vous>\.ssh\id_ed25519`). Le `ssh.exe` de MinGit l'utilise ; l'empreinte du serveur est acceptée à la première connexion et gardée dans `known_hosts` du dossier de données.

## Installation silencieuse

```
D2RSaveManager-setup-0.17.0.exe /VERYSILENT /SUPPRESSMSGBOXES /SAVESDIR="D:\Saves" /PORT=8090
```

Paramètres, tous facultatifs : `/SAVESDIR=`, `/PORT=`, `/LANGUAGE=en|fr`, `/ITEMLANGUAGE=en|fr`, `/SCANINTERVAL=`, `/LIVESCAN=`, `/MULEREGEX=`, `/DBTYPE=h2|postgresql|mariadb|sqlserver`, `/H2PATH=`, `/DBHOST=`, `/DBPORT=`, `/DBNAME=`, `/DBUSER=`, `/DBPASSWORD=`, `/H2CONSOLE=0|1`. Ils sont lus à la main (`CmdParam`), car la constante `{param:…}` d'Inno ne tolère pas `|` ni `}` dans la valeur. Les paramètres standard d'Inno Setup s'appliquent aussi (`/DIR=`, `/LOG=`…).

## Construire le setup

```bash
installer/windows/build.sh                 # installer/dist/D2RSaveManager-setup-<version>.exe
SKIP_BUILD=1 installer/windows/build.sh    # sans recompiler le jar ni le front
```

Prérequis :
- **Inno Setup 6.** `ISCC.exe` est cherché dans `C:\Users\*\AppData\Local\Programs\Inno Setup 6`, puis dans `Program Files`, ou donné par la variable `ISCC`.
- **Outils locaux.** Le JDK de la version du pom (`java.version`, `jdk-27.*`), Maven et Node de `~/.local/opt`, comme pour `start.sh`.

Étapes :
1. **Compilation.** `mvn package` et `npm run build`.
2. **Java Windows.** Depuis Java 24 (JEP 493), les JDK Temurin n'ont plus de `jmods`, et le jlink Linux ne peut plus produire un runtime Windows. Le script télécharge donc une fois le JDK Windows Temurin complet, **de la même version exacte** que le JDK local, dans `installer/.cache/jdk-win-<version>/`. Il lance ensuite son `jlink.exe` par WSL : celui-ci part de l'image d'exécution de son propre JDK (pas de `--module-path`), avec des chemins Windows (`wslpath -w`). Les `.exe` extraits sont rendus exécutables (`chmod +x`), sinon WSL refuse de les lancer. La liste des modules est dans la variable `MODULES` du script. Sous Git Bash (Windows natif, CI), le JDK local est déjà un JDK Windows : son `jlink.exe` sert directement, les chemins passent par `cygpath -w`, et `MSYS_NO_PATHCONV=1`, posé sur le seul appel d'ISCC, empêche Git Bash de convertir ses options `/Q`, `/D…` en chemins (exporté pour tout le script, il casse le lanceur de Maven : « Could not find or load main class …Launcher »).
3. **WinSW.** `WinSW-x64.exe` v2.12.0 est téléchargé dans `installer/.cache/`, puis copié sous le nom `D2RSaveManagerService.exe`.
4. **MinGit.** `MinGit-<version>-64-bit.zip` (Git for Windows portable, fait pour être embarqué : `cmd\git.exe`, `usr\bin\ssh.exe`, `sh`) est téléchargé dans `installer/.cache/`, vérifié par sa somme SHA-256 (variables `MINGIT_VERSION`, `MINGIT_URL`, `MINGIT_SHA256` du script, à changer ensemble, depuis les notes de la release officielle), puis extrait dans `stage/git` (python sous WSL, `Expand-Archive` sous Git Bash). Il ajoute environ 50 Mo au setup.
4. **Préparation.** Les fichiers à installer sont rassemblés dans `installer/build/stage/`.
5. **Compilation du setup.** `ISCC.exe` reçoit `AppVersion` (la version du `pom.xml`), `StageDir` et `OutputDir`. Les chemins sont convertis par `wslpath -w`.

`installer/.cache/`, `installer/build/` et `installer/dist/` sont ignorés par git.

## Tester sans installer

On peut lancer le runtime Windows préparé depuis WSL, sur une copie des sauvegardes et un autre port. Il faut le faire depuis un dossier Windows, par exemple `%TEMP%`. Les variables d'environnement passent par `WSLENV`. Depuis WSL, `curl` n'atteint pas le `127.0.0.1` de Windows : utilisez `/mnt/c/Windows/System32/curl.exe`.
