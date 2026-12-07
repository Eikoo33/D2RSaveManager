package d2r.savemanager.parser;

import java.util.ArrayList;
import java.util.List;

import d2r.savemanager.gamedata.CodecTables;
import d2r.savemanager.gamedata.GameData.ItemBase;
import d2r.savemanager.gamedata.GameData.StatDef;
import d2r.savemanager.gamedata.Language;

/**
 * Décodage des objets (format D2R, versions de sauvegarde 97 à 105).
 */
public final class ItemParser {

    private static final int STAT_ARMOR_CLASS = 31;
    private static final int STAT_DURABILITY = 72;
    private static final int STAT_MAX_DURABILITY = 73;
    private static final int STAT_NUM_SOCKETS = 194;
    private static final int STAT_QUEST_DIFFICULTY = 356;
    private static final int STAT_TERMINATOR = 511;

    private static final String V100_STACKABLE =
            "rvs rvl gcv gfv gsv gzv gpv gcy gfy gsy gly gpy gcb gfb gsb glb gpb gcg gfg gsg glg gpg gcr gfr gsr "
                    + "glr gpr gcw gfw gsw glw gpw skc skf sku skl skz r01 r02 r03 r04 r05 r06 r07 r08 r09 r10 r11 "
                    + "r12 r13 r14 r15 r16 r17 r18 r19 r20 r21 r22 r23 r24 r25 r26 r27 r28 r29 r30 r31 r32 r33 "
                    + "pk1 pk2 pk3 dhn bey mbr toa tes ceh bet fed ";

    private final CodecTables data;

    public ItemParser(CodecTables data) {
        this.data = data;
    }

    /** Lit une liste "JM" + nombre + objets. */
    public List<ParsedItem> readItemList(BitReader r, int version) {
        int magic = r.readU16();
        if (magic != 0x4D4A) {
            throw new SaveFormatException(Language.tr("Item section expected (JM), found 0x", "Section d'objets attendue (JM), trouvé 0x") + Integer.toHexString(magic));
        }
        int count = r.readU16();
        List<ParsedItem> items = new ArrayList<>(count);
        for (int i = 0; i < count; i++) {
            items.add(readItem(r, version));
        }
        return items;
    }

    public ParsedItem readItem(BitReader r, int v) {
        ParsedItem item = new ParsedItem();
        if (v <= 96) {
            int magic = r.readU16();
            if (magic != 0x4D4A) {
                throw new SaveFormatException("Objet attendu (JM)");
            }
        }
        long flags = r.readU32();
        boolean gamble = (flags & ParsedItem.LOW_QUALITY) != 0;
        item.flags = (int) (flags & ~(ParsedItem.LOW_QUALITY | 0x00080000));
        item.compact = item.has(ParsedItem.COMPACT);

        int filled;
        try {
            filled = item.compact ? readCompact(r, item, v) : readComplete(r, item, gamble, v);
        } catch (SaveFormatException | IllegalArgumentException e) {
            throw new SaveFormatException("Objet '" + item.code + "' illisible (bit " + r.bitPosition() + ") : "
                    + e.getMessage(), e);
        }
        r.alignToByte();
        item.filledSockets = filled;
        for (int i = 0; i < filled; i++) {
            item.socketed.add(readItem(r, v));
        }
        return item;
    }

    private int readCompact(BitReader r, ParsedItem item, int v) {
        readFormatVersion(r, v);
        readPosition(r, item);
        if (item.has(ParsedItem.IS_EAR)) {
            item.code = "ear";
            r.readBits(3);
            item.earLevel = r.readInt(7);
            item.earName = readString(r, v);
        } else {
            item.code = readCode(r, v);
            if (data.item(item.code).gold()) {
                readGold(r, v);
            }
        }
        ItemBase base = data.item(item.code);
        if (v > 92 && base.quest() && base.questDiffCheck()) {
            StatDef st = data.stat(STAT_QUEST_DIFFICULTY);
            item.questDifficulty = (int) r.readBits(st.saveBits()) - st.saveAdd();
        }
        readRealmData(r, v);
        readAdvancedStackSize(r, item, v);
        item.level = 1;
        item.quality = ParsedItem.Q_NORMAL;
        return 0;
    }

    private int readComplete(BitReader r, ParsedItem item, boolean gamble, int v) {
        readFormatVersion(r, v);
        readPosition(r, item);
        item.code = readCode(r, v);
        if (gamble) {
            item.quality = ParsedItem.Q_INFERIOR;
            return 0;
        }
        int filled = r.readInt(3);
        r.readU32(); // graine
        item.level = Math.max(1, r.readInt(7));
        item.quality = r.readInt(4);
        if (r.readBool()) {
            item.graphic = r.readInt(3); // variante d'image
        }
        if (r.readBool()) {
            r.readBits(11); // affixe automatique
        }
        ItemBase base = data.item(item.code);
        readQualityData(r, item, base);

        if (item.has(ParsedItem.RUNEWORD)) {
            item.runewordId = r.readU16();
        }
        if (item.has(ParsedItem.IS_EAR)) {
            r.readBits(3);
            item.earLevel = r.readInt(7);
            item.earName = readString(r, v);
        } else if (item.has(ParsedItem.PERSONALIZED)) {
            item.personalizedName = readString(r, v);
        }
        readRealmData(r, v);

        if (base.armor()) {
            StatDef ac = data.stat(STAT_ARMOR_CLASS);
            item.defense = (int) r.readBits(ac.saveBits()) - ac.saveAdd();
            readDurability(r, item);
        } else if (base.weapon()) {
            readDurability(r, item);
        } else if (base.gold()) {
            readGold(r, v);
        }

        if (v > 104) {
            if (r.readBool()) {
                item.quantity = r.readInt(9);
            }
        } else if (base.stackable()) {
            item.quantity = r.readInt(9);
        }

        if (item.has(ParsedItem.SOCKETED)) {
            StatDef st = data.stat(STAT_NUM_SOCKETS);
            item.totalSockets = r.readInt(st.saveBits());
        }

        int setMask = 0;
        if (item.quality == ParsedItem.Q_SET) {
            setMask = r.readInt(5);
        }

        readStatList(r, item.stats);
        // une liste de bonus par bit à 1 du masque, du bit de poids faible au bit de poids fort
        for (int m = setMask; m != 0; m &= m - 1) {
            List<ParsedItem.Stat> bonus = new ArrayList<>();
            readStatList(r, bonus);
            item.setBonusStats.add(bonus);
        }
        if (item.has(ParsedItem.RUNEWORD)) {
            readStatList(r, item.runewordStats);
        }
        readChronicle(r, item, v);
        readAdvancedStackSize(r, item, v);
        return filled;
    }

    private void readQualityData(BitReader r, ParsedItem item, ItemBase base) {
        switch (item.quality) {
            case ParsedItem.Q_INFERIOR, ParsedItem.Q_SUPERIOR -> item.fileIndex = r.readInt(3);
            case ParsedItem.Q_MAGIC -> {
                item.magicPrefix = r.readInt(11);
                item.magicSuffix = r.readInt(11);
            }
            case ParsedItem.Q_SET, ParsedItem.Q_UNIQUE -> item.fileIndex = r.readInt(12);
            case ParsedItem.Q_RARE, ParsedItem.Q_CRAFT -> {
                item.rareName1 = r.readU8();
                item.rareName2 = r.readU8();
                for (int i = 0; i < 3; i++) {
                    if (r.readBool()) {
                        item.rarePrefixes[i] = r.readInt(11);
                    }
                    if (r.readBool()) {
                        item.rareSuffixes[i] = r.readInt(11);
                    }
                }
            }
            case ParsedItem.Q_TEMPERED -> {
                item.rareName1 = r.readU8();
                item.rareName2 = r.readU8();
            }
            case ParsedItem.Q_NORMAL -> {
                if (base.charm()) {
                    if (r.readBool()) {
                        item.magicPrefix = r.readInt(11);
                    } else {
                        item.magicSuffix = r.readInt(11);
                    }
                } else if (base.bodyPart() && !base.playerBodyPart()) {
                    r.readBits(10);
                } else if (base.scrollOrBook()) {
                    r.readBits(5);
                }
            }
            default -> {
                // qualité inconnue : rien à lire
            }
        }
    }

    private void readStatList(BitReader r, List<ParsedItem.Stat> out) {
        while (true) {
            int id = r.readInt(9);
            if (id == STAT_TERMINATOR) {
                return;
            }
            StatDef def = data.stat(id);
            // sans paramètre, readInt(0) renvoie 0 sans avancer (contrat testé dans BitReaderTest)
            int layer = r.readInt(def.saveParamBits());
            // valeur affichée (sans le décalage interne ValShift)
            int value = (int) r.readBits(def.saveBits()) - def.saveAdd();
            out.add(new ParsedItem.Stat(id, layer, value));
            for (int paired : pairedStats(id)) {
                StatDef p = data.stat(paired);
                int pv = (int) r.readBits(p.saveBits()) - p.saveAdd();
                out.add(new ParsedItem.Stat(paired, 0, pv));
            }
        }
    }

    private static int[] pairedStats(int id) {
        return switch (id) {
            case 17 -> new int[] {18};
            case 48 -> new int[] {49};
            case 50 -> new int[] {51};
            case 52 -> new int[] {53};
            case 54 -> new int[] {55, 56};
            case 57 -> new int[] {58, 59};
            default -> new int[0];
        };
    }

    private void readPosition(BitReader r, ParsedItem item) {
        item.mode = r.readInt(3);
        if (item.mode == 3) { // au sol
            item.x = r.readU16();
            item.y = r.readU16();
        } else {
            item.bodyLocation = r.readInt(4);
            item.x = r.readInt(4);
            item.y = r.readInt(4);
            item.storePage = r.readInt(3) - 1;
        }
    }

    /** Version de format de l'objet : lue pour avancer, sa valeur ne sert pas. */
    private static void readFormatVersion(BitReader r, int v) {
        if (v > 96) {
            r.readBits(1);
            r.readBits(2);
        } else {
            r.readBits(10);
        }
    }

    private static String readCode(BitReader r, int v) {
        String raw;
        if (v > 96) {
            raw = Huffman.decode(r);
        } else {
            StringBuilder sb = new StringBuilder();
            for (int i = 0; i < 4; i++) {
                sb.append((char) r.readU8());
            }
            raw = sb.toString();
        }
        return raw.trim();
    }

    private static String readString(BitReader r, int v) {
        return v > 97 ? r.read8BitString() : r.read7BitString();
    }

    private static void readGold(BitReader r, int v) {
        boolean big = r.readBool();
        r.readBits(big ? 32 : 12);
        if (v > 96) {
            r.readBool();
        }
    }

    private void readDurability(BitReader r, ParsedItem item) {
        StatDef max = data.stat(STAT_MAX_DURABILITY);
        StatDef cur = data.stat(STAT_DURABILITY);
        int m = (int) r.readBits(max.saveBits()) - max.saveAdd();
        item.maxDurability = m;
        if (m > 0) {
            item.durability = (int) r.readBits(cur.saveBits()) - cur.saveAdd();
        }
    }

    private static void readRealmData(BitReader r, int v) {
        if (v <= 86 || !r.readBool()) {
            return;
        }
        int count = v >= 97 ? 4 : v >= 94 ? 3 : 2;
        r.skipBits(32L * count);
    }

    private static void readAdvancedStackSize(BitReader r, ParsedItem item, int v) {
        if (v <= 99) {
            return;
        }
        boolean present = v <= 101 ? V100_STACKABLE.contains(item.code + " ") : r.readBool();
        if (present) {
            item.stackSize = r.readU8();
        }
    }

    private static void readChronicle(BitReader r, ParsedItem item, int v) {
        if (v <= 99 || !item.has(ParsedItem.CHRONICLE)) {
            return;
        }
        r.readU16();
        boolean compact = item.has(ParsedItem.CHRONICLE_COMPACT);
        if (!compact) {
            r.readU32();
        }
        int count = compact ? 1 : Math.min(8, r.readInt(4));
        r.skipBits(64L * count);
    }
}
