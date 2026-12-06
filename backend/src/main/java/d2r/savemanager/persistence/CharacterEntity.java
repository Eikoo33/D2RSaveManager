package d2r.savemanager.persistence;

import org.hibernate.annotations.ColumnDefault;

import jakarta.persistence.Column;
import jakarta.persistence.Entity;
import jakarta.persistence.Id;
import jakarta.persistence.Table;

import d2r.savemanager.library.Models.CharacterInfo;
import d2r.savemanager.parser.ParsedCharacter;

/** Personnage tel que lu lors du dernier scan ayant modifié les données. */
@Entity
@Table(name = "save_character")
public class CharacterEntity {

    /** "dossier/nom" ("" pour les personnages actifs). */
    @Id
    @Column(length = 200)
    private String id;

    @Column(nullable = false, length = 64)
    private String name;

    @Column(nullable = false, length = 100)
    private String folder;

    private boolean archived;
    private int classId;
    @Column(length = 64)
    private String className;
    private int level;
    private boolean hardcore;
    private boolean dead;
    private boolean ladder;
    private boolean expansion;
    private int gameVersion;
    private int saveVersion;
    private long lastModified;
    private long gold;
    private long stashGold;
    private int itemCount;
    @Column(length = 2000)
    private String files;
    @Column(length = 2000)
    private String error;
    /** date de dernière sauvegarde écrite dans le fichier par le jeu (secondes). */
    @ColumnDefault("0")
    private long lastSaveTime;
    @ColumnDefault("false")
    private boolean hasMercenary;
    /** objets lus : personnage, mercenaire, cadavre et golem (potions comprises). */
    @ColumnDefault("0")
    private int rawItemCount;
    private long scanId;

    protected CharacterEntity() {
    }

    public static CharacterEntity of(CharacterInfo c, Object parsed, int rawItemCount, long scanId) {
        CharacterEntity e = new CharacterEntity();
        if (parsed instanceof ParsedCharacter p) {
            e.lastSaveTime = p.lastSaveTime;
            e.hasMercenary = p.hasMercenary;
        }
        e.rawItemCount = rawItemCount;
        e.id = c.id();
        e.name = c.name();
        e.folder = c.folder();
        e.archived = c.archived();
        e.classId = c.classId();
        e.className = c.className();
        e.level = c.level();
        e.hardcore = c.hardcore();
        e.dead = c.dead();
        e.ladder = c.ladder();
        e.expansion = c.expansion();
        e.gameVersion = c.gameVersion();
        e.saveVersion = c.saveVersion();
        e.lastModified = c.lastModified();
        e.gold = c.gold();
        e.stashGold = c.stashGold();
        e.itemCount = c.itemCount();
        e.files = Texts.truncate(String.join(",", c.files()), 2000);
        e.error = Texts.truncate(c.error(), 2000);
        e.scanId = scanId;
        return e;
    }

    public String getId() { return id; }
    public String getName() { return name; }
    public String getFolder() { return folder; }
}
