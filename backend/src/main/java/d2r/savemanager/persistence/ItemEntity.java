package d2r.savemanager.persistence;

import java.util.Arrays;
import java.util.stream.Collectors;

import org.hibernate.annotations.ColumnDefault;
import org.hibernate.annotations.JdbcTypeCode;
import org.hibernate.type.SqlTypes;

import jakarta.persistence.Column;
import jakarta.persistence.Entity;
import jakarta.persistence.Id;
import jakarta.persistence.Index;
import jakarta.persistence.Table;

import d2r.savemanager.describe.DescribedItem;
import d2r.savemanager.library.Models.ItemRecord;
import d2r.savemanager.parser.ParsedItem;

/**
 * Objet d'une sauvegarde (personnage, mercenaire ou coffre partagé), décrit dans la langue des objets au moment
 * du scan. Les colonnes principales permettent des requêtes SQL ; {@code json} contient la description complète.
 * Les colonnes {@code raw…} et suivantes reprennent la lecture brute du fichier ; les stats brutes sont dans
 * {@code item_stat}. Un objet serti (rune, gemme, joyau) est une ligne à part, rattachée par {@code parentId}.
 */
@Entity
@Table(name = "item", indexes = {
        @Index(name = "ix_item_owner", columnList = "ownerId"),
        @Index(name = "ix_item_code", columnList = "code"),
        @Index(name = "ix_item_quality", columnList = "quality"),
        @Index(name = "ix_item_parent", columnList = "parentId")})
public class ItemEntity {

    /** identifiant du propriétaire + "#" + rang. */
    @Id
    @Column(length = 230)
    private String id;

    /** false : objet que l'API ne liste pas (potion, pile vide de l'onglet matériaux, objet serti). */
    @ColumnDefault("false")
    private boolean listed;

    /** objet serti : identifiant de l'objet qui le porte ; null sinon. */
    @Column(length = 230)
    private String parentId;

    /** objet serti : rang de la châsse, depuis 0. */
    private Integer socketIndex;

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

    // ---- lecture brute (ParsedItem)
    /** drapeaux de l'objet (identifié, éthéré, mot runique, personnalisé…). */
    @ColumnDefault("0")
    private int rawFlags;
    /** mode : 0 rangé, 1 équipé, 2 ceinture, 6 serti… */
    @ColumnDefault("0")
    private int rawMode;
    /** emplacement d'équipement (1 tête … 12 main gauche de l'arme secondaire), 0 sinon. */
    @ColumnDefault("0")
    private int rawBodyLocation;
    /** page de rangement : 0 inventaire, 3 cube, 4 coffre, -1 aucune. */
    @ColumnDefault("0")
    private int rawStorePage;
    @ColumnDefault("0")
    private int rawX;
    @ColumnDefault("0")
    private int rawY;
    @ColumnDefault("false")
    private boolean rawCompact;
    /** qualité brute : 1 inférieur … 7 unique, 8 artisanal, 9 trempé. */
    @ColumnDefault("0")
    private int rawQuality;
    /** identifiant de l'unique ou de la pièce de set (ou image), -1 sinon. */
    @ColumnDefault("0")
    private int rawFileIndex;
    @ColumnDefault("0")
    private int magicPrefix;
    @ColumnDefault("0")
    private int magicSuffix;
    @ColumnDefault("0")
    private int rareName1;
    @ColumnDefault("0")
    private int rareName2;
    /** affixes d'un objet rare ou artisanal, séparés par des virgules. */
    @Column(length = 40)
    private String rarePrefixes;
    @Column(length = 40)
    private String rareSuffixes;
    @ColumnDefault("0")
    private int runewordId;
    @Column(length = 64)
    private String personalizedName;
    @Column(length = 64)
    private String earName;
    @ColumnDefault("0")
    private int earLevel;
    private Integer durability;
    private Integer maxDurability;
    private Integer stackSize;
    /** difficulté d'un objet de quête, -1 sinon. */
    @ColumnDefault("0")
    private int questDifficulty;
    @ColumnDefault("0")
    private int filledSockets;
    /** variante d'image (charmes, anneaux, amulettes, joyaux), -1 si l'objet n'en a pas. */
    @ColumnDefault("-1")
    private int rawGraphic;

    /** propriétés, une par ligne. */
    @JdbcTypeCode(SqlTypes.LONG32VARCHAR)
    private String properties;

    /** description complète (DescribedItem) en JSON. */
    @JdbcTypeCode(SqlTypes.LONG32VARCHAR)
    private String json;

    private long scanId;

    protected ItemEntity() {
    }

    public static ItemEntity of(ItemRecord r, ParsedItem raw, boolean listed, String parentId, Integer socketIndex,
                                String json, long scanId) {
        DescribedItem d = r.item();
        ItemEntity e = new ItemEntity();
        e.id = r.id();
        e.listed = listed;
        e.parentId = parentId;
        e.socketIndex = socketIndex;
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
        e.rawFlags = raw.flags;
        e.rawMode = raw.mode;
        e.rawBodyLocation = raw.bodyLocation;
        e.rawStorePage = raw.storePage;
        e.rawX = raw.x;
        e.rawY = raw.y;
        e.rawCompact = raw.compact;
        e.rawQuality = raw.quality;
        e.rawFileIndex = raw.fileIndex;
        e.magicPrefix = raw.magicPrefix;
        e.magicSuffix = raw.magicSuffix;
        e.rareName1 = raw.rareName1;
        e.rareName2 = raw.rareName2;
        e.rarePrefixes = join(raw.rarePrefixes);
        e.rareSuffixes = join(raw.rareSuffixes);
        e.runewordId = raw.runewordId;
        e.personalizedName = Texts.truncate(raw.personalizedName, 64);
        e.earName = Texts.truncate(raw.earName, 64);
        e.earLevel = raw.earLevel;
        e.durability = raw.durability;
        e.maxDurability = raw.maxDurability;
        e.stackSize = raw.stackSize;
        e.questDifficulty = raw.questDifficulty;
        e.filledSockets = raw.filledSockets;
        e.rawGraphic = raw.graphic;
        e.properties = String.join("\n", d.properties());
        e.json = json;
        e.scanId = scanId;
        return e;
    }

    private static String join(int[] values) {
        return values == null ? null : Arrays.stream(values).mapToObj(String::valueOf).collect(Collectors.joining(","));
    }

    public String getId() { return id; }
}
