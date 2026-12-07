package d2r.savemanager.library;

import java.util.List;

import d2r.savemanager.describe.DescribedItem;

/**
 * Objets exposés par l'API.
 */
public final class Models {

    private Models() {
    }

    /** Dossier de sauvegarde : la racine (personnages actifs) ou un sous-dossier d'archive. */
    public record FolderInfo(String name, String label, boolean active, int characterCount) {
    }

    public record CharacterInfo(
            String id,
            String name,
            String folder,
            boolean archived,
            int classId,
            String className,
            int level,
            boolean hardcore,
            boolean dead,
            boolean ladder,
            boolean expansion,
            int gameVersion,
            String gameVersionLabel,
            int saveVersion,
            long lastModified,
            long gold,
            long stashGold,
            int itemCount,
            List<String> files,
            String error,
            /** le personnage a un mercenaire (engagé, vivant ou mort) */
            boolean hasMercenary) {
    }

    public record StashInfo(String id, String name, String folder, boolean archived, String file,
                            long lastModified, int tabCount, int itemCount, String error, int normalTabs,
                            boolean materialsTab, long gold, int runes, int gems, int materials, int uniques,
                            int sets, int runewords) {
        // tabCount : onglets affichés (normaux + Runes/Gems/Materials) ; normalTabs : onglets normaux, vides compris ;
        // materialsTab : coffre moderne avec onglet matériaux (Runes/Gems/Materials affichés même vides)
        // runes, gems, materials : quantités (pile de l'onglet matériaux = sa taille, objet d'un onglet normal = 1) ;
        // uniques, sets, runewords : nombres d'objets, tous onglets
    }

    public record ItemRecord(
            String id,
            DescribedItem item,
            String ownerType,
            String ownerId,
            String ownerName,
            String ownerClass,
            String folder,
            boolean archived,
            String location,
            String locationLabel,
            /** colonne et ligne dans la grille (inventaire, coffre, cube) ; objet équipé : x = numéro d'emplacement */
            int x,
            int y) {
    }

    /**
     * Détail d'un personnage. {@code hiddenCells} : cases de l'inventaire et du coffre personnel prises par des objets
     * jamais listés (potions), pour que le calcul de la place libre reste juste.
     */
    public record CharacterDetail(CharacterInfo character, List<ItemRecord> items, List<OccupiedCells> hiddenCells) {
    }

    /** rectangle de cases occupé dans une grille ({@code location} : inventory, stash, cube) */
    public record OccupiedCells(String location, int x, int y, int width, int height) {
    }

    /**
     * Page de résultats. {@code total} compte les objets, {@code entryTotal} les lignes : les exemplaires d'un même
     * unique, d'un même objet de set ou d'un même mot runique forment une seule ligne.
     */
    public record ItemPage(int total, int entryTotal, int page, int size, List<ItemGroup> entries,
                           List<Facet> categories, List<Facet> qualities, List<Facet> owners, List<Facet> codes) {
    }

    /** Ligne de résultats : un objet, ou tous les exemplaires d'un même unique / objet de set. */
    public record ItemGroup(String key, List<ItemRecord> items) {
    }

    public record Facet(String key, String label, int count) {
    }

    /** Un set, ses objets et, pour chacun, les exemplaires possédés. */
    public record SetInfo(String key, String name, List<SetMember> members) {
    }

    public record SetMember(int id, String name, String baseName, String code, String category,
                            String categoryLabel, List<SetOwner> owners) {
    }

    /** Un objet unique et tous ses exemplaires possédés. */
    public record UniqueInfo(int id, String name, String baseName, List<SetOwner> owners) {
    }

    /** Exemplaire d'un objet de set ou d'un unique : propriétaire (personnage ou coffre) et emplacement. */
    public record SetOwner(String itemId, String ownerType, String ownerId, String ownerName, String ownerClass,
                           String folder, boolean archived, String location, String locationLabel) {
    }

    public record Status(String savesDir, boolean savesDirExists, String language, String itemLanguage, boolean gameRunning,
                         int characterCount, int archivedCount, int itemCount, long scannedAt, String revision,
                         String lastScanTrigger, int scanIntervalMinutes, long nextScanAt, String muleRegex,
                         boolean liveScan) {
    }
}
