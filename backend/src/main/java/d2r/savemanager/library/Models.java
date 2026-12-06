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

    public record ItemPage(int total, int page, int size, List<ItemRecord> items,
                           List<Facet> categories, List<Facet> qualities, List<Facet> owners) {
    }

    public record Facet(String key, String label, int count) {
    }

    public record Status(String savesDir, boolean savesDirExists, String language, boolean gameRunning,
                         int characterCount, int archivedCount, int itemCount, long scannedAt, String revision,
                         String lastScanTrigger, int scanIntervalMinutes, long nextScanAt) {
    }
}
