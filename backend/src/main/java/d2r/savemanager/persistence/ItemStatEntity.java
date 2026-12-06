package d2r.savemanager.persistence;

import jakarta.persistence.Column;
import jakarta.persistence.Entity;
import jakarta.persistence.Id;
import jakarta.persistence.Index;
import jakarta.persistence.Table;

/**
 * Statistique brute d'un objet, telle que décodée (identifiant de ItemStatCost, paramètre, valeur), avant toute
 * mise en forme. {@code list} dit d'où elle vient : propriétés de l'objet, bonus de set ou mot runique.
 */
@Entity
@Table(name = "item_stat", indexes = {
        @Index(name = "ix_item_stat_item", columnList = "itemId"),
        @Index(name = "ix_item_stat_owner", columnList = "ownerId"),
        @Index(name = "ix_item_stat_stat", columnList = "statId")})
public class ItemStatEntity {

    /** identifiant de l'objet + ":" + rang. */
    @Id
    @Column(length = 240)
    private String id;

    @Column(nullable = false, length = 230)
    private String itemId;

    @Column(length = 200)
    private String ownerId;

    /** item (propriétés de l'objet), set1 à set5 (bonus de set selon le nombre de pièces) ou runeword. */
    @Column(name = "stat_list", length = 12)
    private String list;

    private int statId;

    /** nom de la stat dans ItemStatCost.txt (strength, item_maxdamage_percent…). */
    @Column(length = 64)
    private String statName;

    /** paramètre de la stat (compétence, classe…), 0 sinon. */
    private int layer;

    @Column(name = "stat_value")
    private int value;

    private long scanId;

    protected ItemStatEntity() {
    }

    public static ItemStatEntity of(String itemId, int rank, String ownerId, String list, int statId, String statName,
                                    int layer, int value, long scanId) {
        ItemStatEntity e = new ItemStatEntity();
        e.id = itemId + ":" + rank;
        e.itemId = itemId;
        e.ownerId = ownerId;
        e.list = list;
        e.statId = statId;
        e.statName = Texts.truncate(statName, 64);
        e.layer = layer;
        e.value = value;
        e.scanId = scanId;
        return e;
    }
}
