package d2r.savemanager.parser;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.ByteArrayOutputStream;
import java.nio.charset.StandardCharsets;

import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;

import d2r.savemanager.gamedata.Language;
import d2r.savemanager.parser.BitReaderTest.BitWriter;

/** Fichiers personnage (.d2s) : en-tête, personnage, quêtes, statistiques, puis listes d'objets. */
class D2sParserTest {

    private static final D2sParser PARSER = new D2sParser(Fixtures.GAME_DATA);

    private static final int HARDCORE = 0x04;
    private static final int DIED = 0x08;
    private static final int EXPANSION = 0x20;
    private static final int LADDER = 0x40;

    /** certains messages suivent la langue de l'interface, globale : on fixe l'anglais (valeur par défaut) */
    @BeforeEach
    void english() {
        Language.setCurrent(Language.EN);
    }

    // ------------------------------------------------------------------ sauvegardes de référence

    @Test
    void readsARecentCharacter() {
        ParsedCharacter c = PARSER.parse(Fixtures.save("Eikar.d2s"));

        assertEquals(105, c.version);
        assertEquals("Eikar", c.name);
        assertEquals(7, c.classId);
        assertEquals(95, c.level);
        assertTrue(c.dead);
        assertFalse(c.hardcore);
        assertFalse(c.ladder);
        assertTrue(c.expansion);
        assertEquals(3, c.gameVersion);
        assertEquals(1795638781L, c.lastSaveTime);
        assertEquals(123191, c.gold);
        assertEquals(2500000, c.stashGold);
        assertTrue(c.hasMercenary);
        assertNull(c.itemError);
        assertEquals(38, c.items.size());
        assertTrue(c.corpseItems.isEmpty());
        assertTrue(c.mercItems.isEmpty());
        assertTrue(c.golemItems.isEmpty());
        ParsedItem first = c.items.get(0);
        assertEquals("cm3", first.code);
        assertEquals(3, first.x);
        assertEquals(1, first.y);
        assertEquals(402, first.fileIndex);
    }

    @Test
    void readsAMuleWithoutMercenary() {
        ParsedCharacter c = PARSER.parse(Fixtures.save("Mule-OneHand.d2s"));

        assertEquals("Mule-OneHand", c.name);
        assertEquals(1, c.classId);
        assertEquals(1, c.level);
        assertFalse(c.dead);
        assertFalse(c.hasMercenary);
        assertEquals(0, c.gold);
        assertEquals(0, c.stashGold);
        assertEquals(26, c.items.size());
        assertNull(c.itemError);
    }

    @Test
    void readsOlderFormats() {
        Object[][] expected = {
                {"MuleItemIII.d2s", 99, "MuleItemIII", 32, 1676994668L},
                {"MuleItemVI.d2s", 98, "MuleItemVI", 36, 1653822418L},
                {"MuleItemV.d2s", 97, "MuleItemV", 36, 1642204110L},
        };
        for (Object[] e : expected) {
            ParsedCharacter c = PARSER.parse(Fixtures.save((String) e[0]));
            assertEquals(e[1], c.version, (String) e[0]);
            assertEquals(e[2], c.name, (String) e[0]);
            assertEquals(4, c.classId, (String) e[0]);
            assertEquals(1, c.level, (String) e[0]);
            assertTrue(c.expansion, (String) e[0]);
            assertEquals(3, c.gameVersion, (String) e[0]);
            assertEquals(e[4], c.lastSaveTime, (String) e[0]);
            assertEquals(e[3], c.items.size(), (String) e[0]);
            assertNull(c.itemError, (String) e[0]);
        }
    }

    // ------------------------------------------------------------------ somme de contrôle

    @Test
    void checksumOfTheReferenceSavesIsValid() {
        for (String name : new String[] {"Eikar.d2s", "Lydia.d2s", "MuleItemV.d2s"}) {
            assertTrue(D2sParser.checksumValid(Fixtures.save(name)), name);
        }
    }

    @Test
    void checksumDetectsAChangedByte() {
        byte[] bytes = Fixtures.save("Lydia.d2s");
        bytes[100] ^= 1;
        assertFalse(D2sParser.checksumValid(bytes));
    }

    @Test
    void checksumDetectsAChangeInEachByteOfTheStoredValue() {
        for (int i = 12; i < 16; i++) {
            byte[] bytes = Fixtures.save("Eikar.d2s");
            bytes[i] ^= 0x10;
            assertFalse(D2sParser.checksumValid(bytes), "octet " + i);
        }
    }

    @Test
    void checksumSkipsExactlyTheFourStoredBytes() {
        // seul l'octet 16 compte : somme = 1 ; l'octet 12 (somme stockée) n'entre pas dans le calcul
        byte[] bytes = new byte[17];
        bytes[12] = 1;
        bytes[16] = 1;
        assertTrue(D2sParser.checksumValid(bytes));
        // l'octet 11, juste avant la somme stockée, compte : décalé de 5 rangs, il vaut 32
        bytes[11] = 1;
        bytes[12] = 33;
        assertTrue(D2sParser.checksumValid(bytes));
    }

    @Test
    void checksumNeedsTheSixteenByteHeader() {
        assertTrue(D2sParser.checksumValid(new byte[16]));
        assertFalse(D2sParser.checksumValid(new byte[15]));
    }

    // ------------------------------------------------------------------ en-tête et personnage

    @Test
    void rejectsAFileWithoutTheSignature() {
        byte[] bytes = new D2s().bytes();
        bytes[0] = 0;
        SaveFormatException e = assertThrows(SaveFormatException.class, () -> PARSER.parse(bytes));
        assertEquals("Ce n'est pas un fichier .d2s valide", e.getMessage());
    }

    @Test
    void rejectsVersionsBefore97() {
        D2s d2s = new D2s();
        d2s.version = 96;
        SaveFormatException e = assertThrows(SaveFormatException.class, () -> PARSER.parse(d2s.bytes()));
        assertEquals("Version de sauvegarde non prise en charge : 96", e.getMessage());
    }

    @Test
    void readsTheCharacterOfAVersion104File() {
        D2s d2s = new D2s();
        d2s.version = 104;
        d2s.classId = 5;
        d2s.level = 42;
        d2s.lastSaveTime = 0xF0000001L;
        d2s.previewName = "Aperçu";

        ParsedCharacter c = PARSER.parse(d2s.bytes());

        assertEquals(104, c.version);
        assertEquals("Aperçu", c.name);
        assertEquals(5, c.classId);
        assertEquals(42, c.level);
        assertEquals(0xF0000001L, c.lastSaveTime);
        assertEquals(3, c.gameVersion);
        assertTrue(c.expansion);
        assertNull(c.itemError);
        assertEquals(1, c.items.size());
    }

    @Test
    void takesTheNameFromThePreviewAfterVersion97() {
        D2s d2s = new D2s();
        d2s.version = 98;
        d2s.legacyName = "Ancien";
        d2s.previewName = "Nouveau";
        assertEquals("Nouveau", PARSER.parse(d2s.bytes()).name);

        d2s.version = 103;
        assertEquals("Nouveau", PARSER.parse(d2s.bytes()).name);

        d2s.version = 97;
        assertEquals("Ancien", PARSER.parse(d2s.bytes()).name);
    }

    @Test
    void readsEachCharacterFlag() {
        assertFlags(0, false, false, false);
        assertFlags(HARDCORE, true, false, false);
        assertFlags(DIED, false, true, false);
        assertFlags(LADDER, false, false, true);
        assertFlags(HARDCORE | DIED | LADDER, true, true, true);
    }

    private static void assertFlags(int flags, boolean hardcore, boolean dead, boolean ladder) {
        D2s d2s = new D2s();
        d2s.flags = flags | EXPANSION;
        ParsedCharacter c = PARSER.parse(d2s.bytes());
        assertEquals(hardcore, c.hardcore, "hardcore, drapeaux " + flags);
        assertEquals(dead, c.dead, "mort, drapeaux " + flags);
        assertEquals(ladder, c.ladder, "ladder, drapeaux " + flags);
    }

    @Test
    void recentFormatsTakeTheGameVersionFromThePreview() {
        // version 104 et plus : l'extension se déduit de la version du jeu, pas du drapeau
        assertGame(105, 0, 1, 1, false);
        assertGame(105, EXPANSION, 1, 1, false);
        assertGame(105, 0, 2, 2, true);
        assertGame(104, 0, 3, 3, true);
    }

    @Test
    void olderFormatsTakeTheExpansionFromTheFlags() {
        assertGame(103, 0, 1, 1, false);
        assertGame(103, EXPANSION, 1, 1, true);
        assertGame(103, EXPANSION, 3, 3, true);
        assertGame(97, 0, 2, 2, false);
        // version du jeu absente ou inconnue : 2 avec l'extension, 1 sans
        assertGame(103, EXPANSION, 0, 2, true);
        assertGame(103, 0, 0, 1, false);
        assertGame(99, EXPANSION, 4, 2, true);
        assertGame(99, 0, 4, 1, false);
    }

    private static void assertGame(int version, int flags, int storedGameVersion, int gameVersion, boolean expansion) {
        D2s d2s = new D2s();
        d2s.version = version;
        d2s.flags = flags;
        d2s.gameVersion = storedGameVersion;
        ParsedCharacter c = PARSER.parse(d2s.bytes());
        String context = "version " + version + ", drapeaux " + flags + ", jeu " + storedGameVersion;
        assertEquals(gameVersion, c.gameVersion, context);
        assertEquals(expansion, c.expansion, context);
        assertNull(c.itemError, context);
    }

    @Test
    void anyMercenaryFieldMeansAMercenary() {
        assertMercenary(0, 0, 0, false);
        assertMercenary(7, 0, 0, true);
        assertMercenary(0, 3, 0, true);
        assertMercenary(0, 0, 1000, true);
    }

    private static void assertMercenary(long seed, int name, long xp, boolean expected) {
        D2s d2s = new D2s();
        d2s.mercSeed = seed;
        d2s.mercName = name;
        d2s.mercXp = xp;
        d2s.tail = tail(corpses(), expected ? mercenary(rune(105, 0)) : new byte[] {'j', 'f'}, new byte[] {'k', 'f', 0});
        ParsedCharacter c = PARSER.parse(d2s.bytes());
        assertEquals(expected, c.hasMercenary);
        assertEquals(expected ? 1 : 0, c.mercItems.size());
        assertNull(c.itemError);
    }

    // ------------------------------------------------------------------ sections

    @Test
    void rejectsAMissingQuestSection() {
        D2s d2s = new D2s();
        d2s.questsMarker = 0;
        assertEquals("Quests section not found", assertThrows(SaveFormatException.class, () -> PARSER.parse(d2s.bytes())).getMessage());
    }

    @Test
    void rejectsAMissingWaypointSection() {
        D2s d2s = new D2s();
        d2s.waypointsMarker = 0;
        assertEquals("Section des points de passage introuvable",
                assertThrows(SaveFormatException.class, () -> PARSER.parse(d2s.bytes())).getMessage());
    }

    @Test
    void rejectsAMissingNpcSection() {
        D2s d2s = new D2s();
        d2s.npcMarker = 0x7702;
        assertEquals("Section PNJ introuvable", assertThrows(SaveFormatException.class, () -> PARSER.parse(d2s.bytes())).getMessage());
    }

    @Test
    void rejectsAMissingStatSection() {
        D2s d2s = new D2s();
        d2s.statsMarker = 0;
        assertEquals("Section des statistiques introuvable",
                assertThrows(SaveFormatException.class, () -> PARSER.parse(d2s.bytes())).getMessage());
    }

    @Test
    void rejectsAMissingSkillSection() {
        D2s d2s = new D2s();
        d2s.skillsMarker = 0;
        assertEquals("Skills section not found", assertThrows(SaveFormatException.class, () -> PARSER.parse(d2s.bytes())).getMessage());
    }

    @Test
    void readsGoldFromTheStatistics() {
        D2s d2s = new D2s();
        // force (10 bits), or sur soi et or du coffre (25 bits chacun), niveau (7 bits) : 76 bits, réalignés sur l'octet
        d2s.stats = new long[][] {{0, 10, 55}, {14, 25, 990000}, {15, 25, 2500000}, {12, 7, 80}};

        ParsedCharacter c = PARSER.parse(d2s.bytes());

        assertEquals(990000, c.gold);
        assertEquals(2500000, c.stashGold);
        assertNull(c.itemError);
        assertEquals(1, c.items.size());
    }

    @Test
    void skipsTheSkillBytesBeforeTheItems() {
        D2s d2s = new D2s();
        d2s.numSkills = 30;
        ParsedCharacter c = PARSER.parse(d2s.bytes());
        assertNull(c.itemError);
        assertEquals("r08", c.items.get(0).code);
    }

    @Test
    void readsCorpseMercenaryAndGolemItems() {
        D2s d2s = new D2s();
        d2s.mercSeed = 1;
        d2s.tail = tail(corpses(list(rune(105, 1)), list(rune(105, 2), rune(105, 3))),
                mercenary(rune(105, 4), rune(105, 5)), golem(rune(105, 6)));

        ParsedCharacter c = PARSER.parse(d2s.bytes());

        assertNull(c.itemError);
        assertEquals(1, c.items.size());
        assertEquals(3, c.corpseItems.size());
        assertEquals(1, c.corpseItems.get(0).x);
        assertEquals(3, c.corpseItems.get(2).x);
        assertEquals(2, c.mercItems.size());
        assertEquals(5, c.mercItems.get(1).x);
        assertEquals(1, c.golemItems.size());
        assertEquals(6, c.golemItems.get(0).x);
    }

    @Test
    void withoutMercenaryTheGolemFollowsTheMercenaryMarker() {
        D2s d2s = new D2s();
        d2s.tail = tail(corpses(), new byte[] {'j', 'f'}, golem(rune(105, 7)));

        ParsedCharacter c = PARSER.parse(d2s.bytes());

        assertNull(c.itemError);
        assertTrue(c.mercItems.isEmpty());
        assertEquals(7, c.golemItems.get(0).x);
    }

    @Test
    void noGolemWhenTheFlagIsZeroOrTheMarkerIsMissing() {
        D2s d2s = new D2s();
        d2s.tail = tail(corpses(), new byte[] {'j', 'f', 'k', 'f', 0});
        ParsedCharacter c = PARSER.parse(d2s.bytes());
        assertNull(c.itemError);
        assertTrue(c.golemItems.isEmpty());

        d2s.tail = tail(corpses(), new byte[] {'j', 'f', 'x', 'x', 1});
        c = PARSER.parse(d2s.bytes());
        assertNull(c.itemError);
        assertTrue(c.golemItems.isEmpty());
    }

    @Test
    void classicCharactersHaveNoMercenaryOrGolemSection() {
        D2s d2s = new D2s();
        d2s.gameVersion = 1;
        d2s.mercSeed = 1;
        d2s.tail = tail(corpses(), new byte[] {'?', '?'});

        ParsedCharacter c = PARSER.parse(d2s.bytes());

        assertFalse(c.expansion);
        assertTrue(c.hasMercenary);
        assertNull(c.itemError);
        assertTrue(c.mercItems.isEmpty());
    }

    @Test
    void keepsTheItemsReadBeforeAnItemError() {
        D2s d2s = new D2s();
        d2s.tail = tail(new byte[] {'x', 'x', 0, 0});
        ParsedCharacter c = PARSER.parse(d2s.bytes());
        assertEquals("Section cadavres introuvable", c.itemError);
        assertEquals(1, c.items.size());

        d2s.tail = tail(corpses(), new byte[] {'j', 'g'});
        c = PARSER.parse(d2s.bytes());
        assertEquals("Section mercenaire introuvable", c.itemError);
    }

    @Test
    void reportsAnUnreadablePlayerItemList() {
        D2s d2s = new D2s();
        d2s.items = new byte[] {'J', 'N', 0, 0};
        ParsedCharacter c = PARSER.parse(d2s.bytes());
        assertEquals("Item section expected (JM), found 0x4e4a", c.itemError);
        assertTrue(c.items.isEmpty());
    }

    // ------------------------------------------------------------------ fabrication de fichiers

    /** rune Ral (r08) compacte, au format de la version de sauvegarde donnée, en colonne x */
    private static byte[] rune(int version, int x) {
        ItemBits bits = new ItemBits().flags(ParsedItem.COMPACT | ParsedItem.IDENTIFIED).format3(0)
                .stored(0, 0, x, 0, 0).code("r08").bool(false); // pas de données de royaume
        if (version > 101) {
            bits.bool(false); // pas de taille de pile
        } else if (version > 99) {
            bits.bits(1, 8); // r08 est empilable : taille de pile sur 8 bits
        }
        return bits.bytes();
    }

    private static byte[] list(byte[]... items) {
        return ItemBits.list(items);
    }

    /** section des cadavres : « JM », nombre, puis pour chacun 12 octets et sa liste d'objets */
    private static byte[] corpses(byte[]... lists) {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        out.writeBytes(new byte[] {'J', 'M', (byte) lists.length, 0});
        for (byte[] l : lists) {
            out.writeBytes(new byte[12]);
            out.writeBytes(l);
        }
        return out.toByteArray();
    }

    private static byte[] mercenary(byte[]... items) {
        return ItemBits.concat(new byte[] {'j', 'f'}, list(items));
    }

    private static byte[] golem(byte[] item) {
        return ItemBits.concat(new byte[] {'k', 'f', 1}, item);
    }

    private static byte[] tail(byte[]... parts) {
        return ItemBits.concat(parts);
    }

    /** sauvegarde .d2s minimale, champ par champ ; par défaut : version 105, Reign of the Warlock, une rune, rien d'autre */
    static final class D2s {
        int version = 105;
        int flags = EXPANSION;
        int classId = 3;
        int numSkills = 2;
        int level = 12;
        long lastSaveTime = 1_700_000_000L;
        long mercSeed;
        int mercName;
        long mercXp;
        int gameVersion = 3;
        String legacyName = "Ancien";
        String previewName = "Synthe";
        long questsMarker = 0x216F6F57L;
        int waypointsMarker = 0x5357;
        int npcMarker = 0x7701;
        int statsMarker = 0x6667;
        int skillsMarker = 0x6669;
        /** statistiques : identifiant, nombre de bits (CSvBits), valeur */
        long[][] stats = {{12, 7, 12}};
        byte[] items = list(rune(105, 0));
        byte[] tail = tail(corpses(), new byte[] {'j', 'f', 'k', 'f', 0});

        byte[] bytes() {
            Out o = new Out();
            o.u32(D2sParser.MAGIC).u32(version).u32(0).u32(0);
            o.u32(0); // arme active
            if (version < 104) {
                o.text(legacyName, 16);
            }
            o.u32(flags).u8(classId).u8(0).u8(numSkills).u8(level);
            o.u32(0).u32(lastSaveTime).u32(0);
            o.zeros(16 * 4 + 4 * 4).zeros(32).zeros(3).u32(0);
            o.u32(0).u32(mercSeed).u16(mercName).u16(0).u32(mercXp);
            if (version >= 104) {
                o.zeros(6 * 8 + 6 * 4).u8(0).u8(gameVersion).u16(0).zeros(4 * 12).text(previewName, 96);
            } else {
                o.zeros(16).u8(0).u8(gameVersion).u16(0).zeros(8).zeros(4 * 12).text(previewName, 60);
            }
            o.u32(0).u32(0);
            o.u32(questsMarker).zeros(298 - 4);
            o.u16(waypointsMarker).zeros(80 - 2);
            o.u16(npcMarker).zeros(52 - 2);
            o.u16(statsMarker);
            BitWriter w = new BitWriter();
            for (long[] stat : stats) {
                w.write(stat[0], 9);
                w.write(stat[2], (int) stat[1]);
            }
            w.write(0x1FF, 9);
            o.raw(w.bytes());
            o.u16(skillsMarker).zeros(numSkills);
            o.raw(items).raw(tail);
            return o.out.toByteArray();
        }
    }

    /** écriture little-endian */
    private static final class Out {
        final ByteArrayOutputStream out = new ByteArrayOutputStream();

        Out u8(int v) {
            out.write(v);
            return this;
        }

        Out u16(int v) {
            return u8(v & 0xFF).u8((v >> 8) & 0xFF);
        }

        Out u32(long v) {
            return u16((int) (v & 0xFFFF)).u16((int) ((v >> 16) & 0xFFFF));
        }

        Out zeros(int n) {
            out.writeBytes(new byte[n]);
            return this;
        }

        Out raw(byte[] b) {
            out.writeBytes(b);
            return this;
        }

        /** texte UTF-8 dans un champ de taille fixe complété par des nuls */
        Out text(String s, int size) {
            byte[] b = new byte[size];
            byte[] t = s.getBytes(StandardCharsets.UTF_8);
            System.arraycopy(t, 0, b, 0, t.length);
            return raw(b);
        }
    }
}
