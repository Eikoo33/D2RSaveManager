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
            String error) {
    }

    public record StashInfo(String id, String name, String folder, boolean archived, String file,
                            long lastModified, int tabCount, int itemCount, String error, int normalTabs,
                            boolean materialsTab) {
        // tabCount : onglets affichés (normaux + Runes/Gems/Materials) ; normalTabs : onglets normaux, vides compris ;
        // materialsTab : coffre moderne avec onglet matériaux (Runes/Gems/Materials affichés même vides)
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
            int x,
            int y) {
    }

    public record CharacterDetail(CharacterInfo character, List<ItemRecord> items) {
    }

    /**
     * Page de résultats. {@code total} compte les objets, {@code entryTotal} les lignes : les exemplaires d'un même
     * unique ou d'un même objet de set forment une seule ligne.
     */
    public record ItemPage(int total, int entryTotal, int page, int size, List<ItemGroup> entries,
                           List<Facet> categories, List<Facet> qualities, List<Facet> owners) {
    }

    /** Ligne de résultats : un objet, ou tous les exemplaires d'un même unique / objet de set. */
    public record ItemGroup(String key, List<ItemRecord> items) {
    }

    public record Facet(String key, String label, int count) {
    }

    /** Un set, ses objets et, pour chacun, les exemplaires possédés. */
    public record SetInfo(String key, String name, List<SetMember> members) {
    }

    public record SetMember(int id, String name, String baseName, String code, List<SetOwner> owners) {
    }

    /** Exemplaire d'un objet de set : propriétaire (personnage ou coffre) et emplacement. */
    public record SetOwner(String itemId, String ownerType, String ownerId, String ownerName, String ownerClass,
                           String folder, boolean archived, String location, String locationLabel) {
    }

    public record Status(String savesDir, boolean savesDirExists, String language, boolean gameRunning,
                         int characterCount, int archivedCount, int itemCount, long scannedAt, String revision,
                         String lastScanTrigger, int scanIntervalMinutes, long nextScanAt, String muleRegex) {
    }
}
