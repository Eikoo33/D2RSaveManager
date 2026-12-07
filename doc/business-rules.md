# Règles métier et invariants

[← Index](../llm.md)

Règles que le code doit toujours respecter : archivage sans perte, potions masquées, mules, langues, priorité des réglages.

- **Archivage** :
  - un personnage `Nom`, ce sont les fichiers `Nom.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map`, `.ma0`, `.ma1`… Ils sont déplacés ensemble ;
  - les `.fltr` restent en place ;
  - aucun écrasement : un conflit de nom bloque toute l'opération ;
  - toutes les vérifications ont lieu avant le premier déplacement, avec retour arrière en cas d'erreur ;
  - le déplacement est refusé si D2R.exe tourne (`GameProcess`, via tasklist), sauf avec `force`.
- **Dossiers d'archive** : sous-dossiers directs du dossier des sauvegardes, avec des noms compatibles Windows ; seul un dossier vide peut être supprimé.
- **Potions** : catégorie `poti` (`HIDDEN_CATEGORIES`). Elles ne sont jamais listées, recherchées ni comptées. Leurs cases occupées sont exposées dans `hiddenCells` pour que le calcul de place libre reste juste.
- **Mules** : un personnage dont le nom correspond à `muleRegex` (insensible à la casse, `^(Mule|Toto)` par défaut ; vide = aucune mule).
- **Copie des sauvegardes** (`backup/`) :
  - tout le dossier des sauvegardes, sous-dossiers d'archive compris, est copié dans `<dossier des copies>/AAAAMMJJ` (date locale du jour) ; les dossiers cachés (`.git`…) sont ignorés ;
  - un fichier n'est copié que s'il manque dans la copie, ou si sa taille ou sa date diffère (tolérance d'une seconde) ; la date d'origine est conservée ;
  - rien n'est jamais supprimé : un fichier disparu des sauvegardes reste dans la copie du jour ;
  - copie dans `<fichier>.d2rtmp` puis renommage : pas de fichier tronqué ; si la copie ou le renommage échoue, le `.d2rtmp` est supprimé, et s'il ne peut pas l'être la raison de l'échec le dit (« <fichier> : <raison> ; fichier temporaire non supprimé : <fichier>.d2rtmp (<raison>) ») ;
  - sous WSL (backend Linux), un chemin Windows `F:\dossier` est lu comme `/mnt/f/dossier` (`AppSettings.localPath`, aussi pour le dossier des sauvegardes) ; le réglage garde le texte saisi ;
  - le dossier des copies est absolu et jamais dans le dossier des sauvegardes (le scan y verrait des dossiers d'archive) : refusé à l'enregistrement, et vérifié à nouveau à chaque copie ;
  - les copies ne se chevauchent pas (`BackupService.run` est `synchronized`) ;
  - déclencheurs : démarrage (`backupOnStartup`), jeu (`GAME_START` au lancement, `GAME` toutes les N minutes, `GAME_STOP` à la fermeture ; vérification toutes les 15 s, seulement si N > 0), quotidienne (`DAILY`, cron à `backupDailyTime`), `MANUAL` (bouton, même copie désactivée). Rien d'automatique tant que `backupEnabled` est faux ou le dossier vide.
  - git (`backupGit`, `GitSync`) : seulement si la copie automatique est activée (`Backup.gitActive()` = `backupEnabled && backupGit`, y compris pour `MANUAL`) ; après chaque copie, et même si elle a échoué, si le dossier des sauvegardes est dans un dépôt git (`git rev-parse --show-toplevel`, le dossier peut être un sous-dossier du dépôt) : `git add --all -- .` puis, s'il y a des changements indexés dans ce dossier, `git commit -m <message> -m "D2R Save Manager (<déclencheur>)" -- .` (seul ce dossier est commité) ; puis `git push` si la branche suit une branche distante et a des commits en avance (`@{u}..HEAD`), ce qui retente un push qui a échoué. Commande `git` de la machine, ou celle de `D2R_GIT` (MinGit embarqué par le setup Windows), avec sa configuration et ses identifiants, sans terminal (`GIT_TERMINAL_PROMPT=0`, entrée fermée, `LC_ALL=C`), arrêtée avec ses processus fils après 60 s (push : 180 s). Chaque appel reçoit `-c safe.directory=*` (le service Windows tourne sous le compte système, le dépôt appartient à l'utilisateur : sinon « dubious ownership ») et `-c core.autocrlf=false` (MinGit active `autocrlf` dans sa configuration système ; les fichiers des sauvegardes ne sont jamais transformés). Identité de secours : si `git config user.email` ne renvoie rien dans le dépôt, le commit se fait avec `-c user.name=D2R Save Manager -c user.email=d2r-save-manager@localhost` ; sinon l'identité configurée est gardée. Clé SSH (`backupGitSshKey`, chemin passé par `AppSettings.localPath`) : vide = le ssh de la machine ; renseignée, chaque processus git reçoit `GIT_SSH_COMMAND=ssh -i '<clé>' -o IdentitiesOnly=yes -o BatchMode=yes -o StrictHostKeyChecking=accept-new -o UserKnownHostsFile='<dossier de données>/known_hosts'` (chemins avec des `/`, entre apostrophes, apostrophe interne écrite `'\''`) ; si le fichier de la clé n'existe pas, le résultat est `ERROR` « clé SSH introuvable : <chemin> » (« SSH key not found: » en anglais) sans lancer git. Message : modèle `backupGitMessage` (`GitSync.message` : `{date}` dd/MM/yyyy, `{time}` HH:mm:ss, `{trigger}` libellé du déclencheur dans la langue de l'interface), par défaut `Sauvegarde D2R du {date} à {time} ({trigger})` ; vide = défaut ; une ligne de 200 caractères au plus, sinon refusé. Résultat dans `backup_run` : `NOTHING`, `COMMITTED` (pas de branche distante), `PUSHED`, `ERROR` (avec le commit s'il a été créé).
- **Ordre de priorité des réglages** : `settings.json` l'emporte sur les variables d'environnement, qui l'emportent sur les défauts. Pour le dossier des sauvegardes uniquement, `D2R_SAVES_DIR` l'emporte sur `settings.json`, qui l'emporte sur la détection automatique de `Saved Games/Diablo II Resurrected`.
- **Limites connues** :
  - les bonus des gemmes et runes enchâssées ne sont pas ajoutés aux propriétés de l'objet parent ;
  - le niveau requis ignore les affixes magiques et rares.
