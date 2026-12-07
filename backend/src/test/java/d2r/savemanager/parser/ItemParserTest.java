package d2r.savemanager.parser;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.Arrays;
import java.util.List;

import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;

import d2r.savemanager.gamedata.CodecTables;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.gamedata.TestCodecTables;
import d2r.savemanager.parser.ParsedItem.Stat;

/** Décodage des objets : objets de sauvegardes réelles, puis objets fabriqués bit à bit pour chaque cas du format. */
class ItemParserTest {

    private static final int IDENTIFIED = ParsedItem.IDENTIFIED;
    private static final int COMPACT = ParsedItem.COMPACT | ParsedItem.IDENTIFIED;

    /** statistiques Save Add non nuls là où les tables du jeu ont 0 (voir src/test/resources/testdata/codec/) */
    private static final CodecTables TEST_TABLES = TestCodecTables.load("/testdata/codec/");

    @BeforeEach
    void english() {
        Language.setCurrent(Language.EN);
    }

    // ------------------------------------------------------------------ outils

    private static ParsedItem read(int version, byte[] bytes) {
        return new ItemParser(Fixtures.GAME_DATA.codec(version)).readItem(new BitReader(bytes), version);
    }

    /** lit une liste « JM » ; sert à vérifier qu'un objet s'arrête au bon octet (l'objet suivant est intact) */
    private static List<ParsedItem> readAll(int version, byte[]... items) {
        return new ItemParser(Fixtures.GAME_DATA.codec(version)).readItemList(new BitReader(ItemBits.list(items)), version);
    }

    /** rune Ral (r08) compacte, en colonne x, au format de la version donnée */
    private static byte[] rune(int version, int x) {
        ItemBits bits = new ItemBits();
        if (version <= 96) {
            bits.jm().flags(COMPACT).format10(0).stored(0, 0, x, 0, 0).asciiCode("r08");
        } else {
            bits.flags(COMPACT).format3(0).stored(0, 0, x, 0, 0).code("r08");
        }
        if (version > 86) {
            bits.bool(false); // pas de données de royaume
        }
        if (version > 101) {
            bits.bool(false); // pas de taille de pile
        } else if (version > 99) {
            bits.bits(1, 8); // r08 fait partie des objets empilables des versions 100 et 101
        }
        return bits.bytes();
    }

    /**
     * début d'un objet complet (sauvegarde &gt; 96) : drapeaux, format, position (coffre, 1, 2), code,
     * aucun socle rempli, graine, niveau 30, qualité, sans variante d'image ni affixe automatique
     */
    private static ItemBits complete(int flags, String code, int quality) {
        return new ItemBits().flags(flags).format3(0).stored(0, 0, 1, 2, 4).code(code)
                .bits(0, 3).bits(0xCAFE, 32).bits(30, 7).bits(quality, 4).bool(false).bool(false);
    }

    private static ParsedItem find(List<ParsedItem> items, String code, int x, int y) {
        return items.stream().filter(i -> i.code.equals(code) && i.x == x && i.y == y).findFirst()
                .orElseThrow(() -> new AssertionError("objet absent : " + code + " en " + x + "," + y));
    }

    private static ParsedCharacter character(String file) {
        return new D2sParser(Fixtures.GAME_DATA).parse(Fixtures.save(file));
    }

    // ------------------------------------------------------------------ objets réels (version 105)

    @Test
    void readsAnEquippedUniqueArmor() {
        ParsedItem gloves = find(character("Eikar.d2s").items, "tgl", 10, 0);

        assertEquals(0x800010, gloves.flags);
        assertFalse(gloves.compact);
        assertEquals(1, gloves.mode);
        assertEquals(10, gloves.bodyLocation);
        assertEquals(-1, gloves.storePage);
        assertEquals(ParsedItem.Q_UNIQUE, gloves.quality);
        assertEquals(88, gloves.level);
        assertEquals(105, gloves.fileIndex);
        assertEquals(12, gloves.defense);
        assertEquals(18, gloves.maxDurability);
        assertEquals(18, gloves.durability);
        assertNull(gloves.quantity);
        assertNull(gloves.stackSize);
        assertEquals(-1, gloves.graphic);
        // dégâts de feu : 48 (minimum) est toujours suivi de 49 (maximum)
        assertEquals(List.of(new Stat(16, 0, 25), new Stat(27, 0, 25), new Stat(31, 0, 10), new Stat(48, 0, 1),
                new Stat(49, 0, 6), new Stat(105, 0, 20), new Stat(126, 1, 1)), gloves.stats);
    }

    @Test
    void readsMagicRareAndCraftedJewelry() {
        List<ParsedItem> items = character("Eikar.d2s").items;

        ParsedItem magic = find(items, "amu", 4, 0);
        assertEquals(ParsedItem.Q_MAGIC, magic.quality);
        assertEquals(705, magic.magicPrefix);
        assertEquals(287, magic.magicSuffix);
        assertEquals(0, magic.graphic);
        assertEquals(List.of(new Stat(80, 0, 19), new Stat(188, 58, 3)), magic.stats);

        ParsedItem crafted = find(items, "amu", 5, 3);
        assertEquals(ParsedItem.Q_CRAFT, crafted.quality);
        assertEquals(158, crafted.rareName1);
        assertEquals(133, crafted.rareName2);
        assertArrayEquals(new int[] {238, 713, 370}, crafted.rarePrefixes);
        assertArrayEquals(new int[] {272, 0, 0}, crafted.rareSuffixes);
        assertEquals(1, crafted.graphic);

        ParsedItem rare = find(items, "rin", 6, 0);
        assertEquals(ParsedItem.Q_RARE, rare.quality);
        assertArrayEquals(new int[] {417, 239, 601}, rare.rarePrefixes);
        assertArrayEquals(new int[] {174, 368, 357}, rare.rareSuffixes);

        ParsedItem superior = find(items, "wa7", 8, 0);
        assertEquals(ParsedItem.Q_SUPERIOR, superior.quality);
        assertEquals(7, superior.fileIndex);
        assertEquals(53, superior.defense);
        assertEquals(new Stat(107, 379, 3), superior.stats.get(4));
    }

    @Test
    void readsCompactItemsTomesAndSocketedItems() {
        List<ParsedItem> items = character("Eikar.d2s").items;

        ParsedItem rune = find(items, "rvl", 2, 0);
        assertTrue(rune.compact);
        assertEquals(0xa00410, rune.flags);
        assertEquals(2, rune.mode);
        assertEquals(ParsedItem.Q_NORMAL, rune.quality);
        assertEquals(1, rune.level);
        assertEquals(0, rune.stackSize);

        ParsedItem tome = find(items, "tbk", 0, 0);
        assertEquals(20, tome.quantity);
        assertEquals(0, tome.storePage);

        ParsedItem helm = find(items, "uap", 1, 0);
        assertEquals(1, helm.totalSockets);
        assertEquals(1, helm.filledSockets);
        assertEquals(1, helm.socketed.size());
        assertEquals("gpy", helm.socketed.get(0).code);
        assertEquals(6, helm.socketed.get(0).mode);

        ParsedItem weapon = find(items, "6cs", 4, 0);
        assertNull(weapon.defense);
        assertEquals(35, weapon.maxDurability);
        assertEquals(35, weapon.durability);
        assertEquals(new Stat(1, 0, 49), weapon.stats.get(0));
    }

    @Test
    void readsPersonalizedSetItemsAndRunewords() {
        List<ParsedItem> items = character("Lydia.d2s").items;

        ParsedItem set = find(items, "amc", 2, 0);
        assertEquals("Lydia", set.personalizedName);
        assertTrue(set.has(ParsedItem.PERSONALIZED));
        assertEquals(ParsedItem.Q_SET, set.quality);
        assertEquals(94, set.fileIndex);
        assertEquals(List.of(new Stat(17, 0, 188), new Stat(18, 0, 188), new Stat(19, 0, 50), new Stat(93, 0, 40),
                new Stat(157, 0, 1)), set.stats);
        assertEquals(List.of(List.of(new Stat(52, 0, 114), new Stat(53, 0, 377)), List.of(new Stat(198, 3087, 10)),
                List.of(new Stat(188, 0, 2))), set.setBonusStats);

        ParsedItem runeword = find(items, "amb", 4, 0);
        assertEquals(20565, runeword.runewordId);
        assertEquals(4, runeword.filledSockets);
        assertEquals(4, runeword.socketed.size());
        assertEquals(List.of(new Stat(188, 0, 3)), runeword.stats);
        assertEquals(8, runeword.runewordStats.size());
        assertEquals(new Stat(151, 114, 18), runeword.runewordStats.get(2));
    }

    @Test
    void skipsChronicleDataOfARecentItem() {
        List<ParsedItem> items = character("TotoI.d2s").items;

        ParsedItem chronicle = find(items, "9mt", 9, 7);
        assertTrue(chronicle.has(ParsedItem.CHRONICLE));
        assertEquals(3, chronicle.setBonusStats.size());
        // l'objet suivant est lu correctement
        ParsedItem next = items.get(items.indexOf(chronicle) + 1);
        assertEquals("tbt", next.code);
        assertEquals(10, next.defense);
        assertEquals(List.of(new Stat(11, 0, 150), new Stat(96, 0, 30)), next.stats);
        assertEquals(List.of(List.of(new Stat(39, 0, 8), new Stat(41, 0, 8), new Stat(43, 0, 8), new Stat(45, 0, 8))),
                next.setBonusStats);
    }

    @Test
    void readsItemsOfOlderFormats() {
        for (String file : new String[] {"MuleItemIII.d2s", "MuleItemVI.d2s", "MuleItemV.d2s"}) {
            ParsedItem potion = character(file).items.get(0);
            assertEquals("hp1", potion.code, file);
            assertTrue(potion.compact, file);
            assertNull(potion.stackSize, file);
            assertEquals(2, potion.mode, file);
        }
        ParsedItem set = find(character("MuleItemVI.d2s").items, "9mt", 3, 7);
        assertEquals(List.of(List.of(new Stat(0, 0, 15)), List.of(new Stat(0, 0, 15)), List.of(new Stat(0, 0, 15))),
                set.setBonusStats);
        assertEquals(3, set.totalSockets);
    }

    // ------------------------------------------------------------------ objets compacts

    @Test
    void readsACompactEarWith8BitName() {
        ParsedItem ear = read(105, new ItemBits().flags(COMPACT | ParsedItem.IS_EAR).format3(0).stored(0, 0, 4, 1, 0)
                .bits(2, 3).bits(57, 7).string8("Zoé").bool(false).bool(false).bytes());

        assertEquals("ear", ear.code);
        assertEquals(57, ear.earLevel);
        assertEquals("Zoé", ear.earName);
        assertEquals(4, ear.x);
        assertEquals(1, ear.y);
        assertEquals(0, ear.storePage);
        assertEquals(ParsedItem.Q_NORMAL, ear.quality);
        assertNull(ear.stackSize);
    }

    @Test
    void namesUse7BitCharactersUpToVersion97() {
        byte[] ear97 = new ItemBits().flags(COMPACT | ParsedItem.IS_EAR).format3(0).stored(0, 0, 0, 0, 0)
                .bits(1, 3).bits(9, 7).string7("Kain").bool(false).bytes();
        List<ParsedItem> items = readAll(97, ear97, rune(97, 5));
        assertEquals("Kain", items.get(0).earName);
        assertEquals(5, items.get(1).x);

        byte[] ear98 = new ItemBits().flags(COMPACT | ParsedItem.IS_EAR).format3(0).stored(0, 0, 0, 0, 0)
                .bits(1, 3).bits(9, 7).string8("Kain").bool(false).bytes();
        assertEquals("Kain", read(98, ear98).earName);
    }

    @Test
    void readsTheGoldOfACompactGoldItem() {
        // or : petit montant (12 bits), puis un bit ; ensuite royaume (non) et taille de pile (oui, 77)
        ParsedItem gold = read(105, new ItemBits().flags(COMPACT).format3(0).stored(0, 0, 0, 0, 0).code("gld")
                .bool(false).bits(0x800, 12).bool(false).bool(false).bool(true).bits(77, 8).bytes());

        assertEquals("gld", gold.code);
        assertEquals(77, gold.stackSize);
    }

    @Test
    void readsAVersion96CompactGoldItemWithRealmData() {
        // version 96 : marqueur JM, format sur 10 bits, code ASCII, montant sur 32 bits sans bit final, royaume sur 3 x 32 bits
        byte[] gold = new ItemBits().jm().flags(COMPACT).format10(0).stored(0, 0, 0, 0, 0).asciiCode("gld")
                .bool(true).bits(123456, 32).bool(true).bits(0, 32).bits(0, 32).bits(0, 32).bytes();

        List<ParsedItem> items = readAll(96, gold, rune(96, 5));

        assertEquals("gld", items.get(0).code);
        assertEquals("r08", items.get(1).code);
        assertEquals(5, items.get(1).x);
    }

    @Test
    void realmDataLengthDependsOnTheVersion() {
        // 4 x 32 bits depuis la version 97, 3 x 32 bits de 94 à 96, 2 x 32 bits avant
        assertRealmData(97, 4);
        assertRealmData(94, 3);
        assertRealmData(93, 2);
    }

    private static void assertRealmData(int version, int words) {
        ItemBits item = new ItemBits();
        if (version <= 96) {
            item.jm().flags(COMPACT).format10(0).stored(0, 0, 0, 0, 0).asciiCode("r08");
        } else {
            item.flags(COMPACT).format3(0).stored(0, 0, 0, 0, 0).code("r08");
        }
        item.bool(true);
        for (int i = 0; i < words; i++) {
            item.bits(0, 32);
        }
        List<ParsedItem> items = readAll(version, item.bytes(), rune(version, 6));
        assertEquals(6, items.get(1).x, "version " + version);
        assertEquals("r08", items.get(1).code, "version " + version);
    }

    @Test
    void noRealmDataUpToVersion86() {
        // oreille de 128 bits exactement (nom de 5 caractères de 7 bits) : aucun bit de royaume ne suit
        byte[] ear = new ItemBits().jm().flags(COMPACT | ParsedItem.IS_EAR).format10(0).stored(0, 0, 0, 0, 0)
                .bits(0, 3).bits(3, 7).string7("Nihla").bytes();
        assertEquals(16, ear.length);

        List<ParsedItem> items = readAll(86, ear, rune(86, 7));

        assertEquals("Nihla", items.get(0).earName);
        assertEquals(7, items.get(1).x);
    }

    @Test
    void readsTheQuestDifficultyOfQuestItems() {
        // Livre de compétence (bks) : objet de quête avec difficulté (2 bits)
        ParsedItem book = read(105, new ItemBits().flags(COMPACT).format3(0).stored(0, 0, 0, 0, 0).code("bks")
                .bits(2, 2).bool(false).bool(false).bytes());
        assertEquals(2, book.questDifficulty);
        assertNull(book.stackSize);

        // Coffret horadrim (box) : objet de quête sans difficulté
        ParsedItem cube = read(105, new ItemBits().flags(COMPACT).format3(0).stored(0, 0, 0, 0, 0).code("box")
                .bool(false).bool(true).bits(5, 8).bytes());
        assertEquals(-1, cube.questDifficulty);
        assertEquals(5, cube.stackSize);
    }

    @Test
    void noQuestDifficultyUpToVersion92() {
        // royaume présent (2 x 32 bits) juste après le code : rien n'est lu entre les deux
        byte[] book = new ItemBits().jm().flags(COMPACT).format10(0).stored(0, 0, 0, 0, 0).asciiCode("bks")
                .bool(true).bits(0, 32).bits(0, 32).bytes();

        List<ParsedItem> items = readAll(92, book, rune(92, 3));

        assertEquals(-1, items.get(0).questDifficulty);
        assertEquals(3, items.get(1).x);
    }

    @Test
    void readsAnItemLyingOnTheGround() {
        ParsedItem rune = read(105, new ItemBits().flags(COMPACT).format3(0).onGround(300, 1000).code("r08")
                .bool(false).bool(false).bytes());

        assertEquals(3, rune.mode);
        assertEquals(300, rune.x);
        assertEquals(1000, rune.y);
        assertEquals(0, rune.bodyLocation);
        assertEquals(-1, rune.storePage);
    }

    @Test
    void stackSizeDependsOnTheVersion() {
        // jusqu'à 99 : jamais ; 100 et 101 : selon la liste des objets empilables ; depuis 102 : un bit l'annonce
        List<ParsedItem> v99 = readAll(99, rune(99, 0), rune(99, 1));
        assertNull(v99.get(0).stackSize);
        assertEquals(1, v99.get(1).x);

        assertEquals(1, read(100, rune(100, 0)).stackSize);
        byte[] runeWithStack6 = new ItemBits().flags(COMPACT).format3(0).stored(0, 0, 0, 0, 0).code("r08").bool(false)
                .bits(6, 8).bytes();
        assertEquals(6, read(101, runeWithStack6).stackSize);
        byte[] potion = new ItemBits().flags(COMPACT).format3(0).stored(0, 0, 0, 0, 0).code("hp1").bool(false).bytes();
        List<ParsedItem> v101 = readAll(101, potion, rune(101, 2));
        assertNull(v101.get(0).stackSize);
        assertEquals(2, v101.get(1).x);

        byte[] announced = new ItemBits().flags(COMPACT).format3(0).stored(0, 0, 0, 0, 0).code("hp1").bool(false)
                .bool(true).bits(12, 8).bytes();
        assertEquals(12, read(102, announced).stackSize);
    }

    // ------------------------------------------------------------------ objets complets

    @Test
    void aGambledItemStopsAfterItsCode() {
        // drapeau « qualité basse » (achat au joueur) : le reste de l'objet n'est pas enregistré
        int flags = ParsedItem.LOW_QUALITY | 0x00080000 | IDENTIFIED;
        byte[] gambled = new ItemBits().flags(flags).format3(0).stored(0, 0, 0, 0, 4).code("hax").bytes();

        List<ParsedItem> items = readAll(105, gambled, rune(105, 4));

        ParsedItem axe = items.get(0);
        assertEquals("hax", axe.code);
        assertEquals(ParsedItem.Q_INFERIOR, axe.quality);
        assertEquals(IDENTIFIED, axe.flags); // les deux drapeaux internes sont retirés
        assertEquals(1, axe.level);
        assertEquals(0, axe.filledSockets);
        assertNull(axe.maxDurability);
        assertEquals(4, items.get(1).x);
    }

    @Test
    void readsTheCommonFieldsOfACompleteItem() {
        // variante d'image (3 bits) et affixe automatique (11 bits)
        ParsedItem ring = read(105, new ItemBits().flags(IDENTIFIED).format3(0).stored(1, 6, 6, 0, -1).code("rin")
                .bits(0, 3).bits(1, 32).bits(127, 7).bits(ParsedItem.Q_NORMAL, 4).bool(true).bits(5, 3).bool(true)
                .bits(2047, 11).bool(false).bool(false).endStats().bool(false).bytes());

        assertEquals(127, ring.level);
        assertEquals(5, ring.graphic);
        assertEquals(1, ring.mode);
        assertEquals(6, ring.bodyLocation);
        assertTrue(ring.stats.isEmpty());

        // niveau 0 : ramené à 1
        ParsedItem zero = read(105, new ItemBits().flags(IDENTIFIED).format3(0).stored(0, 0, 0, 0, 4).code("rin")
                .bits(0, 3).bits(1, 32).bits(0, 7).bits(2, 4).bool(false).bool(false).bool(false).bool(false).endStats()
                .bool(false).bytes());
        assertEquals(1, zero.level);
    }

    @Test
    void readsWeaponDurabilityOnlyWhenTheItemHasAny() {
        // qualité 0 (inconnue) : aucune donnée de qualité ; arme : durabilité max 30, actuelle 25
        ParsedItem axe = read(105, complete(IDENTIFIED, "hax", 0).bool(false).bits(30, 8).bits(25, 9).bool(false)
                .endStats().bool(false).bytes());
        assertEquals(0, axe.quality);
        assertEquals(-1, axe.fileIndex);
        assertEquals(30, axe.maxDurability);
        assertEquals(25, axe.durability);

        // durabilité max 0 (indestructible) : pas de durabilité actuelle ; la quantité suit directement
        ParsedItem unbreakable = read(105, complete(IDENTIFIED, "hax", 0).bool(false).bits(0, 8).bool(true).bits(4, 9)
                .endStats().bool(false).bytes());
        assertEquals(0, unbreakable.maxDurability);
        assertNull(unbreakable.durability);
        assertEquals(4, unbreakable.quantity);
    }

    @Test
    void readsInferiorAndTemperedQualityData() {
        ParsedItem inferior = read(105, complete(IDENTIFIED, "hax", ParsedItem.Q_INFERIOR).bits(3, 3).bool(false)
                .bits(10, 8).bits(10, 9).bool(false).endStats().bool(false).bytes());
        assertEquals(3, inferior.fileIndex);
        assertEquals(10, inferior.durability);

        ParsedItem tempered = read(105, complete(IDENTIFIED, "amu", ParsedItem.Q_TEMPERED).bits(12, 8).bits(34, 8)
                .bool(false).bool(false).endStats().bool(false).bytes());
        assertEquals(12, tempered.rareName1);
        assertEquals(34, tempered.rareName2);
    }

    @Test
    void readsTheAffixOfANormalCharm() {
        ParsedItem prefix = read(105, complete(IDENTIFIED, "cm1", 2).bool(true).bits(300, 11).bool(false).bool(false)
                .endStats().bool(false).bytes());
        assertEquals(300, prefix.magicPrefix);
        assertEquals(0, prefix.magicSuffix);

        ParsedItem suffix = read(105, complete(IDENTIFIED, "cm1", 2).bool(false).bits(400, 11).bool(false).bool(false)
                .endStats().bool(false).bytes());
        assertEquals(0, suffix.magicPrefix);
        assertEquals(400, suffix.magicSuffix);
    }

    @Test
    void skipsTheExtraBitsOfBodyPartsScrollsAndBooks() {
        // cœur (hrt) : 10 bits ; parchemin (tsc) : 5 bits ; puis royaume (non) et quantité (oui)
        ParsedItem heart = read(105, complete(IDENTIFIED, "hrt", 2).bits(0x3FF, 10).bool(false).bool(true).bits(1, 9)
                .endStats().bool(false).bytes());
        assertEquals(1, heart.quantity);

        ParsedItem scroll = read(105, complete(IDENTIFIED, "tsc", 2).bits(31, 5).bool(false).bool(true).bits(2, 9)
                .endStats().bool(false).bytes());
        assertEquals(2, scroll.quantity);

        // amulette normale : rien de plus
        ParsedItem amulet = read(105, complete(IDENTIFIED, "amu", 2).bool(false).bool(true).bits(3, 9).endStats()
                .bool(false).bytes());
        assertEquals(3, amulet.quantity);
    }

    @Test
    void readsACompleteEarRatherThanAPersonalizedName() {
        int flags = IDENTIFIED | ParsedItem.IS_EAR | ParsedItem.PERSONALIZED;
        ParsedItem ear = read(105, complete(flags, "ear", 2).bits(1, 3).bits(80, 7).string8("Abel").bool(false)
                .bool(false).endStats().bool(false).bytes());

        assertEquals("Abel", ear.earName);
        assertEquals(80, ear.earLevel);
        assertNull(ear.personalizedName);
    }

    @Test
    void personalizedNamesUse7BitCharactersUpToVersion97() {
        int flags = IDENTIFIED | ParsedItem.PERSONALIZED;
        // version 97 et 98 : l'amulette n'est pas empilable, ni chronique ni taille de pile
        byte[] v97 = complete(flags, "amu", 2).string7("Kashya").bool(false).endStats().bytes();
        List<ParsedItem> items = readAll(97, v97, rune(97, 8));
        assertEquals("Kashya", items.get(0).personalizedName);
        assertEquals(8, items.get(1).x);

        byte[] v98 = complete(flags, "amu", 2).string8("Akara").bool(false).endStats().bytes();
        assertEquals("Akara", read(98, v98).personalizedName);
    }

    @Test
    void quantityHasAPresenceBitSinceVersion105() {
        // tome : 5 bits propres aux livres, royaume, puis quantité sur 9 bits (empilable) jusqu'à la version 104
        for (int version : new int[] {104, 103}) {
            ParsedItem tome = read(version, complete(IDENTIFIED, "tbk", 2).bits(0, 5).bool(false).bits(20, 9).endStats()
                    .bool(false).bytes());
            assertEquals(20, tome.quantity, "version " + version);
        }
        // objet non empilable avant 105 : pas de quantité
        ParsedItem amulet = read(104, complete(IDENTIFIED, "amu", 2).bool(false).endStats().bool(false).bytes());
        assertNull(amulet.quantity);
        // version 105 : un bit annonce la quantité
        ParsedItem tome = read(105, complete(IDENTIFIED, "tbk", 2).bits(0, 5).bool(false).bool(true).bits(20, 9).endStats()
                .bool(false).bytes());
        assertEquals(20, tome.quantity);
    }

    @Test
    void readsTheGoldOfACompleteGoldItem() {
        // or : petit montant (bit 0 nul, bit 11 à 1), bit final ; quantité 7 ; aucune statistique
        ParsedItem gold = read(105, complete(IDENTIFIED, "gld", 2).bool(false).bool(false).bits(0x800, 12).bool(false)
                .bool(true).bits(7, 9).endStats().bool(false).bytes());

        assertEquals(7, gold.quantity);
        assertTrue(gold.stats.isEmpty());
    }

    @Test
    void readsSocketsAndTheBonusListsOfASetItem() {
        // socles : 4 bits ; masque des bonus de set 0b10100 : deux listes, pour les bits 2 et 4
        ParsedItem amulet = read(105, complete(IDENTIFIED | ParsedItem.SOCKETED, "amu", ParsedItem.Q_SET).bits(60, 12)
                .bool(false).bool(false).bits(3, 4).bits(0b10100, 5)
                .bits(0, 9).bits(42, 8).endStats()
                .bits(2, 9).bits(37, 7).endStats()
                .bits(3, 9).bits(40, 7).endStats()
                .bool(false).bytes());

        assertEquals(60, amulet.fileIndex);
        assertEquals(3, amulet.totalSockets);
        assertEquals(0, amulet.filledSockets);
        // Save Add de la force, de la dextérité et de la vitalité : 32
        assertEquals(List.of(new Stat(0, 0, 10)), amulet.stats);
        assertEquals(List.of(List.of(new Stat(2, 0, 5)), List.of(new Stat(3, 0, 8))), amulet.setBonusStats);
    }

    @Test
    void readsPairedStatsAndStatParameters() {
        ParsedItem amulet = read(105, complete(IDENTIFIED, "amu", 2).bool(false).bool(false)
                .bits(54, 9).bits(5, 8).bits(9, 9).bits(75, 8)
                .bits(57, 9).bits(100, 10).bits(200, 10).bits(50, 9)
                .bits(50, 9).bits(1, 6).bits(40, 10)
                .bits(52, 9).bits(3, 8).bits(7, 9)
                .bits(17, 9).bits(60, 9).bits(61, 9)
                .bits(48, 9).bits(2, 8).bits(4, 9)
                .bits(107, 9).bits(379, 9).bits(3, 3)
                .endStats().bool(false).bytes());

        assertEquals(List.of(
                new Stat(54, 0, 5), new Stat(55, 0, 9), new Stat(56, 0, 75),
                new Stat(57, 0, 100), new Stat(58, 0, 200), new Stat(59, 0, 50),
                new Stat(50, 0, 1), new Stat(51, 0, 40),
                new Stat(52, 0, 3), new Stat(53, 0, 7),
                new Stat(17, 0, 60), new Stat(18, 0, 61),
                new Stat(48, 0, 2), new Stat(49, 0, 4),
                new Stat(107, 379, 3)), amulet.stats);
    }

    @Test
    void readsARunewordAndItsSocketedItems() {
        // mot runique : identifiant sur 16 bits, liste de statistiques propre ; deux socles remplis lus après l'objet
        byte[] sword = new ItemBits().flags(IDENTIFIED | ParsedItem.SOCKETED | ParsedItem.RUNEWORD).format3(0)
                .stored(0, 0, 0, 0, 4).code("crs").bits(2, 3).bits(1, 32).bits(40, 7).bits(2, 4).bool(false).bool(false)
                .bits(20523, 16).bool(false).bits(20, 8).bits(18, 9).bool(false).bits(2, 4)
                .endStats()
                .bits(17, 9).bits(100, 9).bits(101, 9).endStats()
                .bool(false).bytes();

        // la liste compte deux objets : l'épée (suivie de ses socles) et une rune
        List<ParsedItem> items = readAll(105, ItemBits.concat(sword, rune(105, 0), rune(105, 1)), rune(105, 9));

        ParsedItem runeword = items.get(0);
        assertEquals(2, items.size());
        assertEquals(20523, runeword.runewordId);
        assertEquals(20, runeword.maxDurability);
        assertEquals(18, runeword.durability);
        assertEquals(List.of(new Stat(17, 0, 100), new Stat(18, 0, 101)), runeword.runewordStats);
        assertEquals(2, runeword.filledSockets);
        assertEquals(List.of(0, 1), runeword.socketed.stream().map(s -> s.x).toList());
        assertEquals(9, items.get(1).x);
    }

    @Test
    void skipsChronicleData() {
        // chronique compacte : 16 bits puis une entrée de 64 bits ; puis la taille de pile (9)
        ParsedItem compact = read(105, complete(IDENTIFIED | ParsedItem.CHRONICLE | ParsedItem.CHRONICLE_COMPACT, "amu", 2)
                .bool(false).bool(false).endStats().bits(0xFFFF, 16).bits(0, 32).bits(0, 32).bool(true).bits(9, 8).bytes());
        assertEquals(9, compact.stackSize);

        // chronique complète : 16 + 32 bits, nombre d'entrées (4 bits, 9 ramené à 8), 8 x 64 bits
        ItemBits full = complete(IDENTIFIED | ParsedItem.CHRONICLE, "amu", 2).bool(false).bool(false).endStats()
                .bits(0, 16).bits(0, 32).bits(9, 4);
        for (int i = 0; i < 16; i++) {
            full.bits(0, 32);
        }
        assertEquals(11, read(105, full.bool(true).bits(11, 8).bytes()).stackSize);

        // version 100 : chronique lue ; l'amulette n'est pas dans la liste des objets empilables
        byte[] v100 = complete(IDENTIFIED | ParsedItem.CHRONICLE | ParsedItem.CHRONICLE_COMPACT, "amu", 2).bool(false)
                .endStats().bits(0, 16).bits(0, 32).bits(0, 32).bytes();
        assertEquals(4, readAll(100, v100, rune(100, 4)).get(1).x);
    }

    @Test
    void noChronicleUpToVersion99() {
        byte[] amulet = complete(IDENTIFIED | ParsedItem.CHRONICLE, "amu", 2).bool(false).endStats().bytes();

        List<ParsedItem> items = readAll(99, amulet, rune(99, 3));

        assertEquals(3, items.get(1).x);
    }

    @Test
    void readsAVersion96CompleteItem() {
        byte[] amulet = new ItemBits().jm().flags(IDENTIFIED).format10(0).stored(0, 0, 2, 3, 4).asciiCode("amu")
                .bits(0, 3).bits(1, 32).bits(55, 7).bits(2, 4).bool(false).bool(false).bool(false).endStats().bytes();

        List<ParsedItem> items = readAll(96, amulet, rune(96, 9));

        assertEquals("amu", items.get(0).code);
        assertEquals(55, items.get(0).level);
        assertEquals(2, items.get(0).x);
        assertEquals(3, items.get(0).y);
        assertEquals(9, items.get(1).x);
    }

    // ------------------------------------------------------------------ erreurs

    @Test
    void version96ItemsStartWithJM() {
        byte[] bytes = new ItemBits().bits(0x4D4B, 16).flags(COMPACT).bytes();
        SaveFormatException e = assertThrows(SaveFormatException.class, () -> read(96, bytes));
        assertEquals("Objet attendu (JM)", e.getMessage());
    }

    @Test
    void reportsAnUnknownItemCode() {
        byte[] bytes = new ItemBits().flags(COMPACT).format3(0).stored(0, 0, 0, 0, 0).code("zzz").bool(false)
                .bool(false).bytes();

        SaveFormatException e = assertThrows(SaveFormatException.class, () -> read(105, bytes));

        // 32 bits de drapeaux, 3 de format, 18 de position, 3 x 8 + 2 de code
        assertEquals("Objet 'zzz' illisible (bit 79) : Unknown item: 'zzz'", e.getMessage());
        assertInstanceOf(IllegalArgumentException.class, e.getCause());
    }

    @Test
    void reportsATruncatedItem() {
        byte[] whole = rune(105, 0);
        byte[] truncated = Arrays.copyOf(whole, 9);

        SaveFormatException e = assertThrows(SaveFormatException.class, () -> read(105, truncated));

        // le code s'arrête après « r08 » (72 bits) : l'espace final manque
        assertEquals("Objet '' illisible (bit 72) : Code Huffman invalide", e.getMessage());
        assertInstanceOf(SaveFormatException.class, e.getCause());
    }

    // ------------------------------------------------------------------ valeurs ajoutées par les tables (Save Add)

    @Test
    void subtractsTheSaveAddOfEachStatFromTheTables() {
        ItemParser parser = new ItemParser(TEST_TABLES);
        // armure de test (qar) : défense 60 - 10, durabilité max 12 - 2, actuelle 8 - 3 ;
        // 17 (Save Add 0) et son pendant 18 (Save Add 5), force (Save Add 32)
        byte[] armor = complete(IDENTIFIED, "qar", 2).bool(false).bits(60, 11).bits(12, 8).bits(8, 9).bool(false)
                .bits(17, 9).bits(40, 9).bits(45, 9).bits(0, 9).bits(42, 8).endStats().bool(false).bytes();

        ParsedItem item = parser.readItem(new BitReader(armor), 105);

        assertEquals(50, item.defense);
        assertEquals(10, item.maxDurability);
        assertEquals(5, item.durability);
        assertEquals(List.of(new Stat(17, 0, 40), new Stat(18, 0, 40), new Stat(0, 0, 10)), item.stats);
    }

    @Test
    void subtractsTheSaveAddOfTheQuestDifficulty() {
        ParsedItem quest = new ItemParser(TEST_TABLES).readItem(new BitReader(new ItemBits().flags(COMPACT).format3(0)
                .stored(0, 0, 0, 0, 0).code("qqq").bits(3, 2).bool(false).bool(false).bytes()), 105);

        assertEquals(2, quest.questDifficulty);
    }

    @Test
    void aPlayerBodyPartHasNoExtraBits() {
        // type « partie du corps » et « partie du corps d'un joueur » à la fois (n'existe que dans les tables de test)
        ParsedItem part = new ItemParser(TEST_TABLES).readItem(new BitReader(complete(IDENTIFIED, "qbp", 2).bool(false)
                .bool(true).bits(6, 9).endStats().bool(false).bytes()), 105);

        assertEquals(6, part.quantity);
    }

    @Test
    void readsAListOfItems() {
        List<ParsedItem> items = readAll(105, rune(105, 1), rune(105, 2), rune(105, 3));

        assertEquals(List.of(1, 2, 3), items.stream().map(i -> i.x).toList());
        assertTrue(readAll(105).isEmpty());
    }
}
