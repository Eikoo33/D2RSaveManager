package d2r.savemanager.parser;

import java.io.Serializable;
import java.util.ArrayList;
import java.util.List;

import d2r.savemanager.gamedata.GameData;

/**
 * Lecture des coffres partagés (.d2i) : une suite d'onglets, chacun avec un en-tête de 64 octets.
 */
public final class D2iParser {

    private static final int HEADER_SIZE = 64;
    public static final int TAB_NORMAL = 0;
    /** onglet matériaux de Reign of the Warlock : runes, gemmes et matériaux empilés */
    public static final int TAB_MATERIALS = 1;
    private static final int TAB_CHRONICLE = 2;

    public record StashTab(int index, int type, long gold, List<ParsedItem> items, String error) implements Serializable {
    }

    private final GameData data;

    public D2iParser(GameData data) {
        this.data = data;
    }

    public List<StashTab> parse(byte[] bytes) {
        BitReader r = new BitReader(bytes);
        List<StashTab> tabs = new ArrayList<>();
        int index = 0;
        while (r.bitsRemaining() > HEADER_SIZE * 8L) {
            int start = r.bytePosition();
            if (r.readU32() != D2sParser.MAGIC) {
                break;
            }
            r.readU32(); // format
            int version = (int) r.readU32();
            long gold = r.readU32();
            int size = r.readU16();
            r.readU16(); // saison
            int type = r.readU8();
            if (size <= 0) {
                break;
            }
            List<ParsedItem> items = new ArrayList<>();
            String error = null;
            if (type != TAB_CHRONICLE) {
                r.setBytePosition(start + HEADER_SIZE);
                try {
                    items.addAll(new ItemParser(data.codec(version)).readItemList(r, version));
                } catch (SaveFormatException e) {
                    error = e.getMessage();
                }
            }
            tabs.add(new StashTab(index++, type, gold, items, error));
            r.setBytePosition(start + size);
        }
        return tabs;
    }
}
