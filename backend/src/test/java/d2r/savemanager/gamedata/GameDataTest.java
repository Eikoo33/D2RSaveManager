package d2r.savemanager.gamedata;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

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
}
