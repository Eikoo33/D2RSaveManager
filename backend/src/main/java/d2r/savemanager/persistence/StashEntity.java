package d2r.savemanager.persistence;

import org.hibernate.annotations.ColumnDefault;

import jakarta.persistence.Column;
import jakarta.persistence.Entity;
import jakarta.persistence.Id;
import jakarta.persistence.Table;

import d2r.savemanager.library.Models.StashInfo;

/** Coffre partagé (.d2i) tel que lu lors du dernier scan ayant modifié les données. */
@Entity
@Table(name = "shared_stash")
public class StashEntity {

    @Id
    @Column(length = 200)
    private String id;

    @Column(length = 100)
    private String name;
    @Column(nullable = false, length = 100)
    private String folder;
    private boolean archived;
    @Column(length = 200)
    private String file;
    private long lastModified;
    private int tabCount;
    private int itemCount;
    @Column(length = 2000)
    private String error;
    /** onglets normaux, vides compris. */
    @ColumnDefault("0")
    private int normalTabs;
    /** coffre moderne avec onglet matériaux (Runes / Gems / Materials). */
    @ColumnDefault("false")
    private boolean materialsTab;
    /** objets lus, piles vides comprises. */
    @ColumnDefault("0")
    private int rawItemCount;
    private long scanId;

    protected StashEntity() {
    }

    public static StashEntity of(StashInfo s, int rawItemCount, long scanId) {
        StashEntity e = new StashEntity();
        e.normalTabs = s.normalTabs();
        e.materialsTab = s.materialsTab();
        e.rawItemCount = rawItemCount;
        e.id = s.id();
        e.name = s.name();
        e.folder = s.folder();
        e.archived = s.archived();
        e.file = s.file();
        e.lastModified = s.lastModified();
        e.tabCount = s.tabCount();
        e.itemCount = s.itemCount();
        e.error = Texts.truncate(s.error(), 2000);
        e.scanId = scanId;
        return e;
    }

    public String getId() { return id; }
}
