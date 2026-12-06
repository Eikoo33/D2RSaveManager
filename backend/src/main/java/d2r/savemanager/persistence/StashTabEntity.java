package d2r.savemanager.persistence;

import jakarta.persistence.Column;
import jakarta.persistence.Entity;
import jakarta.persistence.Id;
import jakarta.persistence.Index;
import jakarta.persistence.Table;

import d2r.savemanager.parser.D2iParser;

/** Onglet d'un coffre partagé, tel que lu dans le fichier .d2i (onglets vides et chronique compris). */
@Entity
@Table(name = "stash_tab", indexes = @Index(name = "ix_stash_tab_stash", columnList = "stashId"))
public class StashTabEntity {

    /** identifiant du coffre + "#tab" + rang dans le fichier. */
    @Id
    @Column(length = 220)
    private String id;

    @Column(nullable = false, length = 200)
    private String stashId;

    /** rang dans le fichier, depuis 0. */
    private int tabIndex;

    /** type brut : 0 normal, 1 matériaux, 2 chronique. */
    @Column(name = "tab_type")
    private int type;

    /** normal, materials ou chronicle. */
    @Column(length = 20)
    private String typeName;

    /** numéro affiché dans le jeu (onglets normaux seulement). */
    @Column(name = "tab_number")
    private Integer number;

    private long gold;
    private int itemCount;

    @Column(length = 2000)
    private String error;

    private long scanId;

    protected StashTabEntity() {
    }

    public static StashTabEntity of(String stashId, D2iParser.StashTab tab, Integer number, long scanId) {
        StashTabEntity e = new StashTabEntity();
        e.id = stashId + "#tab" + tab.index();
        e.stashId = stashId;
        e.tabIndex = tab.index();
        e.type = tab.type();
        e.typeName = switch (tab.type()) {
            case D2iParser.TAB_NORMAL -> "normal";
            case D2iParser.TAB_MATERIALS -> "materials";
            case 2 -> "chronicle";
            default -> "unknown";
        };
        e.number = number;
        e.gold = tab.gold();
        e.itemCount = tab.items().size();
        e.error = Texts.truncate(tab.error(), 2000);
        e.scanId = scanId;
        return e;
    }
}
