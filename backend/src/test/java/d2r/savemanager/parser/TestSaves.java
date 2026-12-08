package d2r.savemanager.parser;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;

/** Accès de test, depuis les autres paquets, aux fabriques de sauvegardes de {@link D2sParserTest}. */
public final class TestSaves {

    private TestSaves() {
    }

    /** personnage .d2s minimal (version 105) dont l'inventaire ne contient qu'un objet compact, en (x, y) */
    public static byte[] characterWithCompactItem(String code, int x, int y) {
        return character(3, 3, itemList(compactItem(code, 0, 0, x, y, 0)), new byte[0][], new byte[0][], null);
    }

    /**
     * personnage .d2s (version 105) : classe, version du jeu (1 classique, 2 LoD, 3 Reign of the Warlock), liste
     * d'objets du personnage ({@link #itemList}), objets d'un cadavre, du mercenaire, et golem de fer (null : aucun)
     */
    public static byte[] character(int classId, int gameVersion, byte[] items, byte[][] corpse, byte[][] mercenary,
                                   byte[] golem) {
        D2sParserTest.D2s d2s = new D2sParserTest.D2s();
        d2s.classId = classId;
        d2s.gameVersion = gameVersion;
        d2s.mercSeed = mercenary.length > 0 ? 1 : 0;
        d2s.items = items;
        byte[] corpses = corpse.length == 0 ? new byte[] {'J', 'M', 0, 0}
                : ItemBits.concat(new byte[] {'J', 'M', 1, 0}, new byte[12], itemList(corpse));
        byte[] golemPart = golem == null ? new byte[] {'k', 'f', 0} : ItemBits.concat(new byte[] {'k', 'f', 1}, golem);
        d2s.tail = ItemBits.concat(corpses, new byte[] {'j', 'f'}, mercenary.length > 0 ? itemList(mercenary)
                : new byte[0], golemPart);
        return d2s.bytes();
    }

    /** liste d'objets « JM » + nombre + objets */
    public static byte[] itemList(byte[]... items) {
        return ItemBits.list(items);
    }

    /**
     * objet compact (format 105) sans taille de pile : mode (0 rangé, 1 équipé, 2 ceinture, 4 curseur), emplacement
     * porté, colonne, ligne, page de rangement (0 inventaire, 3 cube, 4 coffre, -1 aucune)
     */
    public static byte[] compactItem(String code, int mode, int bodyLocation, int x, int y, int storePage) {
        return compact(code, mode, bodyLocation, x, y, storePage).bool(false).bytes();
    }

    /** objet compact (format 105) rangé en (x, y) de l'inventaire, avec une taille de pile */
    public static byte[] stackedItem(String code, int x, int y, int stackSize) {
        return compact(code, 0, 0, x, y, 0).bool(true).bits(stackSize, 8).bytes();
    }

    private static ItemBits compact(String code, int mode, int bodyLocation, int x, int y, int storePage) {
        return new ItemBits().flags(ParsedItem.COMPACT | ParsedItem.IDENTIFIED).format3(0)
                .stored(mode, bodyLocation, x, y, storePage).code(code).bool(false); // pas de données de royaume
    }

    /**
     * objet complet (format 105) rangé dans l'inventaire, sans propriété : sa base ne doit être ni une armure, ni une
     * arme, ni de l'or, et sa qualité sans données propres (0 inconnue, 2 normale hors charmes) ;
     * {@code quantity} : null si absente
     */
    public static byte[] completeItem(String code, int quality, Integer quantity) {
        ItemBits bits = new ItemBits().flags(ParsedItem.IDENTIFIED).format3(0).stored(0, 0, 0, 0, 0).code(code)
                .bits(0, 3).bits(0xCAFE, 32).bits(30, 7).bits(quality, 4).bool(false).bool(false)
                .bool(false); // pas de données de royaume
        bits.bool(quantity != null);
        if (quantity != null) {
            bits.bits(quantity, 9);
        }
        return bits.endStats().bool(false).bytes(); // pas de taille de pile
    }

    /** onglet de coffre partagé (version 105) : en-tête de 64 octets, or, type (0 normal, 1 matériaux), contenu */
    public static byte[] stashTab(int type, long gold, byte[] content) {
        ByteBuffer b = ByteBuffer.allocate(64 + content.length).order(ByteOrder.LITTLE_ENDIAN);
        b.putInt((int) D2sParser.MAGIC).putInt(2).putInt(105).putInt((int) gold);
        b.putShort((short) (64 + content.length)).putShort((short) 0).put((byte) type);
        b.position(64);
        b.put(content);
        return b.array();
    }

    /** concatène des blocs d'octets (onglets d'un coffre partagé…) */
    public static byte[] concat(byte[]... parts) {
        return ItemBits.concat(parts);
    }
}
