package d2r.savemanager.gamedata;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNotSame;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

/** Tables du jeu (ressources gamedata/) et lecture des fichiers .txt et des langues. */
class GameDataTest {

    private static GameData data;

    @BeforeAll
    static void load() {
        data = new GameData();
    }

    @AfterEach
    void resetLanguage() {
        Language.setCurrent(Language.EN);
    }

    // ------------------------------------------------------------------ TxtTable

    @Test
    void txtTableReadsColumnsCaseInsensitively() {
        TxtTable t = TxtTable.load("/testdata/table.txt");
        // la ligne vide est ignorée ; BOM et fins de ligne CRLF retirés
        assertEquals(3, t.size());
        assertEquals("Ber Rune", t.get(0, "name"));
        assertEquals("Ber Rune", t.get(0, "NAME"));
        assertEquals(63, t.getInt(0, "Level"));
        assertTrue(t.getBool(0, "Spawnable"));
        assertTrue(t.getBool(1, "spawnable"));
        assertTrue(t.hasColumn("level"));
        assertFalse(t.hasColumn("absent"));
    }

    @Test
    void txtTableKeepsTheFirstOfDuplicateColumnsAndTrimsValues() {
        TxtTable t = TxtTable.load("/testdata/table.txt");
        assertEquals("r30", t.get(0, "code"));
        assertEquals("uap", t.get(1, "code"));
    }

    @Test
    void txtTableDefaultsForMissingValues() {
        TxtTable t = TxtTable.load("/testdata/table.txt");
        assertEquals(0, t.getInt(1, "level"));
        assertEquals(-1, t.getInt(1, "level", -1));
        // valeur non numérique, colonne absente de la ligne courte, ligne ou colonne inconnue
        assertEquals(7, t.getInt(2, "level", 7));
        assertEquals("", t.get(2, "spawnable"));
        assertFalse(t.getBool(2, "spawnable"));
        assertEquals("", t.get(99, "name"));
        assertEquals("", t.get(-1, "name"));
        assertEquals("", t.get(0, "absent"));
    }

    @Test
    void txtTableFailsOnMissingResource() {
        assertThrows(IllegalStateException.class, () -> TxtTable.load("/testdata/absent.txt"));
    }

    @Test
    void txtTableReportsAReadError() {
        InputStream failing = new InputStream() {
            @Override
            public int read() throws IOException {
                throw new IOException("lecture impossible");
            }
        };
        UncheckedIOException e = assertThrows(UncheckedIOException.class, () -> TxtTable.read(failing));
        assertEquals("lecture impossible", e.getCause().getMessage());
    }

    @Test
    void parseIntFallsBack() {
        assertEquals(12, TxtTable.parseInt("12", 0));
        assertEquals(-3, TxtTable.parseInt("-3", 0));
        assertEquals(5, TxtTable.parseInt("", 5));
        assertEquals(5, TxtTable.parseInt(null, 5));
        assertEquals(5, TxtTable.parseInt("1.5", 5));
    }

    // ------------------------------------------------------------------ Language

    @Test
    void languageParsing() {
        assertEquals(Language.FR, Language.parse("fr"));
        assertEquals(Language.FR, Language.parse("FR-fr"));
        assertEquals(Language.EN, Language.parse("en"));
        assertEquals(Language.EN, Language.parse("de"));
        assertEquals(Language.EN, Language.parse(null));
    }

    @Test
    void translationFollowsTheCurrentLanguage() {
        Language.setCurrent(Language.FR);
        assertEquals("bonjour", Language.tr("hello", "bonjour"));
        Language.setCurrent(null);
        assertEquals(Language.EN, Language.current());
        assertEquals("hello", Language.tr("hello", "bonjour"));
    }

    // ------------------------------------------------------------------ GameData

    @Test
    void itemBases() {
        GameData.ItemBase ber = data.item("r30");
        assertEquals("rune", ber.category());
        assertEquals(63, ber.levelReq());
        assertEquals(1, ber.invWidth());
        assertEquals(1, ber.invHeight());
        GameData.ItemBase shako = data.item("uap");
        assertEquals("helm", shako.category());
        assertEquals("elite", shako.tier());
        assertTrue(shako.armor());
        assertFalse(shako.weapon());
        assertEquals(2, shako.invWidth());
        assertEquals(2, shako.invHeight());
        assertNull(data.itemOrNull("zzzz"));
    }

    @Test
    void uniquesAndSets() {
        GameData.UniqueDef harlequin = data.unique(248);
        assertEquals("Harlequin Crest", harlequin.nameKey());
        assertEquals("uap", harlequin.code());
        assertEquals(62, harlequin.levelReq());
        assertEquals(5, data.setMembers("Tal Rasha's Wrappings").size());
        assertTrue(data.setMembers("Tal Rasha's Wrappings").stream()
                .allMatch(s -> s.setKey().equals("Tal Rasha's Wrappings")));
        assertTrue(data.setMembers("pas un set").isEmpty());
        assertNull(data.unique(-1));
    }

    @Test
    void localizedStrings() {
        StringTable strings = data.strings();
        assertEquals("Harlequin Crest", strings.get("Harlequin Crest", Language.EN));
        assertEquals("Cimier arlequin", strings.get("Harlequin Crest", Language.FR));
        // clé insensible à la casse ; clé inconnue : la clé elle-même (get) ou null (find)
        assertEquals("Harlequin Crest", strings.get("harlequin crest", Language.EN));
        assertEquals("clé inconnue", strings.get("clé inconnue", Language.FR));
        assertNull(strings.find("clé inconnue", Language.FR));
        assertEquals("", strings.get(null, Language.EN));
        assertNull(strings.entry(""));
    }

    @Test
    void statsAndCodecTables() {
        GameData.StatDef strength = data.stat(0);
        assertEquals("strength", strength.name());
        assertNull(data.statOrNull(99999));
        // une table de décodage par génération de format de sauvegarde
        assertNotNull(data.codec(97));
        assertNotNull(data.codec(99));
        assertNotNull(data.codec(105));
        assertTrue(GameData.CATEGORIES.containsKey("rune"));
    }

    @Test
    void unknownStatsAreRejectedByStatAndAbsentFromStatOrNull() {
        CodecTables codec = data.codec(105);
        for (int id : new int[] {-1, 400, 512}) {
            assertNull(codec.statOrNull(id));
            IllegalArgumentException e = assertThrows(IllegalArgumentException.class, () -> codec.stat(id));
            assertEquals("Unknown stat: " + id, e.getMessage());
        }
        assertEquals("strength", codec.stat(0).name());
    }

    @Test
    void unknownItemsAreRejected() {
        IllegalArgumentException e = assertThrows(IllegalArgumentException.class, () -> data.item("zzzz"));
        assertEquals("Unknown item: 'zzzz'", e.getMessage());
    }

    @Test
    void olderCodecTablesAreLoadedOnce() {
        assertSame(data.codec(97), data.codec(98));
        assertSame(data.codec(99), data.codec(103));
        assertNotSame(data.codec(98), data.codec(99));
        assertNotSame(data.codec(103), data.codec(104));
    }

    @Test
    void setNames() {
        assertEquals("Tal Rasha's Wrappings", data.setNameKey("Tal Rasha's Wrappings"));
        // set inconnu, ou ligne sans nom (séparateur « Expansion ») : l'index lui-même
        assertEquals("pas un set", data.setNameKey("pas un set"));
        assertEquals("Expansion", data.setNameKey("Expansion"));
    }

    @Test
    void runewordsByStringIdOrByRowIndex() {
        assertEquals("Ancients' Pledge", data.runeword(20507).englishName());
        // repli : index de ligne de runes.txt
        assertEquals("Armageddon", data.runeword(1).englishName());
        assertNull(data.runeword(-1));
        assertNull(data.runeword(181));
    }

    @Test
    void affixesOutOfRangeAreNull() {
        assertNull(data.magicPrefixKey(0));
        assertNotNull(data.magicPrefixKey(1));
        assertNull(data.magicPrefixKey(100_000));
        assertNull(data.magicSuffixKey(0));
        assertNotNull(data.magicSuffixKey(1));
        assertNull(data.magicSuffixKey(100_000));
        assertNull(data.rareAffixKey(0));
        assertEquals("bite", data.rareAffixKey(1));
        assertNotNull(data.rareAffixKey(201));
        assertNull(data.rareAffixKey(202));
    }

    @Test
    void lowQualityNames() {
        assertEquals("Crude", data.lowQualityKey(0));
        assertEquals("Low Quality", data.lowQualityKey(3));
        assertNull(data.lowQualityKey(-1));
        assertNull(data.lowQualityKey(4));
    }

    @Test
    void classesWithoutTheExpansionSeparator() {
        assertNull(data.classDef(-1));
        assertNotNull(data.classDef(0));
        assertNotNull(data.classDef(7));
        assertNull(data.classDef(8));
    }
}
