package d2r.savemanager.library;

import java.nio.file.Path;
import java.util.List;

import d2r.savemanager.gamedata.Language;
import d2r.savemanager.library.Models.CharacterInfo;
import d2r.savemanager.library.Models.ItemRecord;
import d2r.savemanager.library.Models.StashInfo;

/** Résultat complet d'un scan, transmis aux {@link ScanListener}. */
public record ScanResult(String trigger, long startedAt, long durationMs, Path root, Language language,
                         boolean rootExists, String fingerprint, List<CharacterInfo> characters,
                         List<StashInfo> stashes, List<ItemRecord> items, Language itemLanguage,
                         List<OwnerSource> sources, int reparsedFiles, int cachedFiles) {
    // items : objets listés par l'API ; sources : tout ce qui a été lu, fichier par fichier (base de données) ;
    // reparsedFiles / cachedFiles : sauvegardes relues sur disque / reprises du cache d'analyse

    /** Déclencheurs possibles d'un scan. */
    public static final String STARTUP = "STARTUP";
    public static final String SCHEDULED = "SCHEDULED";
    public static final String MANUAL = "MANUAL";
    public static final String CHANGE = "CHANGE";
    /** scan en continu pendant que le jeu tourne : une sauvegarde vient d'être écrite */
    public static final String LIVE = "LIVE";
}
