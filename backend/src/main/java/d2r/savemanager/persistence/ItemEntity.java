package d2r.savemanager.persistence;

import org.hibernate.annotations.JdbcTypeCode;
import org.hibernate.type.SqlTypes;

import jakarta.persistence.Column;
import jakarta.persistence.Entity;
import jakarta.persistence.Id;
import jakarta.persistence.Index;
import jakarta.persistence.Table;

import d2r.savemanager.describe.DescribedItem;
import d2r.savemanager.library.Models.ItemRecord;

/**
 * Objet d'une sauvegarde (personnage, mercenaire ou coffre partagé), décrit dans la langue active au moment
 * du scan. Les colonnes principales permettent des requêtes SQL ; {@code json} contient la description complète.
 */
@Entity
@Table(name = "item", indexes = {
        @Index(name = "ix_item_owner", columnList = "ownerId"),
        @Index(name = "ix_item_code", columnList = "code"),
        @Index(name = "ix_item_quality", columnList = "quality")})
public class ItemEntity {

    /** identifiant du propriétaire + "#" + rang. */
    @Id
    @Column(length = 220)
    private String id;

    @Column(length = 20)
    private String ownerType;
    @Column(length = 200)
    private String ownerId;
    @Column(length = 100)
    private String ownerName;
    @Column(length = 64)
    private String ownerClass;
    @Column(length = 100)
    private String folder;
    private boolean archived;
    @Column(length = 40)
    private String location;
    @Column(length = 100)
    private String locationLabel;
    private int posX;
    private int posY;

    @Column(length = 8)
    private String code;
    @Column(length = 200)
    private String name;
    @Column(length = 200)
    private String baseName;
    @Column(length = 40)
    private String category;
    @Column(length = 20)
    private String quality;
    @Column(length = 40)
    private String qualityLabel;
    @Column(length = 20)
    private String tier;
    private boolean runeword;
    private boolean ethereal;
    private boolean identified;
    private int itemLevel;
    private Integer levelReq;
    private Integer defense;
    private Integer quantity;
    private int sockets;
    private int socketedCount;

    /** propriétés, une par ligne. */
    @JdbcTypeCode(SqlTypes.LONG32VARCHAR)
    private String properties;

    /** description complète (DescribedItem) en JSON. */
    @JdbcTypeCode(SqlTypes.LONG32VARCHAR)
    private String json;

    private long scanId;

    protected ItemEntity() {
    }

    public static ItemEntity of(ItemRecord r, String json, long scanId) {
        DescribedItem d = r.item();
        ItemEntity e = new ItemEntity();
        e.id = r.id();
        e.ownerType = r.ownerType();
        e.ownerId = r.ownerId();
        e.ownerName = r.ownerName();
        e.ownerClass = r.ownerClass();
        e.folder = r.folder();
        e.archived = r.archived();
        e.location = r.location();
        e.locationLabel = Texts.truncate(r.locationLabel(), 100);
        e.posX = r.x();
        e.posY = r.y();
        e.code = d.code();
        e.name = Texts.truncate(d.name(), 200);
        e.baseName = Texts.truncate(d.baseName(), 200);
        e.category = d.category();
        e.quality = d.quality();
        e.qualityLabel = d.qualityLabel();
        e.tier = d.tier();
        e.runeword = d.runeword();
        e.ethereal = d.ethereal();
        e.identified = d.identified();
        e.itemLevel = d.itemLevel();
        e.levelReq = d.levelReq();
        e.defense = d.defense();
        e.quantity = d.quantity();
        e.sockets = d.sockets();
        e.socketedCount = d.socketed().size();
        e.properties = String.join("\n", d.properties());
        e.json = json;
        e.scanId = scanId;
        return e;
    }

    public String getId() { return id; }
}
