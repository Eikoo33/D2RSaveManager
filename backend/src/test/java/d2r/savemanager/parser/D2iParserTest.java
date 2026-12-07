package d2r.savemanager.parser;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.List;

import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;

import d2r.savemanager.gamedata.Language;
import d2r.savemanager.parser.D2iParser.StashTab;

/** Coffre partagé (.d2i) : une suite d'onglets, chacun précédé d'un en-tête de 64 octets. */
class D2iParserTest {

    private static final D2iParser PARSER = new D2iParser(Fixtures.GAME_DATA);

    /** certains messages suivent la langue de l'interface, globale : on fixe l'anglais (valeur par défaut) */
    @BeforeEach
    void english() {
        Language.setCurrent(Language.EN);
    }

    /** rune compacte Ral (r08) rangée dans le coffre, format 105 */
    private static byte[] ralRune(int x, int y) {
        return new ItemBits().flags(ParsedItem.COMPACT | ParsedItem.IDENTIFIED).format3(0)
                .stored(0, 0, x, y, 4).code("r08").bool(false).bool(false).bytes();
    }

    /** en-tête d'onglet (64 octets) suivi du contenu ; la taille déclarée est celle de l'onglet entier */
    private static byte[] tab(long magic, int version, long gold, int type, byte[] content) {
        return tab(magic, version, gold, type, content, 64 + content.length);
    }

    private static byte[] tab(long magic, int version, long gold, int type, byte[] content, int size) {
        ByteBuffer b = ByteBuffer.allocate(64 + content.length).order(ByteOrder.LITTLE_ENDIAN);
        b.putInt((int) magic).putInt(2).putInt(version).putInt((int) gold);
        b.putShort((short) size).putShort((short) 0).put((byte) type);
        b.position(64);
        b.put(content);
        return b.array();
    }

    private static byte[] tab(int type, long gold, byte[] content) {
        return tab(D2sParser.MAGIC, 105, gold, type, content);
    }

    @Test
    void readsEveryTabOfTheReferenceStash() {
        List<StashTab> tabs = PARSER.parse(Fixtures.save("ModernSharedStashSoftCoreV2.d2i"));

        assertEquals(7, tabs.size());
        int[] types = {0, 0, 0, 0, 0, 1, 2};
        long[] gold = {2500000, 2500000, 2500000, 2171529, 0, 0, 0};
        int[] counts = {38, 24, 6, 0, 38, 91, 0};
        for (int i = 0; i < tabs.size(); i++) {
            StashTab tab = tabs.get(i);
            assertEquals(i, tab.index());
            assertEquals(types[i], tab.type(), "type de l'onglet " + i);
            assertEquals(gold[i], tab.gold(), "or de l'onglet " + i);
            assertEquals(counts[i], tab.items().size(), "objets de l'onglet " + i);
            assertNull(tab.error());
        }
        // premier objet du coffre : une amulette unique en (1, 7)
        ParsedItem amulet = tabs.get(0).items().get(0);
        assertEquals("amu", amulet.code);
        assertEquals(ParsedItem.Q_UNIQUE, amulet.quality);
        assertEquals(302, amulet.fileIndex);
        assertEquals(1, amulet.x);
        assertEquals(7, amulet.y);
        assertEquals(4, amulet.storePage);
        // onglet matériaux : gemmes empilées
        ParsedItem gem = tabs.get(5).items().get(0);
        assertEquals("glb", gem.code);
        assertEquals(21, gem.stackSize);
        assertEquals(D2iParser.TAB_MATERIALS, tabs.get(5).type());
        assertEquals(D2iParser.TAB_NORMAL, tabs.get(0).type());
    }

    @Test
    void readsSyntheticTabsInOrder() {
        byte[] stash = ItemBits.concat(
                tab(0, 1234, ItemBits.list(ralRune(3, 4))),
                tab(1, 0, ItemBits.list(ralRune(0, 0), ralRune(1, 0))));

        List<StashTab> tabs = PARSER.parse(stash);

        assertEquals(2, tabs.size());
        assertEquals(0, tabs.get(0).index());
        assertEquals(1234, tabs.get(0).gold());
        assertEquals(1, tabs.get(0).items().size());
        ParsedItem rune = tabs.get(0).items().get(0);
        assertEquals("r08", rune.code);
        assertEquals(3, rune.x);
        assertEquals(4, rune.y);
        assertEquals(1, tabs.get(1).index());
        assertEquals(1, tabs.get(1).type());
        assertEquals(2, tabs.get(1).items().size());
    }

    @Test
    void skipsToTheNextTabUsingTheDeclaredSize() {
        // le premier onglet déclare 10 octets de plus que sa liste d'objets : ils sont ignorés
        byte[] first = ItemBits.concat(ItemBits.list(ralRune(2, 2)), new byte[10]);
        byte[] stash = ItemBits.concat(tab(0, 5, first), tab(0, 6, ItemBits.list()));

        List<StashTab> tabs = PARSER.parse(stash);

        assertEquals(2, tabs.size());
        assertEquals(1, tabs.get(0).items().size());
        assertEquals(6, tabs.get(1).gold());
        assertTrue(tabs.get(1).items().isEmpty());
    }

    @Test
    void doesNotReadTheItemsOfAChronicleTab() {
        // un onglet de chroniques ne contient pas de liste « JM » : son contenu n'est pas décodé
        byte[] stash = ItemBits.concat(tab(2, 0, new byte[] {'n', 'o', 'p', 'e'}), tab(0, 7, ItemBits.list(ralRune(0, 1))));

        List<StashTab> tabs = PARSER.parse(stash);

        assertEquals(2, tabs.size());
        assertEquals(2, tabs.get(0).type());
        assertTrue(tabs.get(0).items().isEmpty());
        assertNull(tabs.get(0).error());
        assertEquals(1, tabs.get(1).items().size());
    }

    @Test
    void keepsTheErrorOfAnUnreadableTabAndGoesOn() {
        byte[] stash = ItemBits.concat(tab(0, 0, new byte[] {'X', 'X', 0, 0}), tab(0, 9, ItemBits.list(ralRune(0, 0))));

        List<StashTab> tabs = PARSER.parse(stash);

        assertEquals(2, tabs.size());
        assertEquals("Item section expected (JM), found 0x5858", tabs.get(0).error());
        assertTrue(tabs.get(0).items().isEmpty());
        assertNull(tabs.get(1).error());
        assertEquals(1, tabs.get(1).items().size());
    }

    @Test
    void stopsAtDataThatIsNotATab() {
        byte[] stash = ItemBits.concat(tab(0, 1, ItemBits.list()), tab(0x12345678L, 105, 2, 0, ItemBits.list()));

        List<StashTab> tabs = PARSER.parse(stash);

        assertEquals(1, tabs.size());
        assertEquals(1, tabs.get(0).gold());
    }

    @Test
    void stopsAtATabOfSizeZero() {
        byte[] stash = ItemBits.concat(
                tab(0, 1, ItemBits.list()),
                tab(D2sParser.MAGIC, 105, 2, 0, ItemBits.list(), 0),
                tab(0, 3, ItemBits.list()));

        List<StashTab> tabs = PARSER.parse(stash);

        assertEquals(1, tabs.size());
        assertEquals(1, tabs.get(0).gold());
    }

    @Test
    void ignoresATrailingHeaderWithoutContent() {
        // il ne reste que 64 octets : un en-tête seul n'est pas un onglet
        byte[] stash = ItemBits.concat(tab(0, 1, ItemBits.list()), tab(0, 2, new byte[0]));

        List<StashTab> tabs = PARSER.parse(stash);

        assertEquals(1, tabs.size());
    }

    @Test
    void readsATabThatEndsOneByteAfterItsHeader() {
        // 65 octets : l'onglet est lu ; le marqueur « JM » de sa liste (16 bits) dépasse la fin
        List<StashTab> tabs = PARSER.parse(tab(0, 4, new byte[] {'J'}));

        assertEquals(1, tabs.size());
        assertEquals(4, tabs.get(0).gold());
        assertEquals("Fin de fichier inattendue (bit 512)", tabs.get(0).error());
    }

    @Test
    void emptyDataHasNoTab() {
        assertTrue(PARSER.parse(new byte[0]).isEmpty());
    }
}
