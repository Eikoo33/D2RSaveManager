package d2r.savemanager.parser;

import java.io.Serializable;
import java.util.ArrayList;
import java.util.List;

/**
 * Objet brut tel que décodé depuis une sauvegarde.
 */
public final class ParsedItem implements Serializable {

    private static final long serialVersionUID = 1L;

    public record Stat(int id, int layer, int value) implements Serializable {
    }

    // Drapeaux d'objet
    public static final int IDENTIFIED = 0x00000010;
    public static final int SOCKETED = 0x00000800;
    public static final int IS_EAR = 0x00010000;
    public static final int COMPACT = 0x00200000;
    public static final int ETHEREAL = 0x00400000;
    public static final int PERSONALIZED = 0x01000000;
    public static final int LOW_QUALITY = 0x02000000;
    public static final int RUNEWORD = 0x04000000;
    public static final int CHRONICLE = 0x10000000;
    public static final int CHRONICLE_COMPACT = 0x20000000;

    // Qualités
    public static final int Q_INFERIOR = 1;
    public static final int Q_NORMAL = 2;
    public static final int Q_SUPERIOR = 3;
    public static final int Q_MAGIC = 4;
    public static final int Q_SET = 5;
    public static final int Q_RARE = 6;
    public static final int Q_UNIQUE = 7;
    public static final int Q_CRAFT = 8;
    public static final int Q_TEMPERED = 9;

    public int flags;
    public String code = "";
    public int mode;
    public int bodyLocation;
    public int x;
    public int y;
    /** Page de rangement : 0 inventaire, 3 cube, 4 coffre (-1 aucune). */
    public int storePage = -1;
    public boolean compact;
    public int quality = Q_NORMAL;
    public int level = 1;
    public int fileIndex = -1;
    public int magicPrefix;
    public int magicSuffix;
    public int rareName1;
    public int rareName2;
    public int[] rarePrefixes = new int[3];
    public int[] rareSuffixes = new int[3];
    public int runewordId = -1;
    public String personalizedName;
    public String earName;
    public int earLevel;
    public Integer defense;
    public Integer maxDurability;
    public Integer durability;
    public Integer quantity;
    public Integer stackSize;
    public int totalSockets;
    public int filledSockets;
    public int questDifficulty = -1;
    /** variante d'image (charmes, anneaux, amulettes, joyaux…), de 0 à 7 ; -1 si l'objet n'en a pas */
    public int graphic = -1;
    public final List<Stat> stats = new ArrayList<>();
    public final List<List<Stat>> setBonusStats = new ArrayList<>();
    public final List<Stat> runewordStats = new ArrayList<>();
    public final List<ParsedItem> socketed = new ArrayList<>();

    public boolean has(int flag) {
        return (flags & flag) != 0;
    }
}
