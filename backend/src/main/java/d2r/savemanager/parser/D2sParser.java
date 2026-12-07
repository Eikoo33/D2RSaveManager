package d2r.savemanager.parser;

import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.gamedata.GameData.StatDef;
import d2r.savemanager.gamedata.Language;

/**
 * Lecture des fichiers personnage .d2s (D2R, versions 97 à 105).
 */
public final class D2sParser {

    public static final long MAGIC = 0xAA55AA55L;

    private static final int FLAG_HARDCORE = 0x04;
    private static final int FLAG_DIED = 0x08;
    private static final int FLAG_EXPANSION = 0x20;
    private static final int FLAG_LADDER = 0x40;

    private final GameData data;

    public D2sParser(GameData data) {
        this.data = data;
    }

    public ParsedCharacter parse(byte[] bytes) {
        BitReader r = new BitReader(bytes);
        if (r.readU32() != MAGIC) {
            throw new SaveFormatException("Ce n'est pas un fichier .d2s valide");
        }
        ParsedCharacter c = new ParsedCharacter();
        int v = (int) r.readU32();
        c.version = v;
        if (v < 97) {
            throw new SaveFormatException("Version de sauvegarde non prise en charge : " + v);
        }
        ItemParser itemParser = new ItemParser(data.codec(v));
        r.readU32(); // taille
        r.readU32(); // somme de contrôle

        int numSkills = readCharacterSection(r, c, v);
        skipQuestsWaypointsIntro(r);
        readStats(r, c, v);

        // compétences
        if (r.readU16() != 0x6669) {
            throw new SaveFormatException(Language.tr("Skills section not found", "Section de compétences introuvable"));
        }
        r.skipBytes(numSkills);

        try {
            c.items.addAll(itemParser.readItemList(r, v));
            // cadavres
            if (r.readU16() != 0x4D4A) {
                throw new SaveFormatException("Section cadavres introuvable");
            }
            int corpses = r.readU16();
            for (int i = 0; i < corpses; i++) {
                r.skipBytes(12);
                c.corpseItems.addAll(itemParser.readItemList(r, v));
            }
            if (c.expansion) {
                if (r.readU16() != 0x666A) {
                    throw new SaveFormatException("Section mercenaire introuvable");
                }
                if (c.hasMercenary) {
                    c.mercItems.addAll(itemParser.readItemList(r, v));
                }
                if (r.readU16() == 0x666B && r.readU8() != 0) {
                    c.golemItems.add(itemParser.readItem(r, v));
                }
            }
        } catch (SaveFormatException e) {
            c.itemError = e.getMessage();
        }
        return c;
    }

    private int readCharacterSection(BitReader r, ParsedCharacter c, int v) {
        r.readU32(); // arme active
        String legacyName = v < 104 ? r.readFixedString(16) : "";
        int flags = (int) r.readU32();
        c.classId = r.readU8();
        r.readU8(); // nombre de stats
        int numSkills = r.readU8();
        c.level = r.readU8();
        r.readU32(); // création
        c.lastSaveTime = r.readU32();
        r.readU32(); // temps de jeu
        r.skipBytes(16 * 4 + 4 * 4); // raccourcis + compétences actives
        r.skipBytes(16 + 16); // apparence
        r.skipBytes(3); // ville par difficulté
        r.readU32(); // graine de carte
        // mercenaire
        r.readU32();
        long mercSeed = r.readU32();
        int mercName = r.readU16();
        r.readU16();
        long mercXp = r.readU32();
        c.hasMercenary = mercSeed != 0 || mercName != 0 || mercXp != 0;

        // aperçu (sélection du personnage)
        int gameVersion;
        String previewName;
        if (v >= 104) {
            r.skipBytes(6 * 8 + 6 * 4);
            r.readU8();
            gameVersion = r.readU8();
            r.readU16();
            r.skipBytes(4 * 12);
            previewName = r.readFixedString(96);
        } else {
            r.skipBytes(16);
            r.readU8();
            gameVersion = r.readU8();
            r.readU16();
            r.skipBytes(8);
            r.skipBytes(4 * 12);
            previewName = r.readFixedString(60);
        }
        r.readU64();

        c.name = v > 97 ? previewName : legacyName;
        c.hardcore = (flags & FLAG_HARDCORE) != 0;
        c.dead = (flags & FLAG_DIED) != 0;
        c.ladder = (flags & FLAG_LADDER) != 0;
        if (v >= 104) {
            c.gameVersion = gameVersion;
            c.expansion = gameVersion > 1;
        } else {
            c.expansion = (flags & FLAG_EXPANSION) != 0;
            c.gameVersion = (gameVersion >= 1 && gameVersion <= 3) ? gameVersion : (c.expansion ? 2 : 1);
        }
        return numSkills;
    }

    private static void skipQuestsWaypointsIntro(BitReader r) {
        if (r.readU32() != 0x216F6F57L) { // "Woo!"
            throw new SaveFormatException(Language.tr("Quests section not found", "Section des quêtes introuvable"));
        }
        r.skipBytes(298 - 4);
        if (r.readU16() != 0x5357) { // "WS"
            throw new SaveFormatException("Section des points de passage introuvable");
        }
        r.skipBytes(80 - 2);
        int intro = r.readU16();
        if (intro != 0x7701) {
            throw new SaveFormatException("Section PNJ introuvable");
        }
        r.skipBytes(52 - 2);
    }

    private void readStats(BitReader r, ParsedCharacter c, int v) {
        if (r.readU16() != 0x6667) { // "gf"
            throw new SaveFormatException("Section des statistiques introuvable");
        }
        while (true) {
            int id = r.readInt(9);
            if (id == 0x1FF) {
                break;
            }
            // aucune statistique des tables du jeu n'a de CSvParam : la valeur suit directement l'identifiant
            StatDef def = data.codec(v).stat(id);
            long value = r.readBits(def.csvBits());
            if (id == 14) {
                c.gold = value;
            } else if (id == 15) {
                c.stashGold = value;
            }
        }
        r.alignToByte();
    }

    /** Utile pour les tests : vérifie la somme de contrôle du fichier. */
    public static boolean checksumValid(byte[] bytes) {
        if (bytes.length < 16) {
            return false;
        }
        int checksum = 0;
        for (int i = 0; i < bytes.length; i++) {
            int b = (i >= 12 && i < 16) ? 0 : bytes[i] & 0xFF;
            checksum = Integer.rotateLeft(checksum, 1) + b;
        }
        int stored = (bytes[12] & 0xFF) | (bytes[13] & 0xFF) << 8 | (bytes[14] & 0xFF) << 16 | (bytes[15] & 0xFF) << 24;
        return stored == checksum;
    }
}
