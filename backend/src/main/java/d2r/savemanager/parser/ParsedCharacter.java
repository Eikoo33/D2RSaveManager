package d2r.savemanager.parser;

import java.io.Serializable;
import java.util.ArrayList;
import java.util.List;

/**
 * Personnage décodé depuis un fichier .d2s.
 */
public final class ParsedCharacter implements Serializable {

    private static final long serialVersionUID = 1L;

    public int version;
    public String name = "";
    public int classId;
    public int level;
    public boolean hardcore;
    public boolean dead;
    public boolean expansion;
    public boolean ladder;
    /** 1 classique, 2 Lord of Destruction, 3 Reign of the Warlock. */
    public int gameVersion;
    public long lastSaveTime;
    public long gold;
    public long stashGold;
    public boolean hasMercenary;
    public final List<ParsedItem> items = new ArrayList<>();
    public final List<ParsedItem> corpseItems = new ArrayList<>();
    public final List<ParsedItem> mercItems = new ArrayList<>();
    public final List<ParsedItem> golemItems = new ArrayList<>();
    /** Message si le décodage des objets a échoué en cours de route. */
    public String itemError;
}
